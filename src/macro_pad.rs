use serde_json::{json, Value};
use std::{
    fs, io::{self, Write},
    os::unix::{fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt}},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub const MAX_STEPS: usize = 16;
pub const MAX_COMMAND_CHARS: usize = 200;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action { CloudTerm, Files, ZapFast, Pause, Louder, Quieter, Mute }

impl Action {
    pub const ALL: [Self; 7] = [
        Self::CloudTerm, Self::Files, Self::ZapFast, Self::Pause, Self::Louder, Self::Quieter, Self::Mute,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::CloudTerm => "Abrir CloudTerm",
            Self::Files => "Abrir Archivos TITAN",
            Self::ZapFast => "Abrir ZapFast",
            Self::Pause => "Reproducir o pausar multimedia",
            Self::Louder => "Subir el volumen 5 %",
            Self::Quieter => "Bajar el volumen 5 %",
            Self::Mute => "Silenciar o activar la salida",
        }
    }
    fn id(self) -> &'static str {
        match self {
            Self::CloudTerm=>"cloudterm", Self::Files=>"files", Self::ZapFast=>"zapfast",
            Self::Pause=>"pause", Self::Louder=>"louder", Self::Quieter=>"quieter", Self::Mute=>"mute",
        }
    }
    fn plan(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Self::CloudTerm => ("/usr/bin/gtk-launch", &["CloudTerm"]),
            Self::Files => ("/usr/bin/gtk-launch", &["titan-archivos"]),
            Self::ZapFast => ("/usr/bin/gtk-launch", &["zapfast"]),
            Self::Pause => ("/usr/bin/playerctl", &["play-pause"]),
            Self::Louder => ("/usr/bin/wpctl", &["set-volume", "--limit", "1.0", "@DEFAULT_AUDIO_SINK@", "5%+"]),
            Self::Quieter => ("/usr/bin/wpctl", &["set-volume", "@DEFAULT_AUDIO_SINK@", "5%-"]),
            Self::Mute => ("/usr/bin/wpctl", &["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"]),
        }
    }
}

/// Un paso de macro: una acción integrada o un comando escrito por el usuario.
/// Los comandos se ejecutan sin shell: se separan en palabras, no se interpretan
/// tuberías, redirecciones ni variables.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Integrada(Action),
    Comando(String),
    /// Combinación de teclas, p. ej. «Ctrl+C». Solo se emite por la
    /// vía real disponible (ydotool) y con confirmación del usuario.
    Tecla(String),
    /// Pausa en milisegundos entre pasos.
    Espera(u32),
    /// Ratón posicional: mover/clic en un punto de la pantalla,
    /// coordenadas en % (0..=100) para que valgan en cualquier
    /// resolución. «Clic aquí y clic allí»: repetir en dos sitios.
    Raton { x: u8, y: u8, clic: bool },
}

impl Step {
    pub fn label(&self) -> String {
        match self {
            Self::Integrada(a) => a.label().to_string(),
            Self::Comando(c) => format!("Comando: {c}"),
            Self::Tecla(t) => format!("Presionar {t}"),
            Self::Espera(ms) => format!("Retardo: {ms} ms"),
            Self::Raton { x, y, clic } => format!(
                "{} en ({x} %, {y} %)",
                if *clic { "Clic" } else { "Mover el ratón" }
            ),
        }
    }
    /// True si el paso emite entrada real (teclas o ratón): exige
    /// confirmación expresa antes de ejecutar la macro.
    pub fn emite_entrada(&self) -> bool {
        matches!(self, Self::Tecla(_) | Self::Raton { .. })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Macro { pub name: String, pub actions: Vec<Step> }

fn valid_name(s: &str) -> bool {
    !s.trim().is_empty() && s.chars().count() <= 45 && !s.chars().any(|c| c.is_control())
}

/// Separa un comando en palabras respetando comillas simples y dobles.
pub fn split_command(s: &str) -> Result<Vec<String>, String> {
    if s.chars().count() > MAX_COMMAND_CHARS || s.chars().any(|c| c.is_control()) {
        return Err("El comando es demasiado largo o tiene caracteres no válidos".into());
    }
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut in_word = false;
    let mut quote: Option<char> = None;
    for c in s.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => cur.push(c),
            None if c == '"' || c == '\'' => { quote = Some(c); in_word = true; }
            None if c.is_whitespace() => {
                if in_word { words.push(std::mem::take(&mut cur)); in_word = false; }
            }
            None => { cur.push(c); in_word = true; }
        }
    }
    if quote.is_some() { return Err("Faltan comillas en el comando".into()); }
    if in_word { words.push(cur); }
    if words.is_empty() { return Err("El comando está vacío".into()); }
    if words.len() > 16 { return Err("El comando tiene demasiadas palabras".into()); }
    Ok(words)
}

