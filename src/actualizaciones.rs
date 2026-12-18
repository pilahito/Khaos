//! Actualización de Khaos desde la propia app (0.4.0).
//!
//! - Consulta las releases públicas de `pilahito/Khaos` en GitHub con
//!   `curl` del sistema (argumentos fijos, sin shell, con tiempo
//!   límite y salida limitada). Sin cuenta, sin token y sin
//!   telemetría: la única red es esta consulta, y solo cuando el
//!   usuario pulsa «Buscar actualizaciones» o activa la comprobación
//!   automática (desactivada por defecto).
//! - Descarga solo con confirmación expresa del usuario, verifica
//!   tamaño y SHA-256 si la release lo publica (si no lo publica, se
//!   dice claramente) y deja la nueva versión en una carpeta aparte
//!   con instrucciones. Sustituir el binario actual es un segundo
//!   paso, también confirmado, con copia de seguridad del anterior
//!   para volver atrás. La instalación estable
//!   `/mnt/velocidad/Apps/KHOS-Rust` no se toca nunca.
//! - Si el repo aún no tiene releases, se dice tal cual («Todavía no
//!   hay versiones publicadas»); nunca se finge estar actualizado.
//!
//! Elección de `curl` frente a un crate HTTP: Khaos ya ejecuta
//! herramientas abiertas del sistema (OpenRGB, ratbagctl…), curl está
//! en cualquier Linux y evita meter una pila TLS entera en el binario
//! para una sola consulta ocasional. Ver CREDITOS.md.

use serde_json::{json, Value};
use std::{
    cmp::Ordering,
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

pub const VERSION_ACTUAL: &str = env!("CARGO_PKG_VERSION");
const URL_RELEASES: &str =
    "https://api.github.com/repos/pilahito/Khaos/releases?per_page=20";
/// Instalación estable de David: la actualización jamás la toca.
const RUTA_ESTABLE: &str = "/mnt/velocidad/Apps/KHOS-Rust";
const MAX_RESPUESTA: usize = 2 * 1024 * 1024;
const MAX_DESCARGA: u64 = 512 * 1024 * 1024;

// ---------------------------------------------------------------------
// Versiones
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub partes: [u64; 3],
    pub pre: Option<String>,
}

impl Version {
    /// Acepta «v0.4.0», «0.4», «0.4.0-beta.1». Lo que no encaja, None.
    pub fn parsear(texto: &str) -> Option<Self> {
        let limpio = texto.trim().trim_start_matches(['v', 'V']);
        let (principal, pre) = match limpio.split_once('-') {
            Some((p, pre)) => (p, Some(pre.to_string())),
            None => (limpio, None),
        };
        let principal = principal.split('+').next()?;
        let mut partes = [0u64; 3];
        let trozos: Vec<&str> = principal.split('.').collect();
        if trozos.is_empty() || trozos.len() > 3 {
            return None;
        }
        for (i, trozo) in trozos.iter().enumerate() {
            if trozo.is_empty() || !trozo.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            partes[i] = trozo.parse().ok()?;
        }
        Some(Self { partes, pre })
    }

    pub fn actual() -> Self {
        Self::parsear(VERSION_ACTUAL).unwrap_or(Version {
            partes: [0, 0, 0],
            pre: None,
        })
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.partes[0], self.partes[1], self.partes[2])?;
        if let Some(pre) = &self.pre {
            write!(f, "-{pre}")?;
        }
        Ok(())
    }
}

impl Ord for Version {
    fn cmp(&self, otro: &Self) -> Ordering {
        match self.partes.cmp(&otro.partes) {
            Ordering::Equal => match (&self.pre, &otro.pre) {
                (None, None) => Ordering::Equal,
                // Una versión final es mayor que su pre-release.
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            },
            orden => orden,
        }
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, otro: &Self) -> Option<Ordering> {
        Some(self.cmp(otro))
    }
}

