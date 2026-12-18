//! Base de datos de dispositivos de Khaos: catálogo versionado en
//! `datos/dispositivos.json`, incrustado en el binario como respaldo y
//! actualizable sin recompilar dejando una copia válida en
//! `~/.config/khos-rust/dispositivos.json` (si la copia externa no
//! valida, se usa la incrustada y se avisa; nunca se inventan datos).
//!
//! Honestidad del catálogo: solo se incluyen VID:PID conocidos
//! públicamente; donde no consta, `vid_pid` es nulo y la interfaz lo
//! muestra como «Sin verificar». Cada capacidad lleva su estado:
//! `conocido` (consta en las listas públicas de libratbag, OpenRGB,
//! HeadsetControl o Solaar) o `sin_verificar` (no probado en hardware
//! real por Khaos).
//!
//! La memoria integrada (perfiles onboard) es una capacidad de primera
//! clase: en ratones como el G502 HERO el perfil viaja dentro del
//! propio ratón, sin depender de G HUB, que no tiene versión para
//! Linux. Khaos lee los perfiles onboard vía libratbag (`ratbagctl
//! info`) y escribe macros en botones onboard con doble confirmación
//! (vía ya existente en `macros_dispositivos`). La vía HID++ de
//! perfiles onboard (feature 0x8100) no está implementada y se marca
//! «Sin verificar»: nunca se simula una escritura.

use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub const FORMATO: &str = "khaos-dispositivos";
pub const VERSION: u64 = 2;
const LIMITE: usize = 512 * 1024;
const INCRUSTADA: &str = include_str!("../datos/dispositivos.json");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Capacidad {
    Dpi,
    Frecuencia,
    MacrosBotones,
    MacrosTeclas,
    MemoriaIntegrada,
    Rgb,
    Bateria,
    RetornoMicrofono,
    Ecualizador,
}

