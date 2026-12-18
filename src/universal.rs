//! Detección universal de hardware para cualquier usuario y cualquier
//! dispositivo, sin codificar modelos concretos.
//!
//! Fuentes reales, todas en solo lectura salvo lo ya existente en Khaos:
//! - Ratones: `ratbagctl list` (libratbag). Capacidad: macros de teclas
//!   en botones con doble confirmación (vía ya existente).
//! - Auriculares: `headsetcontrol -o json` sin fijar un modelo.
//! - Iluminación: `openrgb --list-devices`, con los modos y zonas que
//!   cada dispositivo declara él mismo.
//! - Teclados y otros HID: inventario de solo lectura desde
//!   `/proc/bus/input/devices` y sysfs USB. Solo inventario: no se
//!   escribe en ningún dispositivo por esta vía.
//!
//! Si falta una herramienta, se dice en español claro y se ofrece el
//! comando de instalación para copiar; Khaos nunca instala nada por su
//! cuenta. Sin hardware se devuelve un inventario vacío con los pasos a
//! seguir, nunca datos inventados. Lo no probado en hardware real es
//! «Sin verificar» / «Sin lectura».

use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const LIMITE_SALIDA: usize = 256 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo {
    Raton,
    Teclado,
    Auriculares,
    Iluminacion,
    Otro,
}

