//! Iluminación unificada de Khaos: efectos de colores por dispositivo o
//! sincronizados, con perfiles guardados.
//!
//! Vías reales, sin simular éxito:
//! - Placa/torre Gigabyte B760 (ITE 048d:5702): el helper aislado
//!   `rgb/control-torre` de `rgb.rs`, que solo confirma color fijo en modo
//!   Direct. El apagado se envía como color negro; cualquier otro efecto
//!   sobre la placa se marca «Sin verificar» y no se envía, porque el
//!   helper no lo admite.
//! - Ratón G502 X PLUS, teclado Serike V2 y auriculares G733: OpenRGB por
//!   línea de comandos (`/usr/bin/openrgb`), con argumentos fijos, sin
//!   shell, con tiempo límite y salida limitada. Primero se lista lo que
//!   OpenRGB ve (`--list-devices`) y solo se aplica si el dispositivo
//!   aparece y el modo elegido está entre los modos que él mismo declara.
//!   Si OpenRGB no está instalado o el dispositivo no aparece, el
//!   resultado es «Sin verificar», nunca un éxito inventado.
//!
//! Los perfiles se guardan en `~/.config/khos-rust/iluminacion.json`
//! (carpeta privada 0700, como el resto de la configuración de KHOS).

use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub const MAX_PERFILES: usize = 16;
const LIMITE_SALIDA: usize = 256 * 1024;
const OPENRGB: &str = "/usr/bin/openrgb";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Efecto {
    Fijo,
    Respiracion,
    Ola,
    Reactivo,
    Apagado,
}

impl Efecto {
    pub const ALL: [Self; 5] = [
        Self::Fijo,
        Self::Respiracion,
        Self::Ola,
        Self::Reactivo,
        Self::Apagado,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Fijo => "Color fijo",
            Self::Respiracion => "Respiración",
            Self::Ola => "Ola / arcoíris",
            Self::Reactivo => "Reactivo",
            Self::Apagado => "Apagado",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Fijo => "fijo",
            Self::Respiracion => "respiracion",
            Self::Ola => "ola",
            Self::Reactivo => "reactivo",
            Self::Apagado => "apagado",
        }
    }

    pub fn desde_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.id() == id)
    }

    /// Nombres de modo que OpenRGB usa según el dispositivo, en orden de
    /// preferencia. Solo se usa uno si el dispositivo lo declara.
    pub fn modos_openrgb(self) -> &'static [&'static str] {
        match self {
            Self::Fijo => &["Static", "Direct", "Fixed", "Solid"],
            Self::Respiracion => &["Breathing", "Breathe", "Pulsing"],
            Self::Ola => &["Rainbow Wave", "Spectrum Cycle", "Rainbow", "Wave", "Color Cycle"],
            Self::Reactivo => &["Reactive", "Ripple", "Reactive Ripple"],
            Self::Apagado => &["Off", "Static", "Direct"],
        }
    }

    pub fn usa_velocidad(self) -> bool {
        matches!(self, Self::Respiracion | Self::Ola | Self::Reactivo)
    }

    pub fn usa_color(self) -> bool {
        !matches!(self, Self::Apagado | Self::Ola)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dispositivo {
    Raton,
    Teclado,
    Auriculares,
    Placa,
}

impl Dispositivo {
    pub const ALL: [Self; 4] = [Self::Raton, Self::Teclado, Self::Auriculares, Self::Placa];

    pub fn label(self) -> &'static str {
        match self {
            Self::Raton => "Ratón G502 X PLUS",
            Self::Teclado => "Teclado Serike V2",
            Self::Auriculares => "Auriculares G733",
            Self::Placa => "Placa / torre Gigabyte B760",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Raton => "raton",
            Self::Teclado => "teclado",
            Self::Auriculares => "auriculares",
            Self::Placa => "placa",
        }
    }

    pub fn desde_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.id() == id)
    }

    /// Fragmentos (en minúsculas) para reconocer el dispositivo en el
    /// listado de OpenRGB.
    fn patrones(self) -> &'static [&'static str] {
        match self {
            Self::Raton => &["g502"],
            Self::Teclado => &["serike", "newskill"],
            Self::Auriculares => &["g733"],
            Self::Placa => &["gigabyte", "rgb fusion", "ite"],
        }
    }

    pub fn nota_via(self) -> &'static str {
        match self {
            Self::Placa => "Vía helper aislado OpenRGB (ITE 048d:5702): solo color fijo Direct confirmado; el resto, «Sin verificar».",
            Self::Auriculares => "HeadsetControl solo enciende/apaga las luces del G733; los efectos irían por OpenRGB si lo detecta. «Sin verificar».",
            Self::Teclado => "El Serike V2 no tiene protocolo de RGB documentado; los efectos irían por OpenRGB si lo detecta. «Sin verificar».",
            Self::Raton => "Efectos por OpenRGB si detecta el G502 X PLUS. «Sin verificar» hasta probarlo en TitanOS.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ajuste {
    pub efecto: Efecto,
    pub color: [u8; 3],
    /// 0..=100
    pub brillo: u8,
    /// 0..=100
    pub velocidad: u8,
}