impl Capacidad {
    pub fn id(self) -> &'static str {
        match self {
            Self::Dpi => "dpi",
            Self::Frecuencia => "frecuencia",
            Self::MacrosBotones => "macros_botones",
            Self::MacrosTeclas => "macros_teclas",
            Self::MemoriaIntegrada => "memoria_integrada",
            Self::Rgb => "rgb",
            Self::Bateria => "bateria",
            Self::RetornoMicrofono => "retorno_microfono",
            Self::Ecualizador => "ecualizador",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dpi => "PPP (DPI)",
            Self::Frecuencia => "Frecuencia de sondeo",
            Self::MacrosBotones => "Macros en botones",
            Self::MacrosTeclas => "Macros por combinación de teclas",
            Self::MemoriaIntegrada => "Memoria integrada (perfiles onboard)",
            Self::Rgb => "Iluminación RGB y efectos",
            Self::Bateria => "Batería",
            Self::RetornoMicrofono => "Retorno de micrófono",
            Self::Ecualizador => "Ecualizador",
        }
    }

    pub fn desde_id(id: &str) -> Option<Self> {
        [
            Self::Dpi,
            Self::Frecuencia,
            Self::MacrosBotones,
            Self::MacrosTeclas,
            Self::MemoriaIntegrada,
            Self::Rgb,
            Self::Bateria,
            Self::RetornoMicrofono,
            Self::Ecualizador,
        ]
        .into_iter()
        .find(|c| c.id() == id)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CapacidadEntrada {
    pub capacidad: Capacidad,
    /// true = consta en listas públicas; false = «Sin verificar».
    pub conocido: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entrada {
    pub nombre: String,
    pub marca: String,
    /// raton | teclado | auriculares | placa | otro
    pub tipo: String,
    /// Solo si consta públicamente; si no, None («Sin verificar»).
    pub vid_pid: Option<String>,
    pub vias: Vec<String>,
    pub capacidades: Vec<CapacidadEntrada>,
    pub notas: String,
}

impl Entrada {
    pub fn tipo_label(&self) -> &'static str {
        match self.tipo.as_str() {
            "raton" => "Ratón",
            "teclado" => "Teclado",
            "auriculares" => "Auriculares",
            "placa" => "Placa / controlador RGB",
            _ => "Otro dispositivo",
        }
    }

    pub fn tiene(&self, capacidad: Capacidad) -> Option<bool> {
        self.capacidades
            .iter()
            .find(|c| c.capacidad == capacidad)
            .map(|c| c.conocido)
    }

    pub fn nombre_completo(&self) -> String {
        format!("{} {}", self.marca, self.nombre)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Catalogo {
    pub entradas: Vec<Entrada>,
    /// De dónde salió: «incrustada» o la ruta de la copia externa.
    pub origen: String,
}

fn texto(v: &Value, clave: &str, max: usize) -> Result<String, String> {
    let s = v
        .get(clave)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.chars().count() <= max && !s.chars().any(|c| c.is_control()))
        .ok_or_else(|| format!("Campo «{clave}» no válido en la base de datos"))?;
    Ok(s.to_string())
}

fn vid_pid_valido(s: &str) -> bool {
    let Some((vid, pid)) = s.split_once(':') else {
        return false;
    };
    vid.len() == 4
        && pid.len() == 4
        && vid.bytes().all(|b| b.is_ascii_hexdigit())
        && pid.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Analiza y valida la base de datos completa. Cualquier dato dudoso
/// (VID:PID mal formado, capacidad desconocida, tipo inventado) hace
/// fallar la carga entera: mejor el respaldo incrustado que datos a
/// medias presentados como ciertos.
pub fn analizar(texto_json: &str) -> Result<Vec<Entrada>, String> {
    if texto_json.len() > LIMITE {
        return Err("La base de datos de dispositivos es demasiado grande".into());
    }
    let v: Value = serde_json::from_str(texto_json)
        .map_err(|_| "La base de datos de dispositivos no es un JSON válido".to_string())?;
    if v.get("formato").and_then(Value::as_str) != Some(FORMATO) {
        return Err("Formato de base de datos no reconocido".into());
    }
    if !matches!(v.get("version").and_then(Value::as_u64), Some(1) | Some(VERSION)) {
        return Err("Versión de base de datos no soportada por este Khaos".into());
    }
    let lista = v
        .get("dispositivos")
        .and_then(Value::as_array)
        .filter(|a| !a.is_empty() && a.len() <= 2000)
        .ok_or("La base de datos no trae dispositivos")?;
    let mut entradas = Vec::new();
    for item in lista {
        let tipo = texto(item, "tipo", 20)?;
        if !matches!(tipo.as_str(), "raton" | "teclado" | "auriculares" | "placa" | "otro") {
            return Err(format!("Tipo de dispositivo no reconocido: {tipo}"));
        }
        let vid_pid = match item.get("vid_pid") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) if vid_pid_valido(s) => Some(s.to_ascii_lowercase()),
            Some(_) => return Err("VID:PID mal formado en la base de datos".into()),
        };
        let vias = item
            .get("vias")
            .and_then(Value::as_array)
            .filter(|a| !a.is_empty() && a.len() <= 8)
            .ok_or("Vías de control no válidas")?
            .iter()
            .map(|x| {
                x.as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && s.chars().count() <= 40)
                    .map(str::to_string)
                    .ok_or_else(|| "Vía de control no válida".to_string())
            })
            .collect::<Result<Vec<_>, _>>()?;
        let capacidades = item
            .get("capacidades")
            .and_then(Value::as_array)
            .filter(|a| a.len() <= 16)
            .ok_or("Capacidades no válidas")?
            .iter()
            .map(|c| {
                let capacidad = c
                    .get("id")
                    .and_then(Value::as_str)
                    .and_then(Capacidad::desde_id)
                    .ok_or_else(|| "Capacidad no reconocida en la base de datos".to_string())?;
                let conocido = match c.get("estado").and_then(Value::as_str) {
                    Some("conocido") => true,
                    Some("sin_verificar") => false,
                    _ => return Err("Estado de capacidad no reconocido".to_string()),
                };
                Ok(CapacidadEntrada { capacidad, conocido })
            })
            .collect::<Result<Vec<_>, String>>()?;
        entradas.push(Entrada {
            nombre: texto(item, "nombre", 80)?,
            marca: texto(item, "marca", 40)?,
            tipo,
            vid_pid,
            vias,
            capacidades,
            notas: texto(item, "notas", 600)?,
        });
    }
    Ok(entradas)
}