// ---------------------------------------------------------------------
// Releases de GitHub
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Asset {
    pub nombre: String,
    pub url: String,
    pub tamano: u64,
    /// SHA-256 publicado por GitHub en el campo `digest`, si consta.
    pub sha256: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub etiqueta: String,
    pub version: Version,
    pub nombre: String,
    /// Fecha de publicación tal cual la da GitHub (ISO 8601).
    pub fecha: String,
    pub notas: String,
    pub prerelease: bool,
    pub url_web: String,
    pub assets: Vec<Asset>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Estado {
    /// El repo no tiene ninguna release publicada todavía.
    SinReleases,
    /// No hay nada más nuevo que la versión actual.
    Actualizado { ultima: Option<String> },
    /// Hay una versión nueva lista para descargar.
    Disponible(Box<Release>),
    /// Hay una versión nueva, pero el usuario pidió saltarla.
    Saltada(Box<Release>),
}

impl Estado {
    pub fn release_nueva(&self) -> Option<&Release> {
        match self {
            Estado::Disponible(r) => Some(r),
            _ => None,
        }
    }
}

/// Solo se descargan assets servidos por GitHub.
pub fn url_de_github(url: &str) -> bool {
    url.starts_with("https://github.com/pilahito/Khaos/releases/download/")
        || url.starts_with("https://objects.githubusercontent.com/")
}

pub fn parsear_releases(texto: &str) -> Result<Vec<Release>, String> {
    if texto.len() > MAX_RESPUESTA {
        return Err("La respuesta de GitHub es demasiado grande; no se ha procesado.".into());
    }
    let valor: Value = serde_json::from_str(texto)
        .map_err(|_| "GitHub devolvió algo que no se entiende como lista de versiones.".to_string())?;
    let lista = valor
        .as_array()
        .ok_or_else(|| "GitHub no devolvió una lista de versiones.".to_string())?;
    let mut releases = Vec::new();
    for item in lista {
        if item.get("draft").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let etiqueta = item
            .get("tag_name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let Some(version) = Version::parsear(&etiqueta) else {
            continue;
        };
        let assets = item
            .get("assets")
            .and_then(Value::as_array)
            .map(|lista| {
                lista
                    .iter()
                    .filter_map(|a| {
                        let url = a.get("browser_download_url")?.as_str()?.to_string();
                        if !url_de_github(&url) {
                            return None;
                        }
                        Some(Asset {
                            nombre: a.get("name")?.as_str()?.to_string(),
                            url,
                            tamano: a.get("size").and_then(Value::as_u64).unwrap_or(0),
                            sha256: a
                                .get("digest")
                                .and_then(Value::as_str)
                                .and_then(|d| d.strip_prefix("sha256:"))
                                .map(str::to_lowercase),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        releases.push(Release {
            etiqueta,
            version,
            nombre: item
                .get("name")
                .and_then(Value::as_str)
                .filter(|n| !n.is_empty())
                .unwrap_or_default()
                .to_string(),
            fecha: item
                .get("published_at")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .chars()
                .take(10)
                .collect(),
            notas: item
                .get("body")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            prerelease: item
                .get("prerelease")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            url_web: item
                .get("html_url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            assets,
        });
    }
    releases.sort_by(|a, b| b.version.cmp(&a.version));
    Ok(releases)
}

/// Decide el estado a partir de las releases y las preferencias.
pub fn evaluar(
    releases: &[Release],
    actual: &Version,
    incluir_prereleases: bool,
    version_saltada: Option<&str>,
) -> Estado {
    if releases.is_empty() {
        return Estado::SinReleases;
    }
    let candidatas: Vec<&Release> = releases
        .iter()
        .filter(|r| incluir_prereleases || !r.prerelease)
        .collect();
    let ultima = candidatas.first().map(|r| r.version.to_string());
    match candidatas.into_iter().find(|r| r.version > *actual) {
        Some(nueva) => {
            if version_saltada == Some(nueva.version.to_string().as_str()) {
                Estado::Saltada(Box::new(nueva.clone()))
            } else {
                Estado::Disponible(Box::new(nueva.clone()))
            }
        }
        None => Estado::Actualizado { ultima },
    }
}

/// Asset preferido: paquete Linux de Khaos (.zip o .tar.gz); si no hay,
/// cualquier .zip/.tar.gz; en último caso, el primer asset.
pub fn elegir_asset(release: &Release) -> Option<&Asset> {
    let puntua = |a: &Asset| -> i32 {
        let n = a.nombre.to_lowercase();
        let mut puntos = 0;
        if n.ends_with(".zip") || n.ends_with(".tar.gz") || n.ends_with(".tgz") {
            puntos += 4;
        }
        if n.contains("linux") {
            puntos += 3;
        }
        if n.contains("khaos") || n.contains("khos") {
            puntos += 2;
        }
        if n.contains("windows") || n.ends_with(".exe") || n.ends_with(".msi") {
            puntos -= 10;
        }
        if n.contains("sha256") || n.ends_with(".txt") || n.ends_with(".sig") {
            puntos -= 10;
        }
        puntos
    };
    release.assets.iter().max_by_key(|a| puntua(a))
}

/// Resumen corto de las notas para mostrar en la app.
pub fn resumir_notas(notas: &str) -> String {
    let mut lineas: Vec<String> = Vec::new();
    for linea in notas.lines() {
        let limpia = linea
            .trim()
            .trim_start_matches('#')
            .trim_start_matches(['-', '*'])
            .trim()
            .replace("**", "")
            .replace('`', "");
        if !limpia.is_empty() {
            lineas.push(limpia);
        }
        if lineas.len() >= 8 {
            break;
        }
    }
    let mut resumen = lineas.join("\n");
    if resumen.chars().count() > 700 {
        resumen = resumen.chars().take(700).collect::<String>() + "…";
    }
    if resumen.is_empty() {
        resumen = "Sin notas publicadas para esta versión.".into();
    }
    resumen
}

// ---------------------------------------------------------------------
// Configuración (~/.config/khos-rust/actualizaciones.json)
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub incluir_prereleases: bool,
    /// Comprobación automática al abrir: desactivada por defecto.
    pub automatico: bool,
    pub frecuencia_horas: u64,
    pub version_saltada: Option<String>,
    pub ultima_comprobacion: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            incluir_prereleases: false,
            automatico: false,
            frecuencia_horas: 24,
            version_saltada: None,
            ultima_comprobacion: 0,
        }
    }
}

fn dir_config() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|p| Path::new(p).is_absolute())
                .map(|p| Path::new(&p).join(".config"))
        })?;
    Some(base.join("khos-rust"))
}

fn ruta_config() -> Option<PathBuf> {
    dir_config().map(|d| d.join("actualizaciones.json"))
}

pub fn codificar_config(config: &Config) -> String {
    json!({
        "incluir_prereleases": config.incluir_prereleases,
        "automatico": config.automatico,
        "frecuencia_horas": config.frecuencia_horas,
        "version_saltada": config.version_saltada,
        "ultima_comprobacion": config.ultima_comprobacion,
    })
    .to_string()
}

pub fn decodificar_config(texto: &str) -> Option<Config> {
    let v: Value = serde_json::from_str(texto).ok()?;
    Some(Config {
        incluir_prereleases: v
            .get("incluir_prereleases")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        automatico: v.get("automatico").and_then(Value::as_bool).unwrap_or(false),
        frecuencia_horas: v
            .get("frecuencia_horas")
            .and_then(Value::as_u64)
            .filter(|h| (1..=24 * 30).contains(h))
            .unwrap_or(24),
        version_saltada: v
            .get("version_saltada")
            .and_then(Value::as_str)
            .map(str::to_string),
        ultima_comprobacion: v
            .get("ultima_comprobacion")
            .and_then(Value::as_u64)
            .unwrap_or(0),
    })
}

pub fn cargar_config() -> Config {
    ruta_config()
        .and_then(|r| fs::read_to_string(r).ok())
        .filter(|t| t.len() <= 8192)
        .and_then(|t| decodificar_config(&t))
        .unwrap_or_default()
}

pub fn guardar_config(config: &Config) -> Result<(), String> {
    let ruta = ruta_config().ok_or("No se encontró la carpeta de configuración.")?;
    if let Some(padre) = ruta.parent() {
        fs::create_dir_all(padre)
            .map_err(|e| format!("No se pudo crear {}: {e}", padre.display()))?;
    }
    fs::write(&ruta, codificar_config(config))
        .map_err(|e| format!("No se pudo guardar {}: {e}", ruta.display()))
}

pub fn ahora_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn debe_comprobar_auto(config: &Config, ahora: u64) -> bool {
    config.automatico
        && ahora.saturating_sub(config.ultima_comprobacion)
            >= config.frecuencia_horas.saturating_mul(3600)
}

// ---------------------------------------------------------------------
// Red con curl del sistema (argumentos fijos, sin shell)
// ---------------------------------------------------------------------

fn ejecutar_curl(args: &[&str]) -> Result<Vec<u8>, String> {
    let salida = Command::new("curl")
        .args(args)
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "Falta «curl» en el sistema, que Khaos usa para consultar GitHub. \
                 En Arch/CachyOS: sudo pacman -S curl · Debian/Ubuntu: sudo apt install curl"
                    .to_string()
            } else {
                format!("No se pudo ejecutar curl: {e}")
            }
        })?;
    if salida.status.success() {
        return Ok(salida.stdout);
    }
    let codigo = salida.status.code().unwrap_or(-1);
    Err(match codigo {
        6 | 7 | 28 => {
            "Sin conexión: no se pudo llegar a GitHub. Revisa tu red y vuelve a intentarlo."
                .to_string()
        }
        22 => "GitHub respondió con un error al pedir las versiones de Khaos.".to_string(),
        47 | 60 => "La conexión segura con GitHub falló (certificado o redirecciones).".to_string(),
        _ => format!("curl terminó con código {codigo} al hablar con GitHub."),
    })
}