/// Comprueba un comando escrito a mano y devuelve su forma limpia.
pub fn validate_command(s: &str) -> Result<String, String> {
    let t = s.trim();
    split_command(t)?;
    Ok(t.to_string())
}

fn config() -> io::Result<PathBuf> {
    let dir = std::env::var_os("XDG_CONFIG_HOME").filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").filter(|p| Path::new(p).is_absolute()).map(|p| Path::new(&p).join(".config")))
        .ok_or_else(|| io::Error::other("No se encontró la carpeta de configuración"))?;
    Ok(dir.join("khos-rust/macros.json"))
}

fn parse_step(v: &Value) -> Result<Step, String> {
    if let Some(id) = v.as_str() {
        return Action::ALL.into_iter()
            .find(|a| a.id() == id)
            .map(Step::Integrada)
            .ok_or_else(|| "Acción no reconocida".to_string());
    }
    if let Some(t) = v.get("tecla").and_then(Value::as_str) {
        return validar_tecla(t).map(Step::Tecla);
    }
    if let Some(ms) = v.get("espera_ms").and_then(Value::as_u64) {
        let ms = u32::try_from(ms).map_err(|_| "Retardo no válido".to_string())?;
        if !(10..=10000).contains(&ms) { return Err("Retardo no válido".into()); }
        return Ok(Step::Espera(ms));
    }
    if let Some(r) = v.get("raton") {
        let x = r.get("x").and_then(Value::as_u64).ok_or("Punto de ratón no válido")?;
        let y = r.get("y").and_then(Value::as_u64).ok_or("Punto de ratón no válido")?;
        let clic = r.get("clic").and_then(Value::as_bool).unwrap_or(true);
        if x > 100 || y > 100 { return Err("Punto de ratón fuera de la pantalla".into()); }
        return Ok(Step::Raton { x: x as u8, y: y as u8, clic });
    }
    let cmd = v.get("comando").and_then(Value::as_str).ok_or_else(|| "Acción no válida".to_string())?;
    Ok(Step::Comando(validate_command(cmd)?))
}

fn encode_step(s: &Step) -> Value {
    match s {
        Step::Integrada(a) => json!(a.id()),
        Step::Comando(c) => json!({ "comando": c }),
        Step::Tecla(t) => json!({ "tecla": t }),
        Step::Espera(ms) => json!({ "espera_ms": ms }),
        Step::Raton { x, y, clic } => json!({ "raton": { "x": x, "y": y, "clic": clic } }),
    }
}

/// Valida una combinación de teclas sencilla (Ctrl+C, Q, F5…).
pub fn validar_tecla(t: &str) -> Result<String, String> {
    let t = t.trim();
    if t.is_empty() || t.chars().count() > 30
        || !t.chars().all(|c| c.is_ascii_alphanumeric() || "+-_".contains(c))
    {
        return Err("Combinación de teclas no válida".into());
    }
    Ok(t.to_string())
}

