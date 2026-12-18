//! Macros por dispositivo.
//!
//! - **Ratón G502 X PLUS**: asignar macros de teclas y pausas a un botón
//!   con `ratbagctl`/libratbag (mismo patrón que Khaos Azul Acero 0.6.0:
//!   argumentos fijos, sin shell, tiempo límite, salida limitada). Solo
//!   teclas y pausas caben en la memoria del ratón; clics y movimientos
//!   no. La correspondencia entre el número de botón de `ratbagctl info`
//!   y el botón físico sigue «Sin verificar», por eso la UI exige doble
//!   confirmación antes de enviar.
//! - **Teclado Serike V2**: combinaciones de teclas gestionadas por Khaos.
//!   La grabación dentro del teclado es «Sin verificar» (protocolo
//!   desconocido, no se escribe en él). En Wayland/Hyprland la forma real
//!   de dispararlas es un `bind` de Hyprland que llama a
//!   `khos-rust --macro <nombre>`; Khaos genera esa línea para copiarla.
//!   Las macros nunca emiten entrada real a otras ventanas.
//! - **Auriculares G733**: no tiene botones para macros. En su lugar, la
//!   UI ofrece acciones rápidas desde el panel.
//!
//! Las asignaciones del teclado se guardan en
//! `~/.config/khos-rust/teclado-macros.json`.

use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub const MAX_PASOS_RATON: usize = 32;
pub const MAX_ASIGNACIONES: usize = 32;
const LIMITE_SALIDA: usize = 256 * 1024;

/// Nombre de tecla (es-ES, como lo escribe el usuario) a código
/// `linux/input-event-codes.h`, como lo espera ratbagctl.
pub fn codigo_tecla(nombre: &str) -> Option<&'static str> {
    let n = nombre.trim().to_ascii_uppercase();
    Some(match n.as_str() {
        "A" => "KEY_A", "B" => "KEY_B", "C" => "KEY_C", "D" => "KEY_D",
        "E" => "KEY_E", "F" => "KEY_F", "G" => "KEY_G", "H" => "KEY_H",
        "I" => "KEY_I", "J" => "KEY_J", "K" => "KEY_K", "L" => "KEY_L",
        "M" => "KEY_M", "N" => "KEY_N", "O" => "KEY_O", "P" => "KEY_P",
        "Q" => "KEY_Q", "R" => "KEY_R", "S" => "KEY_S", "T" => "KEY_T",
        "U" => "KEY_U", "V" => "KEY_V", "W" => "KEY_W", "X" => "KEY_X",
        "Y" => "KEY_Y", "Z" => "KEY_Z",
        "0" => "KEY_0", "1" => "KEY_1", "2" => "KEY_2", "3" => "KEY_3",
        "4" => "KEY_4", "5" => "KEY_5", "6" => "KEY_6", "7" => "KEY_7",
        "8" => "KEY_8", "9" => "KEY_9",
        "ESPACIO" | "SPACE" => "KEY_SPACE",
        "INTRO" | "ENTER" => "KEY_ENTER",
        "TAB" | "TABULADOR" => "KEY_TAB",
        "ESCAPE" | "ESC" => "KEY_ESC",
        "RETROCESO" | "BACKSPACE" => "KEY_BACKSPACE",
        "SUPR" | "DELETE" => "KEY_DELETE",
        "INICIO" | "HOME" => "KEY_HOME",
        "FIN" | "END" => "KEY_END",
        "CTRL" | "CONTROL" => "KEY_LEFTCTRL",
        "SHIFT" | "MAYUS" | "MAYÚS" => "KEY_LEFTSHIFT",
        "ALT" => "KEY_LEFTALT",
        "SUPER" | "WIN" => "KEY_LEFTMETA",
        "IZQUIERDA" | "LEFT" | "←" => "KEY_LEFT",
        "DERECHA" | "RIGHT" | "→" => "KEY_RIGHT",
        "ARRIBA" | "UP" | "↑" => "KEY_UP",
        "ABAJO" | "DOWN" | "↓" => "KEY_DOWN",
        "F1" => "KEY_F1", "F2" => "KEY_F2", "F3" => "KEY_F3", "F4" => "KEY_F4",
        "F5" => "KEY_F5", "F6" => "KEY_F6", "F7" => "KEY_F7", "F8" => "KEY_F8",
        "F9" => "KEY_F9", "F10" => "KEY_F10", "F11" => "KEY_F11", "F12" => "KEY_F12",
        _ => return None,
    })
}