/// Consulta las releases y evalúa el estado. Solo red si se llama.
pub fn consultar(config: &Config) -> Result<Estado, String> {
    let respuesta = ejecutar_curl(&[
        "-fsSL",
        "--max-time",
        "20",
        "--max-filesize",
        "2097152",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: Khaos-actualizador",
        URL_RELEASES,
    ])?;
    let texto = String::from_utf8_lossy(&respuesta);
    let releases = parsear_releases(&texto)?;
    Ok(evaluar(
        &releases,
        &Version::actual(),
        config.incluir_prereleases,
        config.version_saltada.as_deref(),
    ))
}

// ---------------------------------------------------------------------
// Descarga, verificación y preparación en carpeta aparte
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Descarga {
    pub version: String,
    /// Carpeta aparte donde queda la nueva versión preparada.
    pub carpeta: PathBuf,
    pub fichero: PathBuf,
    /// Cómo se verificó la integridad, en claro.
    pub verificacion: String,
    /// Binario encontrado dentro del paquete, si lo hay.
    pub binario: Option<PathBuf>,
}

fn dir_datos() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|p| Path::new(p).is_absolute())
                .map(|p| Path::new(&p).join(".local/share"))
        })?;
    Some(base.join("khos-rust/actualizaciones"))
}

/// Nombre de fichero seguro a partir del asset (sin rutas).
fn nombre_seguro(nombre: &str) -> Option<String> {
    let base = Path::new(nombre).file_name()?.to_str()?;
    if base.is_empty() || base.starts_with('.') {
        return None;
    }
    Some(base.to_string())
}