impl Default for Ajuste {
    fn default() -> Self {
        Self {
            efecto: Efecto::Fijo,
            color: [0, 184, 255],
            brillo: 80,
            velocidad: 50,
        }
    }
}

impl Ajuste {
    pub fn validar(&self) -> Result<(), String> {
        if self.brillo > 100 || self.velocidad > 100 {
            return Err("Brillo y velocidad deben estar entre 0 y 100.".into());
        }
        Ok(())
    }

    /// Color con el brillo aplicado, para vías que solo aceptan color
    /// (el helper de la torre). Apagado es siempre negro.
    pub fn color_efectivo(&self) -> [u8; 3] {
        if self.efecto == Efecto::Apagado {
            return [0, 0, 0];
        }
        let b = u32::from(self.brillo);
        self.color.map(|c| ((u32::from(c) * b) / 100) as u8)
    }

    pub fn hex(&self) -> String {
        let c = self.color_efectivo();
        format!("{:02X}{:02X}{:02X}", c[0], c[1], c[2])
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Perfil {
    pub nombre: String,
    pub ajuste: Ajuste,
    pub dispositivos: [bool; 4],
    pub sincronizado: bool,
}

impl Perfil {
    pub fn validar(&self) -> Result<(), String> {
        if self.nombre.trim().is_empty()
            || self.nombre.chars().count() > 45
            || self.nombre.chars().any(|c| c.is_control())
        {
            return Err("Nombre de perfil no válido.".into());
        }
        if !self.dispositivos.iter().any(|d| *d) {
            return Err("El perfil debe incluir al menos un dispositivo.".into());
        }
        self.ajuste.validar()
    }

    pub fn seleccionados(&self) -> Vec<Dispositivo> {
        Dispositivo::ALL
            .into_iter()
            .filter(|d| self.dispositivos[*d as usize])
            .collect()
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Config {
    pub perfiles: Vec<Perfil>,
    pub apagar_al_cerrar: bool,
    /// Aplicar el perfil de sincronización al abrir Khaos. Solo si el
    /// usuario lo activa; por defecto, no.
    pub aplicar_al_arrancar: bool,
    /// Nombre del perfil a aplicar al arrancar.
    pub perfil_arranque: Option<String>,
}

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

fn ruta() -> io::Result<PathBuf> {
    Ok(dir_config()?.join("iluminacion.json"))
}

fn ajuste_json(a: &Ajuste) -> Value {
    json!({
        "efecto": a.efecto.id(),
        "color": a.color,
        "brillo": a.brillo,
        "velocidad": a.velocidad,
    })
}

fn ajuste_desde(v: &Value) -> Result<Ajuste, String> {
    let efecto = v
        .get("efecto")
        .and_then(Value::as_str)
        .and_then(Efecto::desde_id)
        .ok_or("Efecto no reconocido")?;
    let lista = v
        .get("color")
        .and_then(Value::as_array)
        .filter(|a| a.len() == 3)
        .ok_or("Color no válido")?;
    let mut color = [0u8; 3];
    for (i, n) in lista.iter().enumerate() {
        color[i] = u8::try_from(n.as_u64().ok_or("Color no válido")?)
            .map_err(|_| "Color no válido")?;
    }
    let numero = |clave: &str| -> Result<u8, String> {
        let n = v.get(clave).and_then(Value::as_u64).ok_or("Valor no válido")?;
        u8::try_from(n).map_err(|_| "Valor no válido".to_string())
    };
    let ajuste = Ajuste {
        efecto,
        color,
        brillo: numero("brillo")?,
        velocidad: numero("velocidad")?,
    };
    ajuste.validar()?;
    Ok(ajuste)
}

pub fn codificar(config: &Config) -> String {
    json!({
        "apagar_al_cerrar": config.apagar_al_cerrar,
        "aplicar_al_arrancar": config.aplicar_al_arrancar,
        "perfil_arranque": config.perfil_arranque,
        "perfiles": config.perfiles.iter().map(|p| json!({
            "nombre": p.nombre,
            "sincronizado": p.sincronizado,
            "dispositivos": Dispositivo::ALL.iter()
                .filter(|d| p.dispositivos[**d as usize])
                .map(|d| d.id()).collect::<Vec<_>>(),
            "ajuste": ajuste_json(&p.ajuste),
        })).collect::<Vec<_>>(),
    })
    .to_string()
}

pub fn decodificar(s: &str) -> Result<Config, String> {
    if s.len() > 32768 {
        return Err("El archivo de iluminación es demasiado grande".into());
    }
    let v: Value =
        serde_json::from_str(s).map_err(|_| "El archivo de iluminación no es un JSON válido".to_string())?;
    let lista = v
        .get("perfiles")
        .and_then(Value::as_array)
        .filter(|a| a.len() <= MAX_PERFILES)
        .ok_or("Formato de perfiles no reconocido")?;
    let mut perfiles = Vec::new();
    for entrada in lista {
        let nombre = entrada
            .get("nombre")
            .and_then(Value::as_str)
            .ok_or("Nombre de perfil no válido")?
            .to_string();
        let mut dispositivos = [false; 4];
        for id in entrada
            .get("dispositivos")
            .and_then(Value::as_array)
            .ok_or("Dispositivos no válidos")?
        {
            let d = id
                .as_str()
                .and_then(Dispositivo::desde_id)
                .ok_or("Dispositivo no reconocido")?;
            dispositivos[d as usize] = true;
        }
        let perfil = Perfil {
            nombre,
            ajuste: ajuste_desde(entrada.get("ajuste").ok_or("Falta el ajuste")?)?,
            dispositivos,
            sincronizado: entrada
                .get("sincronizado")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        };
        perfil.validar()?;
        perfiles.push(perfil);
    }
    Ok(Config {
        perfiles,
        apagar_al_cerrar: v
            .get("apagar_al_cerrar")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        aplicar_al_arrancar: v
            .get("aplicar_al_arrancar")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        perfil_arranque: v
            .get("perfil_arranque")
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}

pub fn cargar() -> Result<Config, String> {
    let path = ruta().map_err(|e| e.to_string())?;
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() && meta.len() <= 32768 => (),
        Ok(_) => return Err("KHOS no abre enlaces ni archivos de iluminación demasiado grandes".into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Config::default()),
        Err(e) => return Err(e.to_string()),
    }
    decodificar(&fs::read_to_string(path).map_err(|e| e.to_string())?)
}

pub fn guardar(config: &Config) -> Result<(), String> {
    if config.perfiles.len() > MAX_PERFILES {
        return Err("Hay demasiados perfiles de iluminación.".into());
    }
    for p in &config.perfiles {
        p.validar()?;
    }
    let encoded = codificar(config);
    decodificar(&encoded)?;
    let path = ruta().map_err(|e| e.to_string())?;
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
    let stage = parent.join(format!(".iluminacion-{}.tmp", std::process::id()));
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

/// Ejecuta OpenRGB con argumentos fijos, sin shell y con tiempo límite.
/// Nunca se le pasa texto libre del usuario: solo índices, modos de la
/// lista conocida y colores hexadecimales generados por Khaos.
fn ejecutar_openrgb(args: &[&str], segundos: &str) -> Result<String, String> {
    if !Path::new(OPENRGB).is_file() {
        return Err(
            "Sin verificar: OpenRGB no está instalado en /usr/bin/openrgb.".into(),
        );
    }
    let output = Command::new("/usr/bin/timeout")
        .args([segundos, OPENRGB, "--noautoconnect"])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|_| "Sin verificar: no se pudo ejecutar OpenRGB.".to_owned())?;
    if output.stdout.len() > LIMITE_SALIDA || output.stderr.len() > LIMITE_SALIDA {
        return Err("Sin verificar: OpenRGB devolvió demasiada salida.".into());
    }
    if output.status.code() == Some(124) {
        return Err("Sin verificar: OpenRGB no respondió a tiempo.".into());
    }
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let err = String::from_utf8_lossy(&output.stderr);
    let detalle = err
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("OpenRGB no aceptó el ajuste.");
    Err(format!(
        "Sin verificar: {}",
        detalle.chars().filter(|c| !c.is_control()).take(180).collect::<String>()
    ))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VistoOpenRgb {
    pub indice: u32,
    pub nombre: String,
    pub modos: Vec<String>,
    pub zonas: Vec<String>,
}

/// Analiza la salida de `openrgb --list-devices`. Formato esperado:
/// bloques «N: Nombre» con líneas «Modes: [...]» y «Zones:»/«Zone N:».
/// Lo que no se reconoce se ignora; nunca se inventa un dispositivo.
pub fn analizar_listado(texto: &str) -> Vec<VistoOpenRgb> {
    let mut vistos: Vec<VistoOpenRgb> = Vec::new();
    for linea in texto.lines() {
        let l = linea.trim();
        // Cabecera de bloque: «0: Logitech G502 X PLUS»
        if let Some((num, nombre)) = l.split_once(':') {
            if !num.is_empty()
                && num.bytes().all(|b| b.is_ascii_digit())
                && !nombre.trim().is_empty()
                && !l.starts_with("Zone")
            {
                if let Ok(indice) = num.parse::<u32>() {
                    vistos.push(VistoOpenRgb {
                        indice,
                        nombre: nombre.trim().chars().take(120).collect(),
                        modos: Vec::new(),
                        zonas: Vec::new(),
                    });
                    continue;
                }
            }
        }
        let Some(actual) = vistos.last_mut() else { continue };
        if let Some(modos) = l.strip_prefix("Modes:") {
            let limpio = modos.trim().trim_start_matches('[').trim_end_matches(']');
            actual.modos = limpio
                .split(|c: char| c == ',' || c == ';')
                .flat_map(|parte| {
                    // «[Direct] Static Breathing»: nombres con espacios
                    // conocidos se conservan enteros si coinciden.
                    let parte = parte.trim().trim_matches(|c| c == '[' || c == ']');
                    if parte.is_empty() {
                        Vec::new()
                    } else {
                        vec![parte.to_string()]
                    }
                })
                .collect();
            // Si venían separados por espacios, se reconstruyen los modos
            // conocidos de varias palabras y el resto como palabras sueltas.
            if actual.modos.len() == 1 && actual.modos[0].contains(' ') {
                actual.modos = separar_modos(&actual.modos[0]);
            }
        } else if let Some(zona) = l.strip_prefix("Zone ") {
            if let Some((_, nombre)) = zona.split_once(':') {
                let nombre = nombre.trim();
                if !nombre.is_empty() {
                    actual.zonas.push(nombre.chars().take(80).collect());
                }
            }
        }
    }
    vistos
}

fn separar_modos(texto: &str) -> Vec<String> {
    const CONOCIDOS: [&str; 6] = [
        "Rainbow Wave",
        "Spectrum Cycle",
        "Color Cycle",
        "Reactive Ripple",
        "Color Shift",
        "Direct",
    ];
    let mut resto = format!(" {texto} ");
    let mut modos = Vec::new();
    for conocido in CONOCIDOS {
        let buscado = format!(" {conocido} ");
        if resto.contains(&buscado) {
            modos.push(conocido.to_string());
            resto = resto.replace(&buscado, " ");
        }
    }
    for palabra in resto.split_whitespace() {
        modos.push(palabra.trim_matches(|c| c == '[' || c == ']').to_string());
    }
    modos.retain(|m| !m.is_empty());
    modos
}

pub fn detectar_openrgb() -> Result<Vec<VistoOpenRgb>, String> {
    let salida = ejecutar_openrgb(&["--list-devices"], "20s")?;
    Ok(analizar_listado(&salida))
}

pub fn buscar<'a>(dispositivo: Dispositivo, vistos: &'a [VistoOpenRgb]) -> Option<&'a VistoOpenRgb> {
    vistos.iter().find(|v| {
        let nombre = v.nombre.to_ascii_lowercase();
        dispositivo.patrones().iter().any(|p| nombre.contains(p))
    })
}

/// Elige el modo OpenRGB para un efecto solo entre los que el propio
/// dispositivo declara. Sin modos declarados no se adivina.
pub fn elegir_modo(efecto: Efecto, modos: &[String]) -> Option<String> {
    for candidato in efecto.modos_openrgb() {
        if let Some(m) = modos.iter().find(|m| m.eq_ignore_ascii_case(candidato)) {
            return Some(m.clone());
        }
    }
    None
}

/// Argumentos fijos para aplicar un ajuste a un índice OpenRGB.
pub fn argumentos_aplicar(indice: u32, modo: &str, ajuste: &Ajuste) -> Vec<String> {
    let mut args = vec![
        "--device".to_string(),
        indice.to_string(),
        "--mode".to_string(),
        modo.to_string(),
    ];
    if ajuste.efecto.usa_color() || ajuste.efecto == Efecto::Apagado {
        args.push("--color".to_string());
        args.push(ajuste.hex());
    }
    args.push("--brightness".to_string());
    args.push(ajuste.brillo.to_string());
    if ajuste.efecto.usa_velocidad() {
        args.push("--speed".to_string());
        args.push(ajuste.velocidad.to_string());
    }
    args
}

/// Aplica un ajuste a un dispositivo por su vía real. El resultado dice
/// exactamente qué se envió o por qué no; «Sin verificar» si la vía no
/// está confirmada en este equipo.
pub fn aplicar(dispositivo: Dispositivo, ajuste: &Ajuste) -> Result<String, String> {
    ajuste.validar()?;
    if dispositivo == Dispositivo::Placa {
        return match ajuste.efecto {
            Efecto::Fijo | Efecto::Apagado => {
                let color = ajuste.color_efectivo();
                crate::rgb::apply(color).map(|msg| {
                    format!(
                        "Placa/torre: color #{:02X}{:02X}{:02X} enviado por el helper aislado. {msg}",
                        color[0], color[1], color[2]
                    )
                })
            }
            otro => Err(format!(
                "Sin verificar: el helper aislado de la torre solo confirma color fijo Direct; el efecto «{}» no se ha enviado a la placa.",
                otro.label()
            )),
        };
    }
    let vistos = detectar_openrgb()?;
    let visto = buscar(dispositivo, &vistos).ok_or_else(|| {
        format!(
            "Sin verificar: OpenRGB no detecta {} en este equipo; no se ha enviado nada.",
            dispositivo.label()
        )
    })?;
    let modo = elegir_modo(ajuste.efecto, &visto.modos).ok_or_else(|| {
        format!(
            "Sin verificar: {} no declara un modo para «{}» (declara: {}); no se ha enviado nada.",
            visto.nombre,
            ajuste.efecto.label(),
            if visto.modos.is_empty() {
                "ninguno legible".to_string()
            } else {
                visto.modos.join(", ")
            }
        )
    })?;
    let args = argumentos_aplicar(visto.indice, &modo, ajuste);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    ejecutar_openrgb(&refs, "20s")?;
    Ok(format!(
        "{}: efecto «{}» (modo OpenRGB «{}») enviado. Comprueba las luces en el dispositivo; sigue «Sin verificar» hasta verlo en TitanOS.",
        dispositivo.label(),
        ajuste.efecto.label(),
        modo
    ))
}

/// Aplica el mismo ajuste a varios dispositivos (sincronizado) y devuelve
/// el resultado de cada uno por separado: un fallo no oculta a los demás.
pub fn aplicar_a(
    dispositivos: &[Dispositivo],
    ajuste: &Ajuste,
) -> Vec<(Dispositivo, Result<String, String>)> {
    dispositivos
        .iter()
        .map(|d| (*d, aplicar(*d, ajuste)))
        .collect()
}

/// Aplica un ajuste a cualquier dispositivo que OpenRGB detecte, por
/// su índice, usando solo modos que el propio dispositivo declara.
/// Es la vía del editor universal: no depende del modelo.
pub fn aplicar_indice(visto: &VistoOpenRgb, ajuste: &Ajuste) -> Result<String, String> {
    ajuste.validar()?;
    let modo = elegir_modo(ajuste.efecto, &visto.modos).ok_or_else(|| {
        format!(
            "No disponible: {} no declara un modo para «{}» (declara: {}); no se ha enviado nada.",
            visto.nombre,
            ajuste.efecto.label(),
            if visto.modos.is_empty() {
                "ninguno legible".to_string()
            } else {
                visto.modos.join(", ")
            }
        )
    })?;
    let args = argumentos_aplicar(visto.indice, &modo, ajuste);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    ejecutar_openrgb(&refs, "20s")?;
    Ok(format!(
        "{}: efecto «{}» (modo OpenRGB «{}») enviado. Comprueba las luces; sigue «Sin verificar» hasta verlo en tu equipo.",
        visto.nombre,
        ajuste.efecto.label(),
        modo
    ))
}

/// Sincronización maestra: el mismo color/efecto/brillo/velocidad a
/// TODOS los dispositivos que OpenRGB detecte a la vez, más la placa
/// por su helper aislado si OpenRGB no la expone. Devuelve el
/// resultado de cada dispositivo por separado: quién aplicó, quién no
/// soporta ese efecto y quién falló. Nunca un éxito global fingido.
pub fn sincronizar_todos(ajuste: &Ajuste) -> Vec<(String, Result<String, String>)> {
    let mut resultados: Vec<(String, Result<String, String>)> = Vec::new();
    match detectar_openrgb() {
        Ok(vistos) => {
            let placa_en_openrgb = buscar(Dispositivo::Placa, &vistos).is_some();
            if vistos.is_empty() {
                resultados.push((
                    "OpenRGB".into(),
                    Err("Sin lectura: OpenRGB no detecta ningún dispositivo de iluminación.".into()),
                ));
            }
            for visto in &vistos {
                resultados.push((visto.nombre.clone(), aplicar_indice(visto, ajuste)));
            }
            if !placa_en_openrgb {
                resultados.push((
                    Dispositivo::Placa.label().into(),
                    aplicar(Dispositivo::Placa, ajuste),
                ));
            }
        }
        Err(e) => {
            resultados.push(("OpenRGB".into(), Err(e)));
            resultados.push((
                Dispositivo::Placa.label().into(),
                aplicar(Dispositivo::Placa, ajuste),
            ));
        }
    }
    resultados
}

/// Resumen honesto de una sincronización: cuántos aplicaron de cuántos.
pub fn resumen_sync(resultados: &[(String, Result<String, String>)]) -> String {
    let bien = resultados.iter().filter(|(_, r)| r.is_ok()).count();
    let mut texto = format!(
        "Sincronización: {bien} de {} dispositivo(s) aplicaron el ajuste.",
        resultados.len()
    );
    for (nombre, r) in resultados {
        texto.push_str(&format!(
            "\n{} {}: {}",
            if r.is_ok() { "✓" } else { "✗" },
            nombre,
            match r {
                Ok(m) => m.clone(),
                Err(m) => m.clone(),
            }
        ));
    }
    texto
}

pub fn resumen(resultados: &[(Dispositivo, Result<String, String>)]) -> String {
    resultados
        .iter()
        .map(|(_, r)| match r {
            Ok(msg) => msg.clone(),
            Err(msg) => msg.clone(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Zonas RGB que OpenRGB expone para la placa, si la detecta. El helper
/// aislado de la torre no expone zonas, así que sin OpenRGB del sistema
/// esto es «Sin verificar».
pub fn zonas_placa() -> Result<Vec<String>, String> {
    let vistos = detectar_openrgb()?;
    let placa = buscar(Dispositivo::Placa, &vistos).ok_or(
        "Sin verificar: OpenRGB del sistema no detecta la placa; el helper aislado no expone zonas.",
    )?;
    if placa.zonas.is_empty() {
        return Err(format!(
            "Sin verificar: OpenRGB detecta «{}» pero no declara zonas legibles.",
            placa.nombre
        ));
    }
    Ok(placa.zonas.clone())
}

/// Apaga las luces de los dispositivos indicados. Solo se llama si el
/// usuario activó «apagar al cerrar»; los fallos se ignoran a propósito
/// porque la ventana ya se está cerrando.
/// Apaga todas las luces de una vez: todo lo que OpenRGB detecte
/// más la placa, con respuesta por dispositivo. Quien no responda
/// queda marcado; no se finge un apagado global.
pub fn apagar_todos() -> Vec<(String, Result<String, String>)> {
    sincronizar_todos(&Ajuste { efecto: Efecto::Apagado, ..Ajuste::default() })
}

pub fn apagar(dispositivos: &[Dispositivo]) {
    let ajuste = Ajuste {
        efecto: Efecto::Apagado,
        ..Ajuste::default()
    };
    for d in dispositivos {
        let _ = aplicar(*d, &ajuste);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn efectos_y_dispositivos_round_trip() {
        for e in Efecto::ALL {
            assert_eq!(Efecto::desde_id(e.id()), Some(e));
        }
        for d in Dispositivo::ALL {
            assert_eq!(Dispositivo::desde_id(d.id()), Some(d));
        }
        assert_eq!(Efecto::desde_id("inventado"), None);
    }

    #[test]
    fn brillo_escala_el_color_y_apagado_es_negro() {
        let a = Ajuste { efecto: Efecto::Fijo, color: [200, 100, 0], brillo: 50, velocidad: 50 };
        assert_eq!(a.color_efectivo(), [100, 50, 0]);
        assert_eq!(a.hex(), "643200");
        let apagado = Ajuste { efecto: Efecto::Apagado, ..a };
        assert_eq!(apagado.color_efectivo(), [0, 0, 0]);
        assert!(Ajuste { brillo: 101, ..a }.validar().is_err());
    }

    #[test]
    fn perfiles_round_trip_y_validacion() {
        let config = Config {
            apagar_al_cerrar: true,
            aplicar_al_arrancar: true,
            perfil_arranque: Some("Azul Titan".into()),
            perfiles: vec![Perfil {
                nombre: "Azul Titan".into(),
                ajuste: Ajuste::default(),
                dispositivos: [true, false, true, true],
                sincronizado: true,
            }],
        };
        let vuelta = decodificar(&codificar(&config)).unwrap();
        assert_eq!(vuelta, config);
        assert_eq!(vuelta.perfiles[0].seleccionados().len(), 3);
        let mut mal = config.clone();
        mal.perfiles[0].dispositivos = [false; 4];
        assert!(decodificar(&codificar(&mal)).is_err());
        assert!(decodificar(r#"{"perfiles":[{"nombre":"X","dispositivos":["raton"],"ajuste":{"efecto":"inventado","color":[1,2,3],"brillo":50,"velocidad":50}}]}"#).is_err());
    }

    const LISTADO: &str = "0: Logitech G502 X PLUS\n  Type: Mouse\n  Modes: [Direct] Static Breathing Spectrum Cycle\n  Zones:\n    Zone 0: Logo\n    Zone 1: Strip\n1: Gigabyte RGB Fusion 2.0\n  Type: Motherboard\n  Modes: [Direct] Static\n  Zones:\n    Zone 0: LED Strip\n";

    #[test]
    fn listado_openrgb_se_analiza_sin_inventar() {
        let vistos = analizar_listado(LISTADO);
        assert_eq!(vistos.len(), 2);
        assert_eq!(vistos[0].nombre, "Logitech G502 X PLUS");
        assert!(vistos[0].modos.iter().any(|m| m == "Breathing"));
        assert!(vistos[0].modos.iter().any(|m| m == "Spectrum Cycle"));
        assert_eq!(vistos[0].zonas, vec!["Logo", "Strip"]);
        assert!(buscar(Dispositivo::Raton, &vistos).is_some());
        assert!(buscar(Dispositivo::Placa, &vistos).is_some());
        assert!(buscar(Dispositivo::Teclado, &vistos).is_none());
        assert!(analizar_listado("sin dispositivos").is_empty());
    }

    #[test]
    fn modo_solo_entre_los_declarados() {
        let modos = vec!["Direct".to_string(), "Static".to_string()];
        assert_eq!(elegir_modo(Efecto::Fijo, &modos).as_deref(), Some("Static"));
        assert_eq!(elegir_modo(Efecto::Respiracion, &modos), None);
        assert_eq!(elegir_modo(Efecto::Fijo, &[]), None);
    }

    #[test]
    fn argumentos_son_fijos_y_completos() {
        let ajuste = Ajuste { efecto: Efecto::Respiracion, color: [255, 0, 0], brillo: 80, velocidad: 30 };
        let args = argumentos_aplicar(2, "Breathing", &ajuste);
        assert_eq!(
            args,
            vec!["--device", "2", "--mode", "Breathing", "--color", "CC0000", "--brightness", "80", "--speed", "30"]
        );
        let fijo = argumentos_aplicar(0, "Static", &Ajuste::default());
        assert!(!fijo.iter().any(|a| a == "--speed"));
    }

    #[test]
    fn placa_rechaza_efectos_que_el_helper_no_admite() {
        // No debe ejecutar nada: el error llega antes de tocar el helper.
        let ajuste = Ajuste { efecto: Efecto::Ola, ..Ajuste::default() };
        let err = aplicar(Dispositivo::Placa, &ajuste).unwrap_err();
        assert!(err.contains("Sin verificar"));
        assert!(err.contains("no se ha enviado"));
    }
}