fn es_modificador(nombre: &str) -> bool {
    matches!(
        nombre.trim().to_ascii_uppercase().as_str(),
        "CTRL" | "CONTROL" | "SHIFT" | "MAYUS" | "MAYÚS" | "ALT" | "SUPER" | "WIN"
    )
}

/// Analiza una secuencia escrita por el usuario y la convierte a tokens
/// de macro de libratbag. Formato: pasos separados por espacios o comas;
/// cada paso es una tecla («C»), una combinación («Ctrl+C») o una pausa
/// («pausa:300» o «t300», en milisegundos).
pub fn analizar_secuencia(texto: &str) -> Result<Vec<String>, String> {
    if texto.chars().count() > 300 || texto.chars().any(|c| c.is_control()) {
        return Err("La secuencia es demasiado larga o tiene caracteres no válidos.".into());
    }
    let mut tokens: Vec<String> = Vec::new();
    for paso in texto.split(|c: char| c.is_whitespace() || c == ',').filter(|p| !p.is_empty()) {
        if let Some(ms) = paso
            .strip_prefix("pausa:")
            .or_else(|| paso.strip_prefix('t').filter(|resto| resto.bytes().all(|b| b.is_ascii_digit()) && !resto.is_empty()))
        {
            let ms: u32 = ms.parse().map_err(|_| format!("Pausa no válida: «{paso}»"))?;
            if !(5..=5000).contains(&ms) {
                return Err("Las pausas deben estar entre 5 y 5000 ms.".into());
            }
            tokens.push(format!("t{ms}"));
            continue;
        }
        let partes: Vec<&str> = paso.split('+').collect();
        if partes.len() > 4 || partes.iter().any(|p| p.trim().is_empty()) {
            return Err(format!("Paso no válido: «{paso}»"));
        }
        let (modificadores, tecla) = partes.split_at(partes.len() - 1);
        for m in modificadores {
            if !es_modificador(m) {
                return Err(format!("«{m}» no es un modificador (Ctrl, Shift, Alt, Super)."));
            }
        }
        let codigo = codigo_tecla(tecla[0])
            .ok_or_else(|| format!("Tecla no reconocida: «{}»", tecla[0].trim()))?;
        for m in modificadores {
            tokens.push(format!("+{}", codigo_tecla(m).unwrap()));
        }
        tokens.push(codigo.to_string());
        for m in modificadores.iter().rev() {
            tokens.push(format!("-{}", codigo_tecla(m).unwrap()));
        }
    }
    if tokens.is_empty() {
        return Err("La secuencia está vacía. Ejemplo: Ctrl+C pausa:200 Ctrl+V".into());
    }
    if tokens.len() > MAX_PASOS_RATON {
        return Err(format!("Demasiados pasos: máximo {MAX_PASOS_RATON} tokens para el ratón."));
    }
    Ok(tokens)
}

fn ejecutar_ratbagctl(args: &[&str], segundos: &str) -> Result<String, String> {
    if !Path::new("/usr/bin/ratbagctl").is_file() {
        return Err(
            "Sin lectura: ratbagctl no está instalado (paquete libratbag).".into(),
        );
    }
    let output = Command::new("/usr/bin/timeout")
        .args([segundos, "ratbagctl"])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|_| {
            "Sin lectura: ratbagctl no está instalado o no se pudo iniciar (paquete libratbag)."
                .to_owned()
        })?;
    if output.stdout.len() > LIMITE_SALIDA || output.stderr.len() > LIMITE_SALIDA {
        return Err("Sin lectura: ratbagctl devolvió demasiada salida.".into());
    }
    if output.status.code() == Some(124) {
        return Err("Sin lectura: ratbagctl no respondió a tiempo.".into());
    }
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let err = String::from_utf8_lossy(&output.stderr);
    let detalle = err.lines().next().unwrap_or("").trim();
    if detalle.is_empty() {
        Err("ratbagctl no aplicó el cambio. Revisa que ratbagd esté en marcha y el ratón conectado por cable.".into())
    } else {
        Err(format!(
            "ratbagctl no aplicó el cambio: {}",
            detalle.chars().filter(|c| !c.is_control()).take(180).collect::<String>()
        ))
    }
}