/// Código de tecla ydotool (evdev) para nombres habituales.
fn codigo_tecla(nombre: &str) -> Option<u32> {
    let n = nombre.to_ascii_lowercase();
    let codigo = match n.as_str() {
        "ctrl" | "control" => 29, "alt" => 56, "shift" => 42, "super" | "meta" => 125,
        "enter" | "intro" => 28, "esc" | "escape" => 1, "tab" => 15, "space" | "espacio" => 57,
        "backspace" => 14, "delete" | "supr" => 111, "home" | "inicio" => 102, "end" | "fin" => 107,
        "up" | "arriba" => 103, "down" | "abajo" => 108, "left" | "izquierda" => 105,
        "right" | "derecha" => 106, "f1" => 59, "f2" => 60, "f3" => 61, "f4" => 62,
        "f5" => 63, "f6" => 64, "f7" => 65, "f8" => 66, "f9" => 67, "f10" => 68,
        "f11" => 87, "f12" => 88,
        _ => {
            let letras = "qwertyuiop";
            let fila2 = "asdfghjkl";
            let fila3 = "zxcvbnm";
            if n.len() == 1 {
                let c = n.chars().next().unwrap();
                if let Some(i) = letras.find(c) { 16 + i as u32 }
                else if let Some(i) = fila2.find(c) { 30 + i as u32 }
                else if let Some(i) = fila3.find(c) { 44 + i as u32 }
                else if c.is_ascii_digit() {
                    if c == '0' { 11 } else { 1 + c as u32 - '0' as u32 }
                } else { return None; }
            } else { return None; }
        }
    };
    Some(codigo)
}

fn ydotool(args: &[String]) -> Result<(), String> {
    let estado = Command::new("/usr/bin/timeout").arg("6s").arg("ydotool").args(args)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status()
        .map_err(|_| "Sin verificar: ydotool no está disponible; no se ha emitido ninguna tecla ni clic.".to_string())?;
    if estado.success() { Ok(()) } else {
        Err("Sin verificar: ydotool no pudo emitir la entrada (¿daemon y /dev/uinput?). No se finge el éxito.".into())
    }
}

/// Emite una combinación con ydotool (vía real en Linux/Wayland).
fn emitir_tecla(combinacion: &str) -> Result<(), String> {
    let codigos: Vec<u32> = combinacion.split('+')
        .map(|parte| codigo_tecla(parte.trim()))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| format!("Tecla no reconocida en «{combinacion}»"))?;
    let mut args = vec!["key".to_string()];
    for c in &codigos { args.push(format!("{c}:1")); }
    for c in codigos.iter().rev() { args.push(format!("{c}:0")); }
    ydotool(&args)
}

/// Mueve el ratón a un punto en % de la pantalla y, si se pide,
/// hace clic. Necesita la resolución real (hyprctl o xrandr);
/// sin ella, «Sin verificar» y no se mueve nada.
fn emitir_raton(x: u8, y: u8, clic: bool) -> Result<(), String> {
    let (ancho, alto) = resolucion_pantalla()
        .ok_or("Sin verificar: no se pudo leer la resolución de la pantalla; no se ha movido el ratón.")?;
    let px = ancho * u32::from(x) / 100;
    let py = alto * u32::from(y) / 100;
    ydotool(&["mousemove".into(), "--absolute".into(), "-x".into(), px.to_string(), "-y".into(), py.to_string()])?;
    if clic {
        std::thread::sleep(Duration::from_millis(120));
        ydotool(&["click".into(), "0xC0".into()])?;
    }
    Ok(())
}

fn resolucion_pantalla() -> Option<(u32, u32)> {
    for (programa, args) in [("hyprctl", vec!["monitors", "-j"]), ("xrandr", vec!["--current"])] {
        if let Ok(salida) = Command::new("/usr/bin/timeout").arg("4s").arg(programa).args(&args)
            .stdin(Stdio::null()).stderr(Stdio::null()).output()
        {
            let texto = String::from_utf8_lossy(&salida.stdout);
            if programa == "hyprctl" {
                let v: Value = serde_json::from_str(&texto).ok()?;
                let m = v.as_array()?.iter().find(|m| m.get("focused").and_then(Value::as_bool) == Some(true))
                    .or_else(|| v.as_array()?.first())?;
                let ancho = m.get("width")?.as_u64()? as u32;
                let alto = m.get("height")?.as_u64()? as u32;
                if ancho > 0 && alto > 0 { return Some((ancho, alto)); }
            } else {
                for linea in texto.lines() {
                    if linea.contains(" connected") {
                        if let Some(parte) = linea.split_whitespace().find(|p| p.contains('x') && p.chars().next().is_some_and(|c| c.is_ascii_digit())) {
                            let mut it = parte.split('x');
                            let ancho: u32 = it.next()?.parse().ok()?;
                            let alto: u32 = it.next()?.split('+').next()?.parse().ok()?;
                            if ancho > 0 && alto > 0 { return Some((ancho, alto)); }
                        }
                    }
                }
            }
        }
    }
    None
}