impl Tipo {
    pub fn label(self) -> &'static str {
        match self {
            Self::Raton => "Ratón",
            Self::Teclado => "Teclado",
            Self::Auriculares => "Auriculares",
            Self::Iluminacion => "Iluminación RGB",
            Self::Otro => "Dispositivo HID",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Detectado {
    pub nombre: String,
    pub tipo: Tipo,
    /// Herramienta que lo detectó («libratbag», «HeadsetControl»…).
    pub via: String,
    /// Solo capacidades que la herramienta declara de verdad.
    pub capacidades: Vec<String>,
    pub bateria: Option<u64>,
    pub detalle: String,
    /// Identificador para actuar sobre él: id de libratbag, «vid:pid»
    /// de HeadsetControl o USB. Vacío si la vía no da ninguno.
    pub id: String,
    /// Índice en OpenRGB si se detectó por esa vía.
    pub indice_openrgb: Option<u32>,
    /// Modos RGB que el propio dispositivo declara en OpenRGB.
    pub modos: Vec<String>,
    /// Zonas RGB que declara en OpenRGB.
    pub zonas: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Herramienta {
    pub nombre: &'static str,
    pub binario: &'static str,
    pub instalada: bool,
    pub para_que: &'static str,
    pub comando_arch: &'static str,
    pub comando_debian: &'static str,
    pub comando_fedora: &'static str,
}

impl Herramienta {
    /// Aviso de degradación elegante cuando la herramienta no está.
    pub fn aviso_falta(&self) -> String {
        format!(
            "{} no está instalado: {} Sin él, esa parte queda «Sin lectura»; el resto de Khaos sigue funcionando. Para instalarlo en Arch/CachyOS: {} · Debian/Ubuntu: {} · Fedora: {}",
            self.nombre, self.para_que, self.comando_arch, self.comando_debian, self.comando_fedora
        )
    }
}

const CATALOGO: [(&str, &str, &str, &str, &str, &str); 9] = [
    (
        "OpenRGB",
        "/usr/bin/openrgb",
        "controla la iluminación RGB de ratones, teclados, auriculares, placas y tiras que OpenRGB soporte.",
        "sudo pacman -S openrgb",
        "sudo apt install openrgb",
        "sudo dnf install openrgb",
    ),
    (
        "libratbag (ratbagctl)",
        "/usr/bin/ratbagctl",
        "detecta ratones gaming y permite asignar macros de teclas a sus botones.",
        "sudo pacman -S libratbag",
        "sudo apt install ratbagd",
        "sudo dnf install libratbag-ratbagd",
    ),
    (
        "HeadsetControl",
        "/usr/bin/headsetcontrol",
        "lee la batería y ajusta luces y retorno de micrófono en auriculares compatibles.",
        "sudo pacman -S headsetcontrol",
        "sudo apt install headsetcontrol",
        "sudo dnf install headsetcontrol",
    ),
    (
        "Solaar",
        "/usr/bin/solaar",
        "lee batería y PPP de ratones y teclados inalámbricos compatibles con su protocolo.",
        "sudo pacman -S solaar",
        "sudo apt install solaar",
        "sudo dnf install solaar",
    ),
    (
        "OpenRazer",
        "/usr/bin/openrazer-daemon",
        "controla ratones, teclados y luces Razer en Linux (DPI, RGB y ajustes que el dispositivo declare).",
        "sudo pacman -S openrazer-daemon",
        "sudo apt install openrazer-daemon",
        "sudo dnf install openrazer-daemon",
    ),
    (
        "ckb-next",
        "/usr/bin/ckb-next-daemon",
        "controla teclados, ratones y RGB Corsair en Linux.",
        "sudo pacman -S ckb-next",
        "sudo apt install ckb-next",
        "sudo dnf install ckb-next",
    ),
    (
        "liquidctl",
        "/usr/bin/liquidctl",
        "controla refrigeración líquida, ventiladores y luces de controladores compatibles.",
        "sudo pacman -S liquidctl",
        "sudo apt install liquidctl",
        "sudo dnf install liquidctl",
    ),
    (
        "BlueZ (bluetoothctl)",
        "/usr/bin/bluetoothctl",
        "detecta dispositivos Bluetooth emparejados y conectados con su nombre real, en solo lectura.",
        "sudo pacman -S bluez-utils",
        "sudo apt install bluez",
        "sudo dnf install bluez",
    ),
    (
        "espeak-ng",
        "/usr/bin/espeak-ng",
        "dice el porcentaje exacto de batería con voz en español; sin él se usan los sonidos de Khaos.",
        "sudo pacman -S espeak-ng",
        "sudo apt install espeak-ng",
        "sudo dnf install espeak-ng",
    ),
];

pub fn herramientas_en(directorio: &Path) -> Vec<Herramienta> {
    CATALOGO
        .iter()
        .map(|(nombre, binario, para_que, arch, debian, fedora)| {
            let nombre_bin = Path::new(binario)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            Herramienta {
                nombre,
                binario,
                instalada: directorio.join(nombre_bin).is_file(),
                para_que,
                comando_arch: arch,
                comando_debian: debian,
                comando_fedora: fedora,
            }
        })
        .collect()
}

pub fn herramientas() -> Vec<Herramienta> {
    herramientas_en(Path::new("/usr/bin"))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inventario {
    pub dispositivos: Vec<Detectado>,
    pub herramientas: Vec<Herramienta>,
    /// Avisos honestos: herramienta que falta, fuente sin lectura…
    pub avisos: Vec<String>,
}

impl Inventario {
    pub fn faltantes(&self) -> Vec<&Herramienta> {
        self.herramientas.iter().filter(|h| !h.instalada).collect()
    }

    /// Pasos amables cuando no se detecta nada: nunca se inventa un
    /// dispositivo para rellenar la pantalla.
    pub fn pasos_sin_hardware(&self) -> Vec<&'static str> {
        if !self.dispositivos.is_empty() {
            return Vec::new();
        }
        vec![
            "Conecta el dispositivo por cable USB (muchos ratones gaming solo se dejan configurar por cable).",
            "Instala la herramienta de su tipo: OpenRGB para luces, libratbag para ratones, HeadsetControl para auriculares.",
            "Si la herramienta lo ve pero Khaos no puede leerlo, revisa los permisos udev de esta pantalla.",
            "Pulsa «Buscar dispositivos» otra vez. Hasta entonces, todo queda «Sin lectura».",
        ]
    }
}

/// Ejecuta una herramienta con argumentos fijos, sin shell, con tiempo
/// límite y salida limitada. `programa` es siempre una ruta absoluta de
/// la lista conocida de Khaos.
fn ejecutar(programa: &str, args: &[&str], segundos: &str) -> Result<String, String> {
    if !Path::new(programa).is_file() {
        return Err(format!("{programa} no está instalado."));
    }
    let output = Command::new("/usr/bin/timeout")
        .args([segundos, programa])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|_| format!("No se pudo ejecutar {programa}."))?;
    if output.stdout.len() > LIMITE_SALIDA {
        return Err(format!("{programa} devolvió demasiada salida."));
    }
    if output.status.code() == Some(124) {
        return Err(format!("{programa} no respondió a tiempo."));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// `ratbagctl list`: una línea «id: Modelo» por ratón.
pub fn analizar_ratbagctl(texto: &str) -> Vec<Detectado> {
    if texto.contains("No devices available") {
        return Vec::new();
    }
    texto
        .lines()
        .filter_map(|linea| {
            let (id, modelo) = linea.split_once(':')?;
            let id = id.trim();
            let modelo = modelo.trim();
            if id.is_empty()
                || modelo.is_empty()
                || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            {
                return None;
            }
            Some(Detectado {
                nombre: modelo.chars().take(120).collect(),
                tipo: Tipo::Raton,
                via: "libratbag".into(),
                capacidades: vec![
                    "Macros de teclas en botones (doble confirmación)".into(),
                    "Perfiles del ratón según libratbag".into(),
                ],
                bateria: None,
                detalle: format!("Identificador libratbag: {id}. PPP y frecuencia solo si libratbag los expone para este modelo: «Sin verificar» hasta leerlos."),
                id: id.to_string(),
                indice_openrgb: None,
                modos: Vec::new(),
                zonas: Vec::new(),
            })
        })
        .collect()
}

/// `headsetcontrol -o json` sin fijar modelo: todos los auriculares que
/// HeadsetControl soporte. La batería solo aparece si viene en el JSON.
pub fn analizar_headsetcontrol(texto: &str) -> Vec<Detectado> {
    let Ok(v) = serde_json::from_str::<Value>(texto) else {
        return Vec::new();
    };
    let Some(lista) = v.get("devices").and_then(Value::as_array) else {
        return Vec::new();
    };
    lista
        .iter()
        .filter_map(|d| {
            let nombre = d
                .get("device")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())?
                .chars()
                .take(120)
                .collect::<String>();
            let bateria = d
                .get("battery")
                .and_then(|b| b.get("level"))
                .and_then(Value::as_u64)
                .filter(|n| *n <= 100);
            let mut capacidades = vec!["Batería (si el modelo la informa)".to_string()];
            if d.get("capabilities").is_some() {
                capacidades.push("Capacidades declaradas por HeadsetControl".into());
            }
            let vid_pid = match (
                d.get("idVendor").and_then(Value::as_str),
                d.get("idProduct").and_then(Value::as_str),
            ) {
                (Some(v), Some(p)) if !v.is_empty() && !p.is_empty() => {
                    format!("{}:{}", v.to_lowercase(), p.to_lowercase())
                }
                _ => String::new(),
            };
            Some(Detectado {
                nombre,
                tipo: Tipo::Auriculares,
                via: "HeadsetControl".into(),
                capacidades,
                bateria,
                detalle: if bateria.is_some() {
                    "Batería leída por HeadsetControl.".into()
                } else {
                    "Sin lectura de batería en este momento.".into()
                },
                id: vid_pid,
                indice_openrgb: None,
                modos: Vec::new(),
                zonas: Vec::new(),
            })
        })
        .collect()
}

/// Dispositivos de iluminación que OpenRGB declara, con sus modos y
/// zonas reales. Reutiliza el analizador de la sección Iluminación.
pub fn desde_openrgb(vistos: &[crate::iluminacion::VistoOpenRgb]) -> Vec<Detectado> {
    vistos
        .iter()
        .map(|v| {
            let nombre = v.nombre.to_ascii_lowercase();
            // Heurística por nombre cuando OpenRGB no da el tipo en el
            // listado analizado; si no encaja, iluminación genérica.
            let contiene = |patrones: &[&str]| patrones.iter().any(|p| nombre.contains(p));
            let tipo = if contiene(&["keyboard", "teclado", "k70", "apex", "blackwidow", "serike", "keychron"]) {
                Tipo::Teclado
            } else if contiene(&["headset", "auricular", "arctis", "g733", "void", "cloud"]) {
                Tipo::Auriculares
            } else if contiene(&["mouse", "ratón", "g502", "deathadder", "viper", "basilisk", "rival", "harpoon", "gladius", "model o", "kone", "mm710", "pulsefire"]) {
                Tipo::Raton
            } else {
                Tipo::Iluminacion
            };
            let mut capacidades = Vec::new();
            if !v.modos.is_empty() {
                capacidades.push(format!("Efectos RGB: {}", v.modos.join(", ")));
            }
            if !v.zonas.is_empty() {
                capacidades.push(format!("Zonas: {}", v.zonas.join(", ")));
            }
            if capacidades.is_empty() {
                capacidades.push("Iluminación RGB (modos no legibles: «Sin verificar»)".into());
            }
            Detectado {
                nombre: v.nombre.clone(),
                tipo,
                via: "OpenRGB".into(),
                capacidades,
                bateria: None,
                detalle: format!("Índice OpenRGB {}. Solo se aplican modos que el propio dispositivo declara.", v.indice),
                id: String::new(),
                indice_openrgb: Some(v.indice),
                modos: v.modos.clone(),
                zonas: v.zonas.clone(),
            }
        })
        .collect()
}

/// Inventario genérico de entrada desde `/proc/bus/input/devices`
/// (solo lectura): teclados y ratones HID que el kernel ya conoce.
/// Esto no da control sobre ellos; solo los lista con honestidad.
pub fn analizar_input_devices(texto: &str) -> Vec<Detectado> {
    let mut salida = Vec::new();
    let mut nombre: Option<String> = None;
    for linea in texto.lines() {
        if let Some(n) = linea.strip_prefix("N: Name=") {
            nombre = Some(n.trim().trim_matches('"').chars().take(120).collect());
        } else if let Some(h) = linea.strip_prefix("H: Handlers=") {
            if let Some(nombre) = nombre.take() {
                if nombre.is_empty() {
                    continue;
                }
                let tipo = if h.contains("kbd") {
                    Tipo::Teclado
                } else if h.contains("mouse") {
                    Tipo::Raton
                } else {
                    Tipo::Otro
                };
                if tipo != Tipo::Otro {
                    salida.push(Detectado {
                        nombre,
                        tipo,
                        via: "Kernel (solo inventario)".into(),
                        capacidades: vec![
                            "Inventario de solo lectura".into(),
                            "Macros por combinación de teclas desde Khaos".into(),
                        ],
                        bateria: None,
                        detalle: "El kernel lo conoce como dispositivo de entrada. Khaos no escribe en él por esta vía; colores y memoria interna dependen de OpenRGB/libratbag y quedan «Sin verificar».".into(),
                        id: String::new(),
                        indice_openrgb: None,
                        modos: Vec::new(),
                        zonas: Vec::new(),
                    });
                }
            }
        }
    }
    salida
}

/// Inventario USB genérico desde sysfs (solo lectura): cualquier
/// dispositivo con nombre de producto. Sirve para que el usuario vea
/// que su hardware está conectado aunque ninguna herramienta lo soporte
/// todavía, sin fingir capacidades.
pub fn inventario_usb(dir: &Path) -> Vec<Detectado> {
    let mut salida = Vec::new();
    let Ok(entradas) = fs::read_dir(dir) else {
        return salida;
    };
    for entrada in entradas.flatten() {
        let base = entrada.path();
        let leer = |nombre: &str| {
            fs::read_to_string(base.join(nombre))
                .ok()
                .map(|s| s.trim().chars().take(80).collect::<String>())
                .filter(|s| !s.is_empty())
        };
        let Some(producto) = leer("product") else { continue };
        let fabricante = leer("manufacturer").unwrap_or_default();
        let vid = leer("idVendor").unwrap_or_default();
        let pid = leer("idProduct").unwrap_or_default();
        if vid.is_empty() || pid.is_empty() {
            continue;
        }
        let nombre = if fabricante.is_empty() {
            producto
        } else {
            format!("{fabricante} {producto}")
        };
        salida.push(Detectado {
            nombre: nombre.chars().take(120).collect(),
            tipo: Tipo::Otro,
            via: "USB (solo inventario)".into(),
            capacidades: vec!["Inventario de solo lectura".into()],
            bateria: None,
            detalle: format!(
                "USB {vid}:{pid}. Que aparezca aquí solo confirma la conexión; el control depende de OpenRGB, libratbag o HeadsetControl y queda «Sin verificar»."
            ),
            id: format!("{vid}:{pid}"),
            indice_openrgb: None,
            modos: Vec::new(),
            zonas: Vec::new(),
        });
        if salida.len() >= 64 {
            break;
        }
    }
    salida
}

/// `bluetoothctl devices`: líneas «Device AA:BB:… Nombre real».
/// Solo lectura: listar lo emparejado/conocido, nunca emparejar.
pub fn analizar_bluetoothctl_dispositivos(texto: &str) -> Vec<(String, String)> {
    texto
        .lines()
        .filter_map(|linea| {
            let resto = linea.trim().strip_prefix("Device ")?;
            let (mac, nombre) = resto.split_once(' ')?;
            let mac = mac.trim();
            let nombre = nombre.trim();
            let mac_valida = mac.len() == 17
                && mac.bytes().enumerate().all(|(i, b)| {
                    if i % 3 == 2 { b == b':' } else { b.is_ascii_hexdigit() }
                });
            if !mac_valida || nombre.is_empty() {
                return None;
            }
            Some((mac.to_string(), nombre.chars().take(120).collect()))
        })
        .take(32)
        .collect()
}

/// `bluetoothctl info <MAC>`: nombre, icono (tipo), conectado o solo
/// emparejado y batería si BlueZ la expone. Sin datos inventados.
pub fn analizar_bluetoothctl_info(mac: &str, nombre_listado: &str, texto: &str) -> Detectado {
    let campo = |clave: &str| {
        texto.lines().find_map(|l| {
            l.trim().strip_prefix(clave).map(|v| v.trim().to_string())
        })
    };
    let nombre = campo("Name:")
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| nombre_listado.to_string());
    let icono = campo("Icon:").unwrap_or_default().to_ascii_lowercase();
    let tipo = if icono.contains("mouse") {
        Tipo::Raton
    } else if icono.contains("keyboard") {
        Tipo::Teclado
    } else if icono.contains("headset") || icono.contains("headphone") || icono.contains("audio") {
        Tipo::Auriculares
    } else {
        Tipo::Otro
    };
    let conectado = campo("Connected:").is_some_and(|v| v.eq_ignore_ascii_case("yes"));
    let bateria = campo("Battery Percentage:")
        .and_then(|v| {
            // «0x55 (85)» o «85».
            v.split('(').nth(1)
                .and_then(|r| r.trim_end_matches(')').trim().parse::<u64>().ok())
                .or_else(|| v.parse::<u64>().ok())
        })
        .filter(|n| *n <= 100);
    let mut capacidades = vec![if conectado {
        "Bluetooth conectado".to_string()
    } else {
        "Bluetooth emparejado (no conectado)".to_string()
    }];
    if bateria.is_some() {
        capacidades.push("Batería leída por BlueZ".into());
    }
    Detectado {
        nombre: nombre.chars().take(120).collect(),
        tipo,
        via: "Bluetooth (BlueZ)".into(),
        capacidades,
        bateria,
        detalle: format!(
            "Bluetooth {mac} · {}. Detección en solo lectura: Khaos no empareja ni conecta nada automáticamente.",
            if conectado { "conectado" } else { "emparejado, no conectado" }
        ),
        id: mac.to_string(),
        indice_openrgb: None,
        modos: Vec::new(),
        zonas: Vec::new(),
    }
}

/// Busca dispositivos Bluetooth con BlueZ en solo lectura. Sin
/// adaptador o sin respuesta: error honesto «Sin lectura».
pub fn detectar_bluetooth() -> Result<Vec<Detectado>, String> {
    let listado = ejecutar("/usr/bin/bluetoothctl", &["devices"], "8s")
        .map_err(|_| "Bluetooth: «Sin lectura» (BlueZ/bluetoothctl no disponible o sin adaptador).".to_string())?;
    let conocidos = analizar_bluetoothctl_dispositivos(&listado);
    let mut salida = Vec::new();
    for (mac, nombre) in conocidos.into_iter().take(16) {
        // info es solo lectura; si falla, se lista con lo conocido.
        let info = ejecutar("/usr/bin/bluetoothctl", &["info", &mac], "8s").unwrap_or_default();
        salida.push(analizar_bluetoothctl_info(&mac, &nombre, &info));
    }
    Ok(salida)
}

fn fusionar(inventario: &mut Inventario, nuevos: Vec<Detectado>) {
    for d in nuevos {
        let repetido = inventario
            .dispositivos
            .iter()
            .any(|x| x.nombre.eq_ignore_ascii_case(&d.nombre) && x.tipo == d.tipo && x.via == d.via);
        if !repetido {
            inventario.dispositivos.push(d);
        }
    }
}

/// Busca dispositivos con todas las fuentes disponibles. Cada fuente
/// que falta o falla deja un aviso; ninguna inventa resultados.
pub fn detectar_todo() -> Inventario {
    let mut inventario = Inventario {
        dispositivos: Vec::new(),
        herramientas: herramientas(),
        avisos: Vec::new(),
    };
    match ejecutar("/usr/bin/ratbagctl", &["list"], "8s") {
        Ok(texto) => fusionar(&mut inventario, analizar_ratbagctl(&texto)),
        Err(_) => inventario
            .avisos
            .push("Ratones: «Sin lectura» (ratbagctl no disponible o sin respuesta).".into()),
    }
    match ejecutar("/usr/bin/headsetcontrol", &["-o", "json"], "8s") {
        Ok(texto) => fusionar(&mut inventario, analizar_headsetcontrol(&texto)),
        Err(_) => inventario
            .avisos
            .push("Auriculares: «Sin lectura» (HeadsetControl no disponible o sin respuesta).".into()),
    }
    match crate::iluminacion::detectar_openrgb() {
        Ok(vistos) => fusionar(&mut inventario, desde_openrgb(&vistos)),
        Err(e) => inventario.avisos.push(format!("Iluminación: {e}")),
    }
    if let Ok(texto) = fs::read_to_string("/proc/bus/input/devices") {
        fusionar(&mut inventario, analizar_input_devices(&texto));
    }
    fusionar(
        &mut inventario,
        inventario_usb(Path::new("/sys/bus/usb/devices")),
    );
    match detectar_bluetooth() {
        Ok(bluetooth) => fusionar(&mut inventario, bluetooth),
        Err(e) => inventario.avisos.push(e),
    }
    inventario
}

/// Reglas udev sugeridas para que el usuario pueda leer sus
/// dispositivos sin root. Son genéricas (hidraw y USB de entrada) y se
/// ofrecen para copiar: Khaos no escribe en /etc sin doble confirmación
/// explícita en la interfaz.
pub const REGLAS_UDEV: &str = "\
# Khaos: acceso de usuario a dispositivos HID para OpenRGB, libratbag
# y HeadsetControl. Revisa estas reglas antes de instalarlas: dan
# acceso de lectura/escritura a los dispositivos hidraw de tu sesión.
KERNEL==\"hidraw*\", SUBSYSTEM==\"hidraw\", TAG+=\"uaccess\"
SUBSYSTEM==\"usb\", ATTR{idVendor}==\"*\", TAG+=\"uaccess\"
";

pub const RUTA_REGLAS_UDEV: &str = "/etc/udev/rules.d/60-khaos.rules";

/// Instala las reglas udev solo con doble confirmación explícita.
/// Usa pkexec (el diálogo gráfico del sistema pide la contraseña);
/// Khaos nunca pide ni guarda contraseñas.
pub fn instalar_reglas_udev(confirmado_doble: bool) -> Result<String, String> {
    if !confirmado_doble {
        return Err(
            "No se ha escrito nada: hacen falta las dos confirmaciones de la interfaz.".into(),
        );
    }
    if !Path::new("/usr/bin/pkexec").is_file() {
        return Err(format!(
            "«Sin verificar»: pkexec no está disponible. Copia las reglas a mano en {RUTA_REGLAS_UDEV} y recarga con: sudo udevadm control --reload-rules && sudo udevadm trigger"
        ));
    }
    let mut hijo = Command::new("/usr/bin/timeout")
        .args(["60s", "/usr/bin/pkexec", "/usr/bin/tee", RUTA_REGLAS_UDEV])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "No se pudo iniciar pkexec.".to_string())?;
    if let Some(mut entrada) = hijo.stdin.take() {
        let _ = entrada.write_all(REGLAS_UDEV.as_bytes());
    }
    match hijo.wait() {
        Ok(estado) if estado.success() => Ok(format!(
            "Reglas escritas en {RUTA_REGLAS_UDEV}. Recarga udev y reconecta el dispositivo: sudo udevadm control --reload-rules && sudo udevadm trigger"
        )),
        _ => Err(
            "No se escribieron las reglas (cancelado o sin permiso). No se ha cambiado nada."
                .into(),
        ),
    }
}

// ---------- Perfiles exportables / importables (JSON) ----------

pub const FORMATO_PERFIL: &str = "khaos-perfil";
pub const VERSION_PERFIL: u64 = 1;
const LIMITE_PERFIL: usize = 128 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct PerfilImportado {
    pub nombre: String,
    pub iluminacion: crate::iluminacion::Config,
    pub macros: Vec<crate::macro_pad::Macro>,
    pub teclado: Vec<crate::macros_dispositivos::AsignacionTeclado>,
}

/// Exporta un perfil global (iluminación + macros + combinaciones de
/// teclado) a JSON para compartir entre usuarios. Sin datos personales:
/// solo nombres de perfil/macro que el propio usuario escribió.
pub fn exportar_perfil(
    nombre: &str,
    iluminacion: &crate::iluminacion::Config,
    macros: &[crate::macro_pad::Macro],
    teclado: &[crate::macros_dispositivos::AsignacionTeclado],
) -> Result<String, String> {
    let nombre = nombre.trim();
    if nombre.is_empty()
        || nombre.chars().count() > 45
        || nombre.chars().any(|c| c.is_control())
    {
        return Err("Nombre de perfil no válido.".into());
    }
    let valor = json!({
        "formato": FORMATO_PERFIL,
        "version": VERSION_PERFIL,
        "nombre": nombre,
        "iluminacion": serde_json::from_str::<Value>(&crate::iluminacion::codificar(iluminacion))
            .map_err(|_| "No se pudo codificar la iluminación".to_string())?,
        "macros": serde_json::from_str::<Value>(&crate::macro_pad::codificar(macros))
            .map_err(|_| "No se pudieron codificar las macros".to_string())?,
        "teclado": serde_json::from_str::<Value>(
            &crate::macros_dispositivos::codificar_asignaciones(teclado))
            .map_err(|_| "No se pudieron codificar las combinaciones".to_string())?,
    });
    let texto = serde_json::to_string_pretty(&valor)
        .map_err(|_| "No se pudo generar el perfil".to_string())?;
    // Lo exportado debe poder importarse: validación completa.
    importar_perfil(&texto)?;
    Ok(texto)
}

/// Importa un perfil con validación completa de cada parte. Nada se
/// aplica aquí: la interfaz decide y guarda con las vías de siempre.
pub fn importar_perfil(texto: &str) -> Result<PerfilImportado, String> {
    if texto.len() > LIMITE_PERFIL {
        return Err("El perfil es demasiado grande.".into());
    }
    let v: Value = serde_json::from_str(texto)
        .map_err(|_| "El perfil no es un JSON válido.".to_string())?;
    if v.get("formato").and_then(Value::as_str) != Some(FORMATO_PERFIL) {
        return Err("No es un perfil de Khaos (falta el formato «khaos-perfil»).".into());
    }
    if v.get("version").and_then(Value::as_u64) != Some(VERSION_PERFIL) {
        return Err("Versión de perfil no soportada por este Khaos.".into());
    }
    let nombre = v
        .get("nombre")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|n| !n.is_empty() && n.chars().count() <= 45 && !n.chars().any(|c| c.is_control()))
        .ok_or("Nombre de perfil no válido.")?
        .to_string();
    let parte = |clave: &str| -> Result<String, String> {
        v.get(clave)
            .map(|x| x.to_string())
            .ok_or_else(|| format!("Al perfil le falta la parte «{clave}»."))
    };
    Ok(PerfilImportado {
        nombre,
        iluminacion: crate::iluminacion::decodificar(&parte("iluminacion")?)
            .map_err(|e| format!("Iluminación del perfil no válida: {e}"))?,
        macros: crate::macro_pad::decodificar(&parte("macros")?)
            .map_err(|e| format!("Macros del perfil no válidas: {e}"))?,
        teclado: crate::macros_dispositivos::decodificar_asignaciones(&parte("teclado")?)
            .map_err(|e| format!("Combinaciones del perfil no válidas: {e}"))?,
    })
}