fn id_valido(id: &str) -> bool {
    !id.trim().is_empty()
        && id.len() <= 128
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// `ratbagctl list`: (id, modelo) de cada ratón que libratbag ve.
pub fn listar_ratones() -> Result<Vec<(String, String)>, String> {
    let texto = ejecutar_ratbagctl(&["list"], "8s")?;
    if texto.contains("No devices available") {
        return Ok(Vec::new());
    }
    Ok(texto
        .lines()
        .filter_map(|linea| {
            let (id, modelo) = linea.split_once(':')?;
            let id = id.trim();
            let modelo = modelo.trim();
            (id_valido(id) && !modelo.is_empty())
                .then(|| (id.to_string(), modelo.chars().take(120).collect()))
        })
        .collect())
}

/// Asigna una macro de teclas a un botón del ratón. Solo debe llamarse
/// tras la doble confirmación del usuario en la UI.
pub fn asignar_macro_raton(
    id: &str,
    perfil: u8,
    boton: u8,
    tokens: &[String],
) -> Result<String, String> {
    if !id_valido(id) {
        return Err("Identificador de ratón no válido.".into());
    }
    if perfil > 15 || boton > 31 {
        return Err("Perfil o botón fuera de rango.".into());
    }
    if tokens.is_empty() || tokens.len() > MAX_PASOS_RATON {
        return Err("Macro no válida para enviar.".into());
    }
    // Solo tokens generados por analizar_secuencia: KEY_*, +KEY_*, -KEY_*, t<ms>.
    let token_valido = |t: &str| {
        let cuerpo = t.strip_prefix(['+', '-']).unwrap_or(t);
        cuerpo.starts_with("KEY_")
            && cuerpo.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || (t.starts_with('t') && t[1..].bytes().all(|b| b.is_ascii_digit()) && t.len() > 1)
    };
    if !tokens.iter().all(|t| token_valido(t)) {
        return Err("La macro contiene pasos que no caben en el ratón.".into());
    }
    let p = perfil.to_string();
    let b = boton.to_string();
    let mut args: Vec<&str> = vec!["profile", &p, "button", &b, "action", "set", "macro"];
    args.extend(tokens.iter().map(String::as_str));
    args.push(id);
    ejecutar_ratbagctl(&args, "10s")?;
    Ok(format!(
        "Macro enviada al botón {boton} del perfil {perfil} con ratbagctl. La correspondencia con el botón físico sigue «Sin verificar»: pruébalo y, si no es ese botón, repite con otro número."
    ))
}

// ---------------------------------------------------------------------
// Teclado Serike V2: combinaciones gestionadas por Khaos
// ---------------------------------------------------------------------

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AsignacionTeclado {
    /// Combinación normalizada, p. ej. «Ctrl+Alt+T».
    pub combinacion: String,
    /// Nombre de una macro de escritorio de Khaos.
    pub macro_nombre: String,
}

/// Valida y normaliza una combinación. Exige al menos un modificador para
/// no secuestrar una tecla normal de escritura.
pub fn validar_combinacion(texto: &str) -> Result<String, String> {
    let partes: Vec<&str> = texto.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
    if partes.len() < 2 || partes.len() > 4 {
        return Err("Usa un modificador y una tecla, p. ej. Ctrl+Alt+T.".into());
    }
    let (modificadores, tecla) = partes.split_at(partes.len() - 1);
    let mut normalizados: Vec<String> = Vec::new();
    for m in modificadores {
        let nombre = match m.to_ascii_uppercase().as_str() {
            "CTRL" | "CONTROL" => "Ctrl",
            "SHIFT" | "MAYUS" | "MAYÚS" => "Shift",
            "ALT" => "Alt",
            "SUPER" | "WIN" => "Super",
            _ => return Err(format!("«{m}» no es un modificador (Ctrl, Shift, Alt, Super).")),
        };
        if normalizados.iter().any(|n| n == nombre) {
            return Err("Modificador repetido en la combinación.".into());
        }
        normalizados.push(nombre.to_string());
    }
    if es_modificador(tecla[0]) || codigo_tecla(tecla[0]).is_none() {
        return Err(format!("Tecla final no reconocida: «{}»", tecla[0]));
    }
    normalizados.push(tecla[0].to_ascii_uppercase());
    Ok(normalizados.join("+"))
}

impl AsignacionTeclado {
    pub fn validar(&self) -> Result<(), String> {
        if validar_combinacion(&self.combinacion)? != self.combinacion {
            return Err("Combinación no normalizada.".into());
        }
        if self.macro_nombre.trim().is_empty()
            || self.macro_nombre.chars().count() > 45
            || self.macro_nombre.chars().any(|c| c.is_control() || c == '"' || c == '\'')
        {
            return Err("Nombre de macro no válido.".into());
        }
        Ok(())
    }

    /// Línea `bind` de Hyprland que dispara la macro llamando a Khaos.
    /// Es texto para que el usuario lo pegue en su configuración; Khaos
    /// no toca la configuración de Hyprland por su cuenta.
    pub fn linea_hyprland(&self, ejecutable: &str) -> String {
        let partes: Vec<&str> = self.combinacion.split('+').collect();
        let (modificadores, tecla) = partes.split_at(partes.len() - 1);
        let mods = modificadores
            .iter()
            .map(|m| match *m {
                "Ctrl" => "CTRL",
                "Shift" => "SHIFT",
                "Alt" => "ALT",
                _ => "SUPER",
            })
            .collect::<Vec<_>>()
            .join(" ");
        let tecla_hypr = match tecla[0] {
            "ESPACIO" => "space".to_string(),
            "INTRO" => "Return".to_string(),
            "ESCAPE" => "Escape".to_string(),
            "TAB" => "Tab".to_string(),
            otra => otra.to_string(),
        };
        format!(
            "bind = {mods}, {tecla_hypr}, exec, {ejecutable} --macro \"{}\"",
            self.macro_nombre
        )
    }
}

fn ruta_teclado() -> io::Result<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|p| Path::new(p).is_absolute())
                .map(|p| Path::new(&p).join(".config"))
        })
        .ok_or_else(|| io::Error::other("No se encontró la carpeta de configuración"))?;
    Ok(base.join("khos-rust/teclado-macros.json"))
}