/// Decodifica macros desde JSON con la misma validación que el archivo
/// guardado (para importar perfiles compartidos).
pub fn decodificar(s: &str) -> Result<Vec<Macro>, String> { parse(s) }

fn parse(s: &str) -> Result<Vec<Macro>, String> {
    if s.len() > 32768 { return Err("El archivo de macros es demasiado grande".into()); }
    let val: Value = serde_json::from_str(s).map_err(|_| "El archivo de macros no es un JSON válido".to_string())?;
    let entries = val.as_array().filter(|entries| entries.len() <= 32)
        .ok_or_else(|| "Formato de macros no reconocido".to_string())?;
    entries.iter().map(|m| {
        let name = m.get("nombre").and_then(Value::as_str).filter(|s| valid_name(s))
            .ok_or_else(|| "Nombre no válido".to_string())?;
        let steps = m.get("pasos").and_then(Value::as_array).filter(|a| (1..=MAX_STEPS).contains(&a.len()))
            .ok_or_else(|| "Secuencia no válida".to_string())?;
        let actions = steps.iter().map(parse_step).collect::<Result<Vec<_>, _>>()?;
        Ok(Macro { name: name.into(), actions })
    }).collect()
}

pub fn load() -> Result<Vec<Macro>, String> {
    let path = config().map_err(|e| e.to_string())?;
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() && meta.len() <= 32768 => (),
        Ok(_) => return Err("KHOS no abre enlaces ni archivos de macros demasiado grandes".into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.to_string()),
    }
    parse(&fs::read_to_string(path).map_err(|e| e.to_string())?)
}

/// Codifica macros a JSON (para exportar perfiles compartidos).
pub fn codificar(macros: &[Macro]) -> String { encode(macros) }

fn encode(macros: &[Macro]) -> String {
    json!(macros.iter().map(|m| json!({
        "nombre": m.name,
        "pasos": m.actions.iter().map(encode_step).collect::<Vec<_>>(),
    })).collect::<Vec<_>>()).to_string()
}

pub fn save(macros: &[Macro]) -> Result<(), String> {
    let encoded = encode(macros);
    parse(&encoded)?;
    let path = config().map_err(|e| e.to_string())?;
    let parent = path.parent().ok_or("No hay carpeta de configuración")?;
    fs::DirBuilder::new().recursive(true).mode(0o700).create(parent).map_err(|e| e.to_string())?;
    let meta = fs::symlink_metadata(parent).map_err(|e| e.to_string())?;
    if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 { return Err("La carpeta de KHOS no es privada".into()); }
    let stage = parent.join(format!(".macros-{}.tmp",std::process::id()));
    let mut f = fs::OpenOptions::new().create_new(true).write(true).mode(0o600).open(&stage).map_err(|e| e.to_string())?;
    let result = f.write_all(encoded.as_bytes()).and_then(|_|f.sync_all()).and_then(|_|fs::rename(&stage,&path));
    if result.is_err() { let _ = fs::remove_file(stage); }
    result.map_err(|e| e.to_string())
}

pub fn run(m: Macro) -> Result<String, String> {
    if !valid_name(&m.name) || !(1..=MAX_STEPS).contains(&m.actions.len()) {
        return Err("Macro no válida".into());
    }
    for (i, step) in m.actions.iter().enumerate() {
        match step {
            Step::Integrada(action) => {
                let (program, args) = action.plan();
                let status = Command::new("/usr/bin/timeout").args(["6s", program]).args(args)
                    .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status()
                    .map_err(|_| format!("Paso {} no disponible: {}.", i + 1, action.label()))?;
                if !status.success() {
                    return Err(format!("La macro se detuvo en el paso {}: {}.", i + 1, action.label()));
                }
            }
            Step::Comando(cmd) => lanzar(cmd).map_err(|e| format!("La macro se detuvo en el paso {}: {e}", i + 1))?,
            Step::Tecla(t) => emitir_tecla(t).map_err(|e| format!("La macro se detuvo en el paso {}: {e}", i + 1))?,
            Step::Espera(ms) => std::thread::sleep(Duration::from_millis(u64::from(*ms))),
            Step::Raton { x, y, clic } => emitir_raton(*x, *y, *clic)
                .map_err(|e| format!("La macro se detuvo en el paso {}: {e}", i + 1))?,
        }
    }
    Ok(format!("Macro ejecutada: {}.", m.name))
}