// ---------- Bienvenida de primera vez ----------

fn dir_config() -> io::Result<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|p| Path::new(p).is_absolute())
                .map(|p| Path::new(&p).join(".config"))
        })
        .ok_or_else(|| io::Error::other("No se encontró la carpeta de configuración"))?;
    Ok(base.join("khos-rust"))
}

pub fn bienvenida_pendiente() -> bool {
    dir_config()
        .map(|d| !d.join("bienvenida-vista").is_file())
        .unwrap_or(false)
}

pub fn marcar_bienvenida_vista() {
    if let Ok(dir) = dir_config() {
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join("bienvenida-vista"), "1\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratbagctl_generico_se_analiza() {
        let texto = "hidpp20: Logitech G502 X PLUS\nmouse0: Razer DeathAdder V3\nlinea rara sin formato valido!!\n";
        let ratones = analizar_ratbagctl(texto);
        assert_eq!(ratones.len(), 2);
        assert_eq!(ratones[1].nombre, "Razer DeathAdder V3");
        assert_eq!(ratones[1].tipo, Tipo::Raton);
        assert!(analizar_ratbagctl("No devices available").is_empty());
        assert!(analizar_ratbagctl("").is_empty());
    }

    #[test]
    fn headsetcontrol_generico_con_y_sin_bateria() {
        let texto = r#"{"devices":[
            {"device":"Logitech G733","battery":{"level":37,"status":"BATTERY_AVAILABLE"}},
            {"device":"SteelSeries Arctis 7","battery":{"level":150}},
            {"sin":"nombre"}
        ]}"#;
        let vistos = analizar_headsetcontrol(texto);
        assert_eq!(vistos.len(), 2);
        assert_eq!(vistos[0].bateria, Some(37));
        // Un nivel imposible no se presenta como lectura.
        assert_eq!(vistos[1].bateria, None);
        assert!(analizar_headsetcontrol("no json").is_empty());
    }

    #[test]
    fn openrgb_aporta_modos_y_zonas_reales() {
        let vistos = crate::iluminacion::analizar_listado(
            "0: Corsair K70 RGB\n  Type: Keyboard\n  Modes: [Direct] Static Rainbow Wave\n  Zones:\n    Zone 0: Main\n1: ASUS Aura Motherboard\n  Type: Motherboard\n  Modes: [Direct] Static Breathing\n",
        );
        let detectados = desde_openrgb(&vistos);
        assert_eq!(detectados.len(), 2);
        assert_eq!(detectados[0].tipo, Tipo::Teclado);
        assert!(detectados[0].capacidades[0].contains("Rainbow Wave"));
        assert!(detectados[0].capacidades[1].contains("Main"));
        assert_eq!(detectados[1].tipo, Tipo::Iluminacion);
    }

    #[test]
    fn input_devices_solo_inventario() {
        let texto = "I: Bus=0003 Vendor=046d Product=c095\nN: Name=\"Logitech G502 X PLUS\"\nH: Handlers=mouse0 event5\n\nI: Bus=0003 Vendor=04d9 Product=a1cd\nN: Name=\"Teclado generico\"\nH: Handlers=sysrq kbd event3\n\nI: Bus=0019 Vendor=0000 Product=0001\nN: Name=\"Power Button\"\nH: Handlers=event0\n";
        let vistos = analizar_input_devices(texto);
        assert_eq!(vistos.len(), 2);
        assert_eq!(vistos[0].tipo, Tipo::Raton);
        assert_eq!(vistos[1].tipo, Tipo::Teclado);
        assert!(vistos[0].detalle.contains("Sin verificar"));
    }

    #[test]
    fn usb_sysfs_solo_inventario() {
        let root = std::env::temp_dir().join(format!("khaos-usb-{}", std::process::id()));
        let dev = root.join("1-2");
        fs::create_dir_all(&dev).unwrap();
        fs::write(dev.join("product"), "DeathAdder V3\n").unwrap();
        fs::write(dev.join("manufacturer"), "Razer\n").unwrap();
        fs::write(dev.join("idVendor"), "1532\n").unwrap();
        fs::write(dev.join("idProduct"), "00b6\n").unwrap();
        let vistos = inventario_usb(&root);
        assert_eq!(vistos.len(), 1);
        assert_eq!(vistos[0].nombre, "Razer DeathAdder V3");
        assert!(vistos[0].detalle.contains("1532:00b6"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn bluetooth_solo_lectura_con_nombre_real() {
        let listado = "Device AA:BB:CC:DD:EE:FF Logitech G733\nDevice 11:22:33:44:55:66 Teclado BT\nlinea rara\n";
        let conocidos = analizar_bluetoothctl_dispositivos(listado);
        assert_eq!(conocidos.len(), 2);
        assert_eq!(conocidos[0].1, "Logitech G733");
        let info = "Device AA:BB:CC:DD:EE:FF (public)\n\tName: Logitech G733\n\tIcon: audio-headset\n\tPaired: yes\n\tConnected: yes\n\tBattery Percentage: 0x4e (78)\n";
        let d = analizar_bluetoothctl_info(&conocidos[0].0, &conocidos[0].1, info);
        assert_eq!(d.nombre, "Logitech G733");
        assert_eq!(d.tipo, Tipo::Auriculares);
        assert_eq!(d.bateria, Some(78));
        assert!(d.capacidades[0].contains("conectado"));
        assert!(d.detalle.contains("no empareja"));
        // Emparejado sin conectar y sin batería: honesto.
        let d2 = analizar_bluetoothctl_info(&conocidos[1].0, &conocidos[1].1,
            "\tIcon: input-keyboard\n\tConnected: no\n");
        assert_eq!(d2.tipo, Tipo::Teclado);
        assert_eq!(d2.bateria, None);
        assert!(d2.capacidades[0].contains("no conectado"));
    }

    #[test]
    fn degradacion_sin_herramientas() {
        let vacio = std::env::temp_dir().join(format!("khaos-sin-tools-{}", std::process::id()));
        fs::create_dir_all(&vacio).unwrap();
        let herramientas = herramientas_en(&vacio);
        assert_eq!(herramientas.len(), 9);
        assert!(herramientas.iter().all(|h| !h.instalada));
        let aviso = herramientas[0].aviso_falta();
        assert!(aviso.contains("OpenRGB no está instalado"));
        assert!(aviso.contains("pacman -S openrgb"));
        assert!(aviso.contains("apt install openrgb"));
        assert!(aviso.contains("dnf install openrgb"));
        let inventario = Inventario {
            dispositivos: Vec::new(),
            herramientas,
            avisos: Vec::new(),
        };
        assert_eq!(inventario.faltantes().len(), 9);
        assert!(!inventario.pasos_sin_hardware().is_empty());
        fs::remove_dir_all(vacio).unwrap();
    }

    #[test]
    fn perfil_export_import_round_trip_y_rechazos() {
        let iluminacion = crate::iluminacion::Config {
            apagar_al_cerrar: true,
            perfiles: vec![crate::iluminacion::Perfil {
                nombre: "Neón".into(),
                ajuste: crate::iluminacion::Ajuste::default(),
                dispositivos: [true, true, false, true],
                sincronizado: true,
            }],
            ..Default::default()
        };
        let macros = vec![crate::macro_pad::Macro {
            name: "Pausa".into(),
            actions: vec![crate::macro_pad::Step::Integrada(
                crate::macro_pad::Action::Pause,
            )],
        }];
        let teclado = vec![crate::macros_dispositivos::AsignacionTeclado {
            combinacion: "Ctrl+Alt+T".into(),
            macro_nombre: "Pausa".into(),
        }];
        let texto = exportar_perfil("Mi perfil", &iluminacion, &macros, &teclado).unwrap();
        let vuelta = importar_perfil(&texto).unwrap();
        assert_eq!(vuelta.nombre, "Mi perfil");
        assert_eq!(vuelta.iluminacion, iluminacion);
        assert_eq!(vuelta.macros.len(), 1);
        assert_eq!(vuelta.teclado.len(), 1);
        // Rechazos: formato ajeno, versión futura, parte corrupta.
        assert!(importar_perfil(r#"{"formato":"otro","version":1}"#).is_err());
        assert!(importar_perfil(
            &texto.replace("\"version\": 1", "\"version\": 99")
        )
        .is_err());
        assert!(importar_perfil(&texto.replace("Ctrl+Alt+T", "sin-modificador")).is_err());
        assert!(exportar_perfil("  ", &iluminacion, &macros, &teclado).is_err());
    }

    #[test]
    fn udev_sin_doble_confirmacion_no_escribe() {
        let err = instalar_reglas_udev(false).unwrap_err();
        assert!(err.contains("No se ha escrito nada"));
        assert!(REGLAS_UDEV.contains("uaccess"));
    }
}