pub fn codificar_asignaciones(asignaciones: &[AsignacionTeclado]) -> String {
    json!(asignaciones
        .iter()
        .map(|a| json!({"combinacion": a.combinacion, "macro": a.macro_nombre}))
        .collect::<Vec<_>>())
    .to_string()
}

pub fn decodificar_asignaciones(s: &str) -> Result<Vec<AsignacionTeclado>, String> {
    if s.len() > 32768 {
        return Err("El archivo de asignaciones es demasiado grande".into());
    }
    let v: Value =
        serde_json::from_str(s).map_err(|_| "El archivo de asignaciones no es un JSON válido".to_string())?;
    let lista = v
        .as_array()
        .filter(|a| a.len() <= MAX_ASIGNACIONES)
        .ok_or("Formato de asignaciones no reconocido")?;
    let mut salida = Vec::new();
    for entrada in lista {
        let asignacion = AsignacionTeclado {
            combinacion: entrada
                .get("combinacion")
                .and_then(Value::as_str)
                .ok_or("Combinación no válida")?
                .to_string(),
            macro_nombre: entrada
                .get("macro")
                .and_then(Value::as_str)
                .ok_or("Nombre de macro no válido")?
                .to_string(),
        };
        asignacion.validar()?;
        if salida.iter().any(|a: &AsignacionTeclado| a.combinacion == asignacion.combinacion) {
            return Err("Hay dos asignaciones con la misma combinación.".into());
        }
        salida.push(asignacion);
    }
    Ok(salida)
}