/// Arranca un comando sin shell. Si termina con error en el primer segundo, lo informa;
/// si sigue en marcha (por ejemplo una aplicación), lo deja correr.
fn lanzar(cmd: &str) -> Result<(), String> {
    let argv = split_command(cmd)?;
    let (programa, args) = argv.split_first().ok_or_else(|| "El comando está vacío".to_string())?;
    let mut child = Command::new(programa).args(args)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .spawn().map_err(|_| format!("no se encontró «{programa}»"))?;
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_millis(1000) {
        match child.try_wait() {
            Ok(Some(estado)) => {
                return if estado.success() { Ok(()) } else { Err(format!("«{programa}» terminó con error")) };
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return Err(format!("no se pudo vigilar «{programa}»")),
        }
    }
    std::thread::spawn(move || { let _ = child.wait(); });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn macros_accept_only_known_desktop_actions() {
        let m = parse(r#"[{"nombre":"Mis apps","pasos":["cloudterm","files"]}]"#).unwrap();
        assert_eq!(m[0].actions, vec![Step::Integrada(Action::CloudTerm), Step::Integrada(Action::Files)]);
        assert!(parse(r#"[{"nombre":"Mal","pasos":["/bin/sh"]}]"#).is_err());
        assert!(parse(r#"[{"nombre":"Mal","pasos":[]}]"#).is_err());
    }
    #[test]
    fn macros_accept_custom_commands_and_round_trip() {
        let m = parse(r#"[{"nombre":"Code","pasos":[{"comando":"code \"mi carpeta\""}, "mute"]}]"#).unwrap();
        assert_eq!(m[0].actions[0], Step::Comando("code \"mi carpeta\"".into()));
        assert_eq!(parse(&encode(&m)).unwrap()[0].actions, m[0].actions);
        assert!(parse(r#"[{"nombre":"Mal","pasos":[{"comando":"   "}]}]"#).is_err());
    }
    #[test]
    fn command_splitting_respects_quotes() {
        assert_eq!(split_command(r#"echo "hola mundo" 'x y'"#).unwrap(), vec!["echo", "hola mundo", "x y"]);
        assert!(split_command("echo \"sin cerrar").is_err());
        assert!(split_command("   ").is_err());
    }
    #[test]
    fn pasos_tecla_espera_y_raton_round_trip() {
        let m = parse(r#"[{"nombre":"Combo","pasos":[{"tecla":"Ctrl+C"},{"espera_ms":200},{"raton":{"x":25,"y":75,"clic":true}}]}]"#).unwrap();
        assert_eq!(m[0].actions[0], Step::Tecla("Ctrl+C".into()));
        assert_eq!(m[0].actions[2], Step::Raton { x: 25, y: 75, clic: true });
        assert_eq!(parse(&encode(&m)).unwrap()[0].actions, m[0].actions);
        assert!(m[0].actions[0].emite_entrada() && m[0].actions[2].emite_entrada());
        assert!(!m[0].actions[1].emite_entrada());
        assert!(parse(r#"[{"nombre":"Mal","pasos":[{"raton":{"x":101,"y":0}}]}]"#).is_err());
        assert!(parse(r#"[{"nombre":"Mal","pasos":[{"tecla":"Ctrl+; rm"}]}]"#).is_err());
        assert_eq!(codigo_tecla("q"), Some(16));
        assert_eq!(codigo_tecla("F5"), Some(63));
    }
    #[test]
    fn macros_limit_amplification() {
        let (tool,args) = Action::Louder.plan();
        assert_eq!(tool,"/usr/bin/wpctl");
        assert!(args.windows(2).any(|s|s==["--limit","1.0"]));
    }
}