fn ruta_externa() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|p| Path::new(p).is_absolute())
                .map(|p| Path::new(&p).join(".config"))
        })?;
    Some(base.join("khos-rust/dispositivos.json"))
}

/// Carga el catálogo: copia externa del usuario si existe y valida
/// (actualizable sin recompilar); si no, la incrustada. El segundo
/// valor es un aviso si la copia externa existía pero no validó.
pub fn cargar() -> (Catalogo, Option<String>) {
    if let Some(ruta) = ruta_externa() {
        if let Ok(meta) = fs::symlink_metadata(&ruta) {
            if meta.is_file() && meta.len() as usize <= LIMITE {
                match fs::read_to_string(&ruta).map_err(|e| e.to_string()).and_then(|t| analizar(&t)) {
                    Ok(entradas) => {
                        return (
                            Catalogo {
                                entradas,
                                origen: format!("copia actualizable en {}", ruta.display()),
                            },
                            None,
                        );
                    }
                    Err(e) => {
                        let aviso = format!(
                            "Tu copia de la base de datos ({}) no validó ({e}); se usa la incrustada.",
                            ruta.display()
                        );
                        return (incrustado(), Some(aviso));
                    }
                }
            }
        }
    }
    (incrustado(), None)
}

fn incrustado() -> Catalogo {
    Catalogo {
        entradas: analizar(INCRUSTADA).unwrap_or_default(),
        origen: "incrustada en Khaos (datos/dispositivos.json)".into(),
    }
}

/// Busca en el catálogo por nombre, marca o tipo (sin distinguir
/// mayúsculas). Consulta libre: sirve antes de comprar o conectar.
pub fn buscar<'a>(catalogo: &'a Catalogo, consulta: &str) -> Vec<&'a Entrada> {
    let q = consulta.trim().to_ascii_lowercase();
    if q.is_empty() {
        return catalogo.entradas.iter().collect();
    }
    catalogo
        .entradas
        .iter()
        .filter(|e| {
            e.nombre.to_ascii_lowercase().contains(&q)
                || e.marca.to_ascii_lowercase().contains(&q)
                || e.tipo_label().to_ascii_lowercase().contains(&q)
                || e.tipo.contains(&q)
        })
        .collect()
}

/// Cruza un dispositivo detectado con el catálogo: primero por VID:PID
/// exacto si el detalle lo trae («USB 046d:c08b»), luego por nombre.
/// Sin coincidencia devuelve None: la tarjeta genérica honesta manda.
pub fn cruzar<'a>(
    catalogo: &'a Catalogo,
    nombre_detectado: &str,
    detalle: &str,
) -> Option<&'a Entrada> {
    let detalle_min = detalle.to_ascii_lowercase();
    if let Some(e) = catalogo.entradas.iter().find(|e| {
        e.vid_pid
            .as_ref()
            .is_some_and(|vp| detalle_min.contains(vp.as_str()))
    }) {
        return Some(e);
    }
    let nombre_min = nombre_detectado.to_ascii_lowercase();
    catalogo.entradas.iter().find(|e| {
        let modelo = e.nombre.to_ascii_lowercase();
        // El modelo completo debe aparecer en el nombre detectado para
        // no cruzar, p. ej., un G502 X PLUS con el G502 HERO.
        nombre_min.contains(&modelo)
    })
}

// ---------- Memoria integrada (perfiles onboard) vía libratbag ----------

#[derive(Clone, Debug, PartialEq)]
pub struct InfoOnboard {
    pub modelo: String,
    pub perfiles: Vec<String>,
    pub botones: usize,
    pub resoluciones: Vec<String>,
}

