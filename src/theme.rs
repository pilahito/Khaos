//! Colores de la interfaz de KHOS y paletas guardadas para la torre.
//! Se guardan en ~/.config/khos-rust/tema.json (carpeta privada, 0700).
use eframe::egui::Color32;
use serde_json::{json, Value};
use std::{fs, io::{self, Write}, os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt}, path::{Path, PathBuf}, sync::RwLock};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    pub bg: [u8; 3],
    pub nav: [u8; 3],
    pub card: [u8; 3],
    pub accent: [u8; 3],
    pub muted: [u8; 3],
}

pub const DEFAULT: Theme = Theme {
    bg: [16, 18, 22],
    nav: [23, 26, 31],
    card: [32, 38, 45],
    accent: [98, 235, 217],
    muted: [165, 177, 190],
};

pub const MAX_PRESETS: usize = 8;

static CURRENT: RwLock<Theme> = RwLock::new(DEFAULT);
static PRESETS: RwLock<Vec<[u8; 3]>> = RwLock::new(Vec::new());

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

pub fn current() -> Theme {
    CURRENT.read().map(|g| *g).unwrap_or(DEFAULT)
}

pub fn set(t: Theme) {
    if let Ok(mut g) = CURRENT.write() {
        *g = t;
    }
}

pub fn presets() -> Vec<[u8; 3]> {
    PRESETS.read().map(|g| g.clone()).unwrap_or_default()
}

pub fn set_presets(p: Vec<[u8; 3]>) {
    if let Ok(mut g) = PRESETS.write() {
        *g = p;
    }
}

pub fn bg() -> Color32 { rgb(current().bg) }
pub fn nav() -> Color32 { rgb(current().nav) }
pub fn card() -> Color32 { rgb(current().card) }
pub fn accent() -> Color32 { rgb(current().accent) }
pub fn muted() -> Color32 { rgb(current().muted) }

fn dir() -> io::Result<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").filter(|p| Path::new(p).is_absolute()).map(|p| Path::new(&p).join(".config")))
        .ok_or_else(|| io::Error::other("No se encontró la carpeta de configuración"))?;
    Ok(base.join("khos-rust"))
}

fn file() -> io::Result<PathBuf> {
    Ok(dir()?.join("tema.json"))
}

fn parse_rgb(v: &Value) -> Option<[u8; 3]> {
    let a = v.as_array()?;
    if a.len() != 3 {
        return None;
    }
    let mut out = [0u8; 3];
    for (i, n) in a.iter().enumerate() {
        out[i] = u8::try_from(n.as_u64()?).ok()?;
    }
    Some(out)
}

fn parse(s: &str) -> Result<(Theme, Vec<[u8; 3]>), String> {
    if s.len() > 8192 {
        return Err("El archivo de colores es demasiado grande".into());
    }
    let v: Value = serde_json::from_str(s).map_err(|_| "El archivo de colores no es un JSON válido".to_string())?;
    let mut t = DEFAULT;
    if let Some(tema) = v.get("tema") {
        let campo = |nombre: &str, actual: [u8; 3]| -> Result<[u8; 3], String> {
            match tema.get(nombre) {
                None => Ok(actual),
                Some(x) => parse_rgb(x).ok_or_else(|| format!("Color no válido: {nombre}")),
            }
        };
        t.bg = campo("fondo", t.bg)?;
        t.nav = campo("navegacion", t.nav)?;
        t.card = campo("tarjeta", t.card)?;
        t.accent = campo("acento", t.accent)?;
        t.muted = campo("texto_suave", t.muted)?;
    }
    let paletas = match v.get("paletas").and_then(Value::as_array) {
        None => Vec::new(),
        Some(lista) if lista.len() <= MAX_PRESETS => lista
            .iter()
            .map(|x| parse_rgb(x).ok_or_else(|| "Paleta no válida".to_string()))
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err("Hay demasiadas paletas guardadas".into()),
    };
    Ok((t, paletas))
}

/// Carga el tema guardado (o el de fábrica si no existe) y lo aplica.
pub fn load() -> Result<(), String> {
    let path = file().map_err(|e| e.to_string())?;
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() && meta.len() <= 8192 => (),
        Ok(_) => return Err("KHOS no abre enlaces ni archivos de colores demasiado grandes".into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.to_string()),
    }
    let (t, p) = parse(&fs::read_to_string(path).map_err(|e| e.to_string())?)?;
    set(t);
    set_presets(p);
    Ok(())
}

/// Guarda el tema y las paletas de la torre.
pub fn save(t: Theme, paletas: &[[u8; 3]]) -> Result<(), String> {
    if paletas.len() > MAX_PRESETS {
        return Err("Hay demasiadas paletas guardadas".into());
    }
    let encoded = json!({
        "tema": {
            "fondo": t.bg, "navegacion": t.nav, "tarjeta": t.card,
            "acento": t.accent, "texto_suave": t.muted
        },
        "paletas": paletas,
    })
    .to_string();
    parse(&encoded)?;
    let path = file().map_err(|e| e.to_string())?;
    let parent = path.parent().ok_or("No hay carpeta de configuración")?;
    fs::DirBuilder::new().recursive(true).mode(0o700).create(parent).map_err(|e| e.to_string())?;
    let meta = fs::symlink_metadata(parent).map_err(|e| e.to_string())?;
    if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 {
        return Err("La carpeta de KHOS no es privada".into());
    }
    let stage = parent.join(format!(".tema-{}.tmp", std::process::id()));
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
    fn theme_file_accepts_custom_colors_and_rejects_bad_ones() {
        let (t, p) = parse(r#"{"tema":{"acento":[255,0,128]},"paletas":[[1,2,3]]}"#).unwrap();
        assert_eq!(t.accent, [255, 0, 128]);
        assert_eq!(t.bg, DEFAULT.bg);
        assert_eq!(p, vec![[1, 2, 3]]);
        assert!(parse(r#"{"tema":{"acento":[256,0,0]}}"#).is_err());
        assert!(parse(r#"{"tema":{"fondo":"negro"}}"#).is_err());
    }
}