pub fn cargar_asignaciones() -> Result<Vec<AsignacionTeclado>, String> {
    let path = ruta_teclado().map_err(|e| e.to_string())?;
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() && meta.len() <= 32768 => (),
        Ok(_) => return Err("KHOS no abre enlaces ni archivos de asignaciones demasiado grandes".into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.to_string()),
    }
    decodificar_asignaciones(&fs::read_to_string(path).map_err(|e| e.to_string())?)
}

pub fn guardar_asignaciones(asignaciones: &[AsignacionTeclado]) -> Result<(), String> {
    if asignaciones.len() > MAX_ASIGNACIONES {
        return Err("Demasiadas asignaciones de teclado.".into());
    }
    let encoded = codificar_asignaciones(asignaciones);
    decodificar_asignaciones(&encoded)?;
    let path = ruta_teclado().map_err(|e| e.to_string())?;
    let parent = path.parent().ok_or("No hay carpeta de configuración")?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(parent)
        .map_err(|e| e.to_string())?;
    let meta = fs::symlink_metadata(parent).map_err(|e| e.to_string())?;
    if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 {
        return Err("La carpeta de KHOS no es privada".into());
    }
    let stage = parent.join(format!(".teclado-macros-{}.tmp", std::process::id()));
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&stage)
        .map_err(|e| e.to_string())?;
    let result = f
        .write_all(encoded.as_bytes())
        .and_then(|_| f.sync_all())
        .and_then(|_| fs::rename(&stage, &path));
    if result.is_err() {
        let _ = fs::remove_file(stage);
    }
    result.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secuencia_a_tokens_ratbag() {
        assert_eq!(
            analizar_secuencia("Ctrl+C pausa:200 Ctrl+V").unwrap(),
            vec!["+KEY_LEFTCTRL", "KEY_C", "-KEY_LEFTCTRL", "t200", "+KEY_LEFTCTRL", "KEY_V", "-KEY_LEFTCTRL"]
        );
        assert_eq!(analizar_secuencia("Espacio").unwrap(), vec!["KEY_SPACE"]);
        assert!(analizar_secuencia("").is_err());
        assert!(analizar_secuencia("Ctrl+Inventada").is_err());
        assert!(analizar_secuencia("A+B").is_err());
        assert!(analizar_secuencia("pausa:1").is_err());
        assert!(analizar_secuencia("clic").is_err());
    }

    #[test]
    fn asignar_valida_antes_de_ejecutar() {
        // Estos errores llegan sin tocar ratbagctl.
        assert!(asignar_macro_raton("mal;id", 0, 4, &["KEY_A".into()]).is_err());
        assert!(asignar_macro_raton("buen-id", 0, 99, &["KEY_A".into()]).is_err());
        assert!(asignar_macro_raton("buen-id", 0, 4, &[]).is_err());
        assert!(asignar_macro_raton("buen-id", 0, 4, &["clic".into()]).is_err());
    }

    #[test]
    fn combinaciones_de_teclado() {
        assert_eq!(validar_combinacion("ctrl+alt+t").unwrap(), "Ctrl+Alt+T");
        assert_eq!(validar_combinacion("Super+F5").unwrap(), "Super+F5");
        assert!(validar_combinacion("T").is_err());
        assert!(validar_combinacion("Ctrl+Ctrl+T").is_err());
        assert!(validar_combinacion("Ctrl+Inventada").is_err());
    }

    #[test]
    fn asignaciones_round_trip_y_linea_hyprland() {
        let lista = vec![AsignacionTeclado {
            combinacion: "Ctrl+Alt+T".into(),
            macro_nombre: "Trabajo".into(),
        }];
        assert_eq!(decodificar_asignaciones(&codificar_asignaciones(&lista)).unwrap(), lista);
        assert_eq!(
            lista[0].linea_hyprland("khos-rust"),
            "bind = CTRL ALT, T, exec, khos-rust --macro \"Trabajo\""
        );
        let duplicada = vec![lista[0].clone(), lista[0].clone()];
        assert!(decodificar_asignaciones(&codificar_asignaciones(&duplicada)).is_err());
    }
}