/// Analiza la salida de `ratbagctl <id> info`: perfiles onboard,
/// botones y resoluciones que libratbag declara para ese ratón.
pub fn analizar_info_ratbag(texto: &str) -> InfoOnboard {
    let mut info = InfoOnboard {
        modelo: String::new(),
        perfiles: Vec::new(),
        botones: 0,
        resoluciones: Vec::new(),
    };
    let mut en_perfil = false;
    for linea in texto.lines() {
        let l = linea.trim();
        if let Some(nombre) = l.strip_prefix("Name:") {
            // Solo el primer Name es el modelo; los de perfil no lo pisan.
            if info.modelo.is_empty() {
                info.modelo = nombre.trim().chars().take(120).collect();
            }
        } else if l.starts_with("Profile ") && l.contains(':') {
            en_perfil = true;
            info.perfiles.push(l.chars().take(120).collect());
        } else if l.starts_with("Button ") && l.contains(':') {
            info.botones += 1;
        } else if en_perfil && l.starts_with("Resolution ") && l.contains(':') {
            info.resoluciones.push(l.chars().take(120).collect());
        }
    }
    info
}

fn id_ratbag_valido(id: &str) -> bool {
    !id.trim().is_empty()
        && id.len() <= 128
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Lee los perfiles de la memoria integrada de un ratón vía libratbag.
/// Solo lectura: no escribe nada en el dispositivo.
pub fn leer_memoria_integrada(id: &str) -> Result<InfoOnboard, String> {
    if !id_ratbag_valido(id) {
        return Err("Identificador de ratón no válido.".into());
    }
    if !Path::new("/usr/bin/ratbagctl").is_file() {
        return Err(
            "«Sin lectura»: ratbagctl no está instalado (paquete libratbag). Sin él no se puede leer la memoria integrada."
                .into(),
        );
    }
    let output = Command::new("/usr/bin/timeout")
        .args(["8s", "ratbagctl", id, "info"])
        .stdin(Stdio::null())
        .output()
        .map_err(|_| "«Sin lectura»: no se pudo ejecutar ratbagctl.".to_string())?;
    if output.stdout.len() > 256 * 1024 {
        return Err("«Sin lectura»: ratbagctl devolvió demasiada salida.".into());
    }
    if output.status.code() == Some(124) {
        return Err("«Sin lectura»: ratbagctl no respondió a tiempo.".into());
    }
    if !output.status.success() {
        return Err(
            "«Sin lectura»: libratbag no pudo leer ese ratón. Conéctalo por cable y revisa que ratbagd esté en marcha."
                .into(),
        );
    }
    let info = analizar_info_ratbag(&String::from_utf8_lossy(&output.stdout));
    if info.perfiles.is_empty() && info.modelo.is_empty() {
        return Err(
            "«Sin lectura»: libratbag no declaró perfiles onboard para ese ratón.".into(),
        );
    }
    Ok(info)
}

/// Explicación para la interfaz: por qué la memoria integrada importa
/// en Linux y qué vías usa Khaos, con lo no verificado marcado.
pub const NOTA_MEMORIA_INTEGRADA: &str = "La memoria integrada guarda los perfiles dentro del propio ratón: viajan con él a cualquier ordenador, sin depender del programa del fabricante, que en el caso de Logitech (G HUB) no tiene versión para Linux. Khaos lee los perfiles onboard con libratbag y escribe macros en botones onboard solo con tu doble confirmación. La vía HID++ de perfiles onboard (0x8100) no está implementada: «Sin verificar».";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogo_incrustado_valida_y_es_amplio() {
        let entradas = analizar(INCRUSTADA).unwrap();
        assert!(entradas.len() >= 25, "catálogo amplio: {}", entradas.len());
        for tipo in ["raton", "teclado", "auriculares", "placa"] {
            assert!(
                entradas.iter().any(|e| e.tipo == tipo),
                "falta el tipo {tipo}"
            );
        }
        // El G502 HERO de David: memoria integrada conocida y VID:PID público.
        let hero = entradas
            .iter()
            .find(|e| e.nombre == "G502 HERO")
            .expect("G502 HERO en el catálogo");
        assert_eq!(hero.vid_pid.as_deref(), Some("046d:c08b"));
        assert_eq!(hero.tiene(Capacidad::MemoriaIntegrada), Some(true));
        // Lo que no consta va sin VID:PID, nunca inventado.
        assert!(entradas.iter().any(|e| e.vid_pid.is_none()));
        assert!(entradas
            .iter()
            .flat_map(|e| &e.capacidades)
            .any(|c| !c.conocido));
    }

    #[test]
    fn catalogo_rechaza_datos_dudosos() {
        let base = |dispositivos: &str| {
            format!(
                r#"{{"formato":"khaos-dispositivos","version":1,"dispositivos":[{dispositivos}]}}"#
            )
        };
        let bueno = r#"{"nombre":"X","marca":"Y","tipo":"raton","vid_pid":null,"vias":["evdev"],"capacidades":[],"notas":"n"}"#;
        assert!(analizar(&base(bueno)).is_ok());
        // VID:PID mal formado, tipo inventado, capacidad inventada,
        // estado inventado y formato ajeno: todo se rechaza.
        assert!(analizar(&base(&bueno.replace("null", "\"zzzz:1234\""))).is_err());
        assert!(analizar(&base(&bueno.replace("\"raton\"", "\"nave\""))).is_err());
        assert!(analizar(&base(
            &bueno.replace("[]", r#"[{"id":"telepatia","estado":"conocido"}]"#)
        ))
        .is_err());
        assert!(analizar(&base(
            &bueno.replace("[]", r#"[{"id":"dpi","estado":"seguro"}]"#)
        ))
        .is_err());
        assert!(analizar(r#"{"formato":"otro","version":1,"dispositivos":[]}"#).is_err());
    }

    #[test]
    fn buscar_por_nombre_marca_y_tipo() {
        let catalogo = incrustado();
        assert!(!buscar(&catalogo, "g502").is_empty());
        assert!(buscar(&catalogo, "razer").iter().all(|e| e.marca == "Razer"));
        assert!(buscar(&catalogo, "auriculares")
            .iter()
            .all(|e| e.tipo == "auriculares"));
        assert_eq!(buscar(&catalogo, "").len(), catalogo.entradas.len());
        assert!(buscar(&catalogo, "no-existe-esto").is_empty());
    }

    #[test]
    fn cruce_deteccion_catalogo() {
        let catalogo = incrustado();
        // Por VID:PID exacto en el detalle USB.
        let por_id = cruzar(&catalogo, "Dispositivo USB", "USB 046d:c08b. Solo inventario.")
            .expect("cruce por VID:PID");
        assert_eq!(por_id.nombre, "G502 HERO");
        // Por nombre completo del modelo.
        let por_nombre = cruzar(&catalogo, "Logitech G733", "HeadsetControl").unwrap();
        assert_eq!(por_nombre.nombre, "G733");
        // Un G502 X PLUS no se cruza con el G502 HERO.
        let xplus = cruzar(&catalogo, "Logitech G502 X PLUS", "").unwrap();
        assert_eq!(xplus.nombre, "G502 X PLUS");
        // Desconocido: sin cruce, tarjeta genérica honesta.
        assert!(cruzar(&catalogo, "Ratón misterioso 9000", "USB 1234:5678").is_none());
    }

    #[test]
    fn info_onboard_ratbag_se_analiza() {
        let texto = "hidpp20: Logitech G502 HERO\nName: Logitech G502 HERO\nModel: usb:046d:c08b:0\nNumber of Buttons: 11\nProfile 0: (active)\n  Name: Default\n  Resolution 0: 800dpi (active)\n  Resolution 1: 1600dpi\n  Button 0: button left\n  Button 1: button right\nProfile 1:\n  Name: Juego\n  Resolution 0: 400dpi\n  Button 0: macro Ctrl+C\n";
        let info = analizar_info_ratbag(texto);
        assert_eq!(info.modelo, "Logitech G502 HERO");
        assert_eq!(info.perfiles.len(), 2);
        assert_eq!(info.botones, 3);
        assert_eq!(info.resoluciones.len(), 3);
        assert!(analizar_info_ratbag("").perfiles.is_empty());
        assert!(leer_memoria_integrada("id con espacios!").is_err());
    }
}