/// Entradas de un archivo comprimido que serían peligrosas al extraer.
pub fn entrada_segura(entrada: &str) -> bool {
    let e = entrada.trim();
    !e.is_empty()
        && !e.starts_with('/')
        && !e.split('/').any(|parte| parte == "..")
}

fn listar_y_extraer(fichero: &Path, destino: &Path) -> Result<bool, String> {
    let nombre = fichero
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_lowercase();
    let (listar, extraer): (Vec<&str>, Vec<&str>) = if nombre.ends_with(".zip") {
        (
            vec!["-Z1"],
            vec!["-o", "-q"],
        )
    } else if nombre.ends_with(".tar.gz") || nombre.ends_with(".tgz") {
        (vec!["-tzf"], vec!["-xzf"])
    } else {
        return Ok(false);
    };
    let programa = if nombre.ends_with(".zip") { "unzip" } else { "tar" };
    let fichero_str = fichero.to_string_lossy().into_owned();
    let destino_str = destino.to_string_lossy().into_owned();

    let mut args_listar: Vec<&str> = listar.clone();
    args_listar.push(&fichero_str);
    let salida = Command::new(programa)
        .args(&args_listar)
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                format!(
                    "Falta «{programa}» para descomprimir la actualización. \
                     En Arch/CachyOS: sudo pacman -S {programa}"
                )
            } else {
                format!("No se pudo ejecutar {programa}: {e}")
            }
        })?;
    if !salida.status.success() {
        return Err("El paquete descargado no se pudo leer como archivo comprimido.".into());
    }
    let listado = String::from_utf8_lossy(&salida.stdout);
    if listado.lines().any(|l| !entrada_segura(l)) {
        return Err(
            "El paquete contiene rutas peligrosas y no se ha descomprimido nada.".into(),
        );
    }
    let mut args_extraer: Vec<&str> = extraer.clone();
    if programa == "unzip" {
        args_extraer.push(&fichero_str);
        args_extraer.push("-d");
        args_extraer.push(&destino_str);
    } else {
        args_extraer.push(&fichero_str);
        args_extraer.push("-C");
        args_extraer.push(&destino_str);
    }
    let estado = Command::new(programa)
        .args(&args_extraer)
        .status()
        .map_err(|e| format!("No se pudo ejecutar {programa}: {e}"))?;
    if !estado.success() {
        return Err("No se pudo descomprimir la actualización.".into());
    }
    Ok(true)
}

