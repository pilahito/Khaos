use serde_json::{json, Value};
use std::{
    fs, io::{self, Write},
    os::unix::{fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt}},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub const MAX_STEPS: usize = 8;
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
pub enum Step { Integrada(Action), Comando(String) }

impl Step {
    pub fn label(&self) -> String {
        match self {
            Self::Integrada(a) => a.label().to_string(),
            Self::Comando(c) => format!("Comando: {c}"),
        }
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
    let cmd = v.get("comando").and_then(Value::as_str).ok_or_else(|| "Acción no válida".to_string())?;
    Ok(Step::Comando(validate_command(cmd)?))
}

fn encode_step(s: &Step) -> Value {
    match s {
        Step::Integrada(a) => json!(a.id()),
        Step::Comando(c) => json!({ "comando": c }),
    }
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
    fn macros_limit_amplification() {
        let (tool,args) = Action::Louder.plan();
        assert_eq!(tool,"/usr/bin/wpctl");
        assert!(args.windows(2).any(|s|s==["--limit","1.0"]));
    }
}
