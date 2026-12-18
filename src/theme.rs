//! Identidad visual propia de Khaos y paletas guardadas para la torre.
//!
//! Aspecto gaming premium original: fondo grafito azulado, tarjetas
//! azul acero y un acento turquesa neón propio de Khaos con un segundo
//! acento violeta para degradados y resaltados. No replica marcas,
//! logos, iconos ni diseños de ningún fabricante: los nombres de marca
//! solo aparecen cuando son el nombre de un dispositivo detectado.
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
    pub accent2: [u8; 3],
    pub muted: [u8; 3],
    /// Densidad de la interfaz en % (80..=130).
    pub densidad: u8,
    /// Color del icono en la cabecera. El predeterminado es el del
    /// icono original de Khaos (khos.svg, intacto); las variantes de
    /// personalización solo cambian este color.
    pub icono_acento: [u8; 3],
}

/// Identidad Khaos «Neón de acero»: grafito + azul acero + turquesa
/// neón propio, con violeta como segundo acento.
pub const DEFAULT: Theme = Theme {
    bg: [10, 13, 18],
    nav: [14, 18, 25],
    card: [22, 28, 38],
    accent: [0, 229, 199],
    accent2: [139, 92, 246],
    muted: [148, 163, 184],
    densidad: 100,
    icono_acento: [112, 237, 216],
};

/// Modo claro propio de Khaos (mismo acento, fondos claros).
pub const CLARO: Theme = Theme {
    bg: [238, 242, 246],
    nav: [228, 234, 240],
    card: [255, 255, 255],
    accent: [0, 168, 150],
    accent2: [124, 77, 220],
    muted: [90, 104, 120],
    densidad: 100,
    icono_acento: [112, 237, 216],
};

/// Paleta de acentos para personalizar. Los tonos pastel proceden de
/// la paleta abierta Catppuccin (MIT, ver CREDITOS.md); el primero es
/// el turquesa propio de Khaos.
pub const ACENTOS: [(&str, [u8; 3]); 8] = [
    ("Turquesa Khaos", [0, 229, 199]),
    ("Verde Catppuccin", [166, 227, 161]),
    ("Azul Catppuccin", [137, 180, 250]),
    ("Malva Catppuccin", [203, 166, 247]),
    ("Rosa Catppuccin", [245, 194, 231]),
    ("Melocotón Catppuccin", [250, 179, 135]),
    ("Amarillo Catppuccin", [249, 226, 175]),
    ("Rojo Catppuccin", [243, 139, 168]),
];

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
pub fn accent2() -> Color32 { rgb(current().accent2) }
pub fn icono_acento() -> Color32 { rgb(current().icono_acento) }
/// Texto principal legible según la luminosidad del fondo (oscuro/claro).
pub fn texto() -> Color32 {
    let bg = current().bg;
    let luminosidad = 0.2126 * f32::from(bg[0]) + 0.7152 * f32::from(bg[1]) + 0.0722 * f32::from(bg[2]);
    if luminosidad > 140.0 {
        Color32::from_rgb(24, 32, 42)
    } else {
        Color32::from_rgb(234, 241, 247)
    }
}
/// Borde suave de tarjetas, derivado del color de tarjeta.
pub fn borde() -> Color32 {
    let c = current().card;
    Color32::from_rgb(
        c[0].saturating_add(26),
        c[1].saturating_add(30),
        c[2].saturating_add(36),
    )
}
/// Mezcla dos colores (0 = a, 1 = b) para degradados propios.
pub fn mezcla(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let canal = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t) as u8;
    Color32::from_rgb(
        canal(a.r(), b.r()),
        canal(a.g(), b.g()),
        canal(a.b(), b.b()),
    )
}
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
        t.accent2 = campo("acento2", t.accent2)?;
        t.muted = campo("texto_suave", t.muted)?;
        t.icono_acento = campo("icono_acento", t.icono_acento)?;
        if let Some(d) = tema.get("densidad") {
            let d = d.as_u64().ok_or("Densidad no válida")?;
            t.densidad = u8::try_from(d)
                .ok()
                .filter(|d| (80..=130).contains(d))
                .ok_or("Densidad no válida")?;
        }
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
            "acento": t.accent, "acento2": t.accent2, "texto_suave": t.muted,
            "densidad": t.densidad, "icono_acento": t.icono_acento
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