fn buscar_binario(carpeta: &Path, profundidad: u8) -> Option<PathBuf> {
    let mut candidatos: Vec<PathBuf> = Vec::new();
    let entradas = fs::read_dir(carpeta).ok()?;
    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        if ruta.is_dir() && profundidad > 0 {
            if let Some(b) = buscar_binario(&ruta, profundidad - 1) {
                candidatos.push(b);
            }
        } else if ruta.is_file() {
            if let Some(nombre) = ruta.file_name().and_then(|n| n.to_str()) {
                if nombre == "khos-rust" || nombre == "khaos" {
                    candidatos.push(ruta);
                }
            }
        }
    }
    candidatos.sort_by_key(|p| p.components().count());
    candidatos.into_iter().next()
}

/// Descarga el asset elegido, lo verifica y lo deja preparado en una
/// carpeta aparte. No toca la instalación actual.
pub fn descargar(release: &Release) -> Result<Descarga, String> {
    let asset = elegir_asset(release).ok_or_else(|| {
        "Esta versión no trae ningún fichero descargable en GitHub.".to_string()
    })?;
    if asset.tamano > MAX_DESCARGA {
        return Err("El fichero de la actualización es demasiado grande; no se descarga.".into());
    }
    let nombre = nombre_seguro(&asset.nombre)
        .ok_or_else(|| "El nombre del fichero de la release no es válido.".to_string())?;
    let base = dir_datos().ok_or("No se encontró la carpeta de datos del usuario.")?;
    let carpeta = base.join(format!("Khaos-{}", release.version));
    fs::create_dir_all(&carpeta)
        .map_err(|e| format!("No se pudo crear {}: {e}", carpeta.display()))?;
    let fichero = carpeta.join(&nombre);
    let parcial = carpeta.join(format!(".{nombre}.parcial"));
    let parcial_str = parcial.to_string_lossy().into_owned();
    let maximo = MAX_DESCARGA.to_string();
    ejecutar_curl(&[
        "-fL",
        "--max-time",
        "300",
        "--max-filesize",
        &maximo,
        "-H",
        "User-Agent: Khaos-actualizador",
        "-o",
        &parcial_str,
        &asset.url,
    ])
    .map_err(|e| {
        let _ = fs::remove_file(&parcial);
        e
    })?;

    let datos = fs::read(&parcial)
        .map_err(|e| format!("No se pudo leer lo descargado: {e}"))?;
    let verificacion = verificar(asset, &datos)?;
    fs::rename(&parcial, &fichero)
        .map_err(|e| format!("No se pudo guardar la descarga: {e}"))?;

    let extraido = listar_y_extraer(&fichero, &carpeta)?;
    let binario = if extraido {
        buscar_binario(&carpeta, 3)
    } else {
        None
    };
    let instrucciones = format!(
        "Khaos {} descargado desde GitHub (pilahito/Khaos).\n\
         Verificación: {verificacion}\n\n\
         Esta carpeta es una copia aparte: tu instalación actual no se ha tocado.\n\
         Para probar la nueva versión, ejecuta el binario de esta carpeta\n\
         (si el paquete trae código fuente, compílalo con «cargo build --release --locked»).\n\
         Desde Khaos puedes sustituir el binario actual con copia de seguridad\n\
         del anterior, solo si lo confirmas en Ajustes.\n",
        release.version
    );
    let _ = fs::write(carpeta.join("INSTRUCCIONES.txt"), instrucciones);
    Ok(Descarga {
        version: release.version.to_string(),
        carpeta,
        fichero,
        verificacion,
        binario,
    })
}

fn verificar(asset: &Asset, datos: &[u8]) -> Result<String, String> {
    if asset.tamano > 0 && datos.len() as u64 != asset.tamano {
        return Err(format!(
            "Verificación fallida: se esperaban {} bytes y han llegado {}. No se instala nada.",
            asset.tamano,
            datos.len()
        ));
    }
    match &asset.sha256 {
        Some(esperado) => {
            let calculado = sha256_hex(datos);
            if &calculado != esperado {
                return Err(
                    "Verificación fallida: el SHA-256 no coincide con el publicado en GitHub. \
                     No se instala nada."
                        .into(),
                );
            }
            Ok("tamaño y SHA-256 coinciden con lo publicado en GitHub".into())
        }
        None => Ok(
            "tamaño correcto; la release no publica SHA-256, así que no se ha podido \
             comprobar la huella"
                .into(),
        ),
    }
}

/// Sustituye el binario actual por el descargado, con copia de
/// seguridad del anterior. Solo debe llamarse tras confirmación
/// expresa del usuario. Nunca toca la instalación estable ni rutas
/// del sistema.
pub fn sustituir_binario(descarga: &Descarga) -> Result<String, String> {
    let nuevo = descarga.binario.as_ref().ok_or_else(|| {
        "El paquete descargado no trae un binario «khos-rust» listo para sustituir; \
         queda en la carpeta aparte con instrucciones."
            .to_string()
    })?;
    let actual = std::env::current_exe()
        .map_err(|e| format!("No se pudo saber qué binario está en marcha: {e}"))?;
    sustituir_en(&actual, nuevo, &descarga.version)
}

fn sustituir_en(actual: &Path, nuevo: &Path, version_nueva: &str) -> Result<String, String> {
    let actual_str = actual.to_string_lossy();
    if actual_str.starts_with(RUTA_ESTABLE) {
        return Err(
            "Esta es la instalación estable y Khaos no la sustituye desde la app. \
             La nueva versión queda en la carpeta aparte."
                .into(),
        );
    }
    if actual_str.starts_with("/usr/") || actual_str.starts_with("/bin/") {
        return Err(
            "Khaos está instalado en una ruta del sistema; actualízalo con tu gestor \
             de paquetes. La nueva versión queda en la carpeta aparte."
                .into(),
        );
    }
    let carpeta = actual
        .parent()
        .ok_or("El binario actual no tiene carpeta.")?;
    let nombre = actual
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("El binario actual no tiene nombre válido.")?;
    let copia = carpeta.join(format!("{nombre}.anterior-{VERSION_ACTUAL}"));
    let temporal = carpeta.join(format!(".{nombre}.nuevo-{version_nueva}"));
    fs::copy(nuevo, &temporal)
        .map_err(|e| format!("No se pudo preparar el binario nuevo: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&temporal, fs::Permissions::from_mode(0o755));
    }
    if copia.exists() {
        let _ = fs::remove_file(&copia);
    }
    fs::rename(actual, &copia).map_err(|e| {
        let _ = fs::remove_file(&temporal);
        format!("No se pudo guardar la copia del binario anterior: {e}")
    })?;
    if let Err(e) = fs::rename(&temporal, actual) {
        // Volver atrás: restaurar el anterior.
        let _ = fs::rename(&copia, actual);
        return Err(format!(
            "No se pudo colocar el binario nuevo ({e}); se ha restaurado el anterior."
        ));
    }
    Ok(format!(
        "Binario sustituido por Khaos {version_nueva}. El anterior queda en {} \
         por si quieres volver atrás. Cierra y abre Khaos para usar la nueva versión; \
         no se reinicia solo.",
        copia.display()
    ))
}

// ---------------------------------------------------------------------
// SHA-256 propio (sin crate nueva) para verificar descargas
// ---------------------------------------------------------------------

pub fn sha256_hex(datos: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bits = (datos.len() as u64).wrapping_mul(8);
    let mut mensaje = datos.to_vec();
    mensaje.push(0x80);
    while mensaje.len() % 64 != 56 {
        mensaje.push(0);
    }
    mensaje.extend_from_slice(&bits.to_be_bytes());
    for bloque in mensaje.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                bloque[i * 4],
                bloque[i * 4 + 1],
                bloque[i * 4 + 2],
                bloque[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (i, v) in [a, b, c, d, e, f, g, hh].iter().enumerate() {
            h[i] = h[i].wrapping_add(*v);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(etiqueta: &str, prerelease: bool) -> Release {
        Release {
            etiqueta: etiqueta.into(),
            version: Version::parsear(etiqueta).unwrap(),
            nombre: String::new(),
            fecha: "2026-12-18".into(),
            notas: String::new(),
            prerelease,
            url_web: String::new(),
            assets: Vec::new(),
        }
    }

    #[test]
    fn comparacion_de_versiones() {
        let v = |s: &str| Version::parsear(s).unwrap();
        assert!(v("v0.4.0") > v("0.3.0"));
        assert!(v("0.10.0") > v("0.9.9"));
        assert_eq!(v("v1.2"), v("1.2.0"));
        assert!(v("0.4.0") > v("0.4.0-beta.1"));
        assert!(v("0.4.0-beta.2") > v("0.4.0-beta.1"));
        assert!(Version::parsear("sin-version").is_none());
        assert!(Version::parsear("").is_none());
        assert_eq!(v("v0.4.0").to_string(), "0.4.0");
    }

    const EJEMPLO: &str = r##"[
      {"tag_name":"v0.5.0-beta.1","name":"Beta","published_at":"2026-12-20T10:00:00Z",
       "body":"Novedades\n- **Mano** mejorada\n- Chino y japonés","prerelease":true,
       "draft":false,"html_url":"https://github.com/pilahito/Khaos/releases/tag/v0.5.0-beta.1",
       "assets":[]},
      {"tag_name":"v0.4.0","name":"Khaos 0.4.0","published_at":"2026-12-18T09:00:00Z",
       "body":"Actualización desde la app","prerelease":false,"draft":false,
       "html_url":"https://github.com/pilahito/Khaos/releases/tag/v0.4.0",
       "assets":[
         {"name":"Khaos-0.4.0-windows.zip","size":100,
          "browser_download_url":"https://github.com/pilahito/Khaos/releases/download/v0.4.0/Khaos-0.4.0-windows.zip"},
         {"name":"Khaos-0.4.0-linux.zip","size":12345,
          "digest":"sha256:ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789",
          "browser_download_url":"https://github.com/pilahito/Khaos/releases/download/v0.4.0/Khaos-0.4.0-linux.zip"},
         {"name":"otro.zip","size":1,
          "browser_download_url":"https://ejemplo.com/otro.zip"}
       ]},
      {"tag_name":"v9.9.9","name":"Borrador","prerelease":false,"draft":true,"assets":[]}
    ]"##;

    #[test]
    fn parseo_de_releases_con_ejemplo() {
        let releases = parsear_releases(EJEMPLO).unwrap();
        assert_eq!(releases.len(), 2, "el borrador se descarta");
        assert_eq!(releases[0].version.to_string(), "0.5.0-beta.1");
        let estable = &releases[1];
        assert_eq!(estable.fecha, "2026-12-18");
        // El asset de fuera de GitHub se descarta al parsear.
        assert_eq!(estable.assets.len(), 2);
        let elegido = elegir_asset(estable).unwrap();
        assert_eq!(elegido.nombre, "Khaos-0.4.0-linux.zip");
        assert_eq!(elegido.tamano, 12345);
        assert!(elegido.sha256.as_deref().unwrap().starts_with("abcdef"));
        assert!(parsear_releases("[]").unwrap().is_empty());
        assert!(parsear_releases("no-json").is_err());
    }

    #[test]
    fn estados_de_actualizacion() {
        let actual = Version::parsear("0.3.0").unwrap();
        // Sin releases: se dice tal cual, no «actualizado».
        assert_eq!(evaluar(&[], &actual, false, None), Estado::SinReleases);
        let releases = parsear_releases(EJEMPLO).unwrap();
        // Canal estable: ignora la beta y ofrece la 0.4.0.
        match evaluar(&releases, &actual, false, None) {
            Estado::Disponible(r) => assert_eq!(r.version.to_string(), "0.4.0"),
            otro => panic!("esperaba Disponible, llegó {otro:?}"),
        }
        // Con pre-releases: ofrece la beta, que es mayor.
        match evaluar(&releases, &actual, true, None) {
            Estado::Disponible(r) => assert_eq!(r.version.to_string(), "0.5.0-beta.1"),
            otro => panic!("esperaba Disponible beta, llegó {otro:?}"),
        }
        // Saltar esta versión.
        match evaluar(&releases, &actual, false, Some("0.4.0")) {
            Estado::Saltada(r) => assert_eq!(r.version.to_string(), "0.4.0"),
            otro => panic!("esperaba Saltada, llegó {otro:?}"),
        }
        // Ya en la última estable.
        let al_dia = Version::parsear("0.4.0").unwrap();
        assert_eq!(
            evaluar(&releases, &al_dia, false, None),
            Estado::Actualizado {
                ultima: Some("0.4.0".into())
            }
        );
        let _ = release("v0.4.0", false);
    }

    #[test]
    fn seleccion_de_asset() {
        let mut r = release("v0.4.0", false);
        assert!(elegir_asset(&r).is_none());
        r.assets = vec![
            Asset {
                nombre: "notas.txt".into(),
                url: "https://github.com/pilahito/Khaos/releases/download/v0.4.0/notas.txt".into(),
                tamano: 1,
                sha256: None,
            },
            Asset {
                nombre: "khaos.tar.gz".into(),
                url: "https://github.com/pilahito/Khaos/releases/download/v0.4.0/khaos.tar.gz".into(),
                tamano: 2,
                sha256: None,
            },
        ];
        assert_eq!(elegir_asset(&r).unwrap().nombre, "khaos.tar.gz");
    }

    #[test]
    fn sha256_y_verificacion() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let asset = Asset {
            nombre: "khaos.zip".into(),
            url: "https://github.com/pilahito/Khaos/releases/download/v1/khaos.zip".into(),
            tamano: 3,
            sha256: Some(sha256_hex(b"abc")),
        };
        assert!(verificar(&asset, b"abc").is_ok());
        assert!(verificar(&asset, b"abd").is_err(), "huella distinta");
        assert!(verificar(&asset, b"ab").is_err(), "tamaño distinto");
        let sin_huella = Asset {
            sha256: None,
            ..asset.clone()
        };
        let texto = verificar(&sin_huella, b"abc").unwrap();
        assert!(texto.contains("no publica SHA-256"));
    }

    #[test]
    fn config_y_automatico() {
        let config = Config {
            incluir_prereleases: true,
            automatico: true,
            frecuencia_horas: 12,
            version_saltada: Some("0.4.0".into()),
            ultima_comprobacion: 1000,
        };
        let vuelta = decodificar_config(&codificar_config(&config)).unwrap();
        assert_eq!(vuelta, config);
        // Desactivado por defecto: nunca comprueba solo.
        assert!(!debe_comprobar_auto(&Config::default(), u64::MAX / 2));
        assert!(!debe_comprobar_auto(&config, 1000 + 11 * 3600));
        assert!(debe_comprobar_auto(&config, 1000 + 12 * 3600));
    }

    #[test]
    fn notas_y_rutas_seguras() {
        let resumen = resumir_notas("## Novedades\n- **Mano** mejorada\n\n- `curl` nuevo");
        assert!(resumen.contains("Novedades"));
        assert!(resumen.contains("Mano mejorada"));
        assert!(!resumen.contains('*'));
        assert_eq!(resumir_notas(""), "Sin notas publicadas para esta versión.");
        assert!(entrada_segura("Khaos-0.4.0/khos-rust"));
        assert!(!entrada_segura("../fuera"));
        assert!(!entrada_segura("/etc/passwd"));
        assert!(!entrada_segura("a/../../b"));
        assert!(url_de_github(
            "https://github.com/pilahito/Khaos/releases/download/v0.4.0/x.zip"
        ));
        assert!(!url_de_github("https://ejemplo.com/x.zip"));
    }

    #[test]
    fn sustituir_con_copia_y_protecciones() {
        let base = std::env::temp_dir().join(format!("khaos-upd-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let actual = base.join("khos-rust");
        let nuevo = base.join("nuevo");
        fs::write(&actual, b"viejo").unwrap();
        fs::write(&nuevo, b"nuevo").unwrap();
        let msg = sustituir_en(&actual, &nuevo, "0.4.0").unwrap();
        assert_eq!(fs::read(&actual).unwrap(), b"nuevo");
        let copia = base.join(format!("khos-rust.anterior-{VERSION_ACTUAL}"));
        assert_eq!(fs::read(&copia).unwrap(), b"viejo");
        assert!(msg.contains("volver atrás"));
        // La instalación estable y las rutas del sistema no se tocan.
        assert!(sustituir_en(
            Path::new("/mnt/velocidad/Apps/KHOS-Rust/khos-rust"),
            &nuevo,
            "0.4.0"
        )
        .is_err());
        assert!(sustituir_en(Path::new("/usr/bin/khos-rust"), &nuevo, "0.4.0").is_err());
        let _ = fs::remove_dir_all(&base);
    }
}
