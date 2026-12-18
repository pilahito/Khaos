//! Avisos sonoros de batería mejorados.
//!
//! - El aviso dice el porcentaje real leído («Batería de los G733: 37 %»),
//!   nunca un porcentaje inventado: sin lectura, dice «Sin lectura».
//! - Umbrales configurables de batería baja y crítica, aviso al completar
//!   la carga, volumen configurable y enfriamiento con histéresis para no
//!   repetir el mismo aviso en bucle.
//! - Voz en español con la mejor vía disponible: `espeak-ng -v es` si está
//!   instalado (dice el porcentaje exacto); si no, los WAV en español que
//!   ya traía Khaos, reproducidos con `pw-play` al volumen elegido.
//!
//! Los ajustes se guardan en `~/.config/khos-rust/bateria.json`.

use crate::charge::{Reading, State};
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const DIR_INSTALACION: &str = "/mnt/velocidad/Apps/KHOS-Rust/assets";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ajustes {
    pub umbral_baja: u8,
    pub umbral_critica: u8,
    pub volumen: u8,
    pub avisar_carga_completa: bool,
    pub enfriamiento_min: u64,
    pub voz_sintetizada: bool,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            umbral_baja: 20,
            umbral_critica: 10,
            volumen: 35,
            avisar_carga_completa: true,
            enfriamiento_min: 30,
            voz_sintetizada: true,
        }
    }
}

impl Ajustes {
    pub fn validar(&self) -> Result<(), String> {
        if self.umbral_critica >= self.umbral_baja || self.umbral_baja > 90 {
            return Err("El umbral crítico debe ser menor que el de batería baja (máx. 90 %).".into());
        }
        if self.volumen > 100 {
            return Err("El volumen debe estar entre 0 y 100.".into());
        }
        if self.enfriamiento_min > 24 * 60 {
            return Err("El enfriamiento máximo es de 24 horas.".into());
        }
        Ok(())
    }

    fn codificar(&self) -> String {
        json!({
            "umbral_baja": self.umbral_baja,
            "umbral_critica": self.umbral_critica,
            "volumen": self.volumen,
            "avisar_carga_completa": self.avisar_carga_completa,
            "enfriamiento_min": self.enfriamiento_min,
            "voz_sintetizada": self.voz_sintetizada,
        })
        .to_string()
    }

    fn decodificar(s: &str) -> Result<Self, String> {
        if s.len() > 8192 {
            return Err("El archivo de ajustes de batería es demasiado grande".into());
        }
        let v: Value = serde_json::from_str(s)
            .map_err(|_| "El archivo de ajustes de batería no es un JSON válido".to_string())?;
        let defecto = Self::default();
        let numero = |clave: &str, actual: u64| -> Result<u64, String> {
            match v.get(clave) {
                None => Ok(actual),
                Some(n) => n.as_u64().ok_or_else(|| format!("Valor no válido: {clave}")),
            }
        };
        let ajustes = Self {
            umbral_baja: u8::try_from(numero("umbral_baja", u64::from(defecto.umbral_baja))?)
                .map_err(|_| "Umbral de batería baja no válido")?,
            umbral_critica: u8::try_from(numero("umbral_critica", u64::from(defecto.umbral_critica))?)
                .map_err(|_| "Umbral crítico no válido")?,
            volumen: u8::try_from(numero("volumen", u64::from(defecto.volumen))?)
                .map_err(|_| "Volumen no válido")?,
            avisar_carga_completa: v
                .get("avisar_carga_completa")
                .and_then(Value::as_bool)
                .unwrap_or(defecto.avisar_carga_completa),
            enfriamiento_min: numero("enfriamiento_min", defecto.enfriamiento_min)?,
            voz_sintetizada: v
                .get("voz_sintetizada")
                .and_then(Value::as_bool)
                .unwrap_or(defecto.voz_sintetizada),
        };
        ajustes.validar()?;
        Ok(ajustes)
    }
}

fn ruta() -> io::Result<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|p| Path::new(p).is_absolute())
                .map(|p| Path::new(&p).join(".config"))
        })
        .ok_or_else(|| io::Error::other("No se encontró la carpeta de configuración"))?;
    Ok(base.join("khos-rust/bateria.json"))
}

pub fn cargar_ajustes() -> Result<Ajustes, String> {
    let path = ruta().map_err(|e| e.to_string())?;
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() && meta.len() <= 8192 => (),
        Ok(_) => return Err("KHOS no abre enlaces ni archivos de batería demasiado grandes".into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Ajustes::default()),
        Err(e) => return Err(e.to_string()),
    }
    Ajustes::decodificar(&fs::read_to_string(path).map_err(|e| e.to_string())?)
}

pub fn guardar_ajustes(ajustes: &Ajustes) -> Result<(), String> {
    ajustes.validar()?;
    let encoded = ajustes.codificar();
    Ajustes::decodificar(&encoded)?;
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
    let stage = parent.join(format!(".bateria-{}.tmp", std::process::id()));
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Aviso {
    Critica,
    Baja,
    Normal,
    Cargando,
    Completa,
    SinLectura,
}

impl Aviso {
    fn clip(self) -> &'static str {
        match self {
            Self::Critica | Self::Baja => "bateria-baja.wav",
            Self::Cargando | Self::Completa => "bateria-cargando.wav",
            Self::Normal => "bateria-normal.wav",
            Self::SinLectura => "bateria-sin-lectura.wav",
        }
    }
}

pub fn clasificar(reading: Reading, ajustes: &Ajustes) -> Aviso {
    let Some(nivel) = reading.level.filter(|n| *n <= 100) else {
        return Aviso::SinLectura;
    };
    if reading.state == State::Full || (nivel == 100 && reading.state == State::Charging) {
        return Aviso::Completa;
    }
    if reading.state == State::Charging {
        return Aviso::Cargando;
    }
    if nivel <= u64::from(ajustes.umbral_critica) {
        Aviso::Critica
    } else if nivel <= u64::from(ajustes.umbral_baja) {
        Aviso::Baja
    } else {
        Aviso::Normal
    }
}

pub fn mensaje(nombre: &str, reading: Reading, ajustes: &Ajustes) -> String {
    let aviso = clasificar(reading, ajustes);
    let nivel = reading.level.filter(|n| *n <= 100);
    let plantilla = match (aviso, nivel) {
        (Aviso::SinLectura, _) | (_, None) => crate::idiomas::t("bat_sin_lectura"),
        (Aviso::Critica, Some(_)) => crate::idiomas::t("bat_critica"),
        (Aviso::Baja, Some(_)) => crate::idiomas::t("bat_baja"),
        (Aviso::Cargando, Some(_)) if reading.eta_minutes.is_some() => {
            crate::idiomas::t("bat_cargando_eta")
        }
        (Aviso::Cargando, Some(_)) => crate::idiomas::t("bat_cargando"),
        (Aviso::Completa, Some(_)) => crate::idiomas::t("bat_completa"),
        (Aviso::Normal, Some(_)) => crate::idiomas::t("bat_normal"),
    };
    let base = plantilla
        .replace("{nombre}", nombre)
        .replace("{n}", &nivel.map(|n| n.to_string()).unwrap_or_default())
        .replace(
            "{min}",
            &reading
                .eta_minutes
                .map(|m| m.to_string())
                .unwrap_or_default(),
        );
    if reading.state == State::Conflict {
        format!("{base} {}", crate::idiomas::t("bat_conflicto"))
    } else {
        base
    }
}

/// Vigilante de avisos automáticos con histéresis y enfriamiento.
#[derive(Clone, Debug, Default)]
pub struct Vigilante {
    avisado_baja: bool,
    avisado_critica: bool,
    avisado_completa: bool,
    ultimo: Option<(Aviso, u64)>,
}

impl Vigilante {
    pub fn new() -> Self {
        Self::default()
    }

    fn enfriado(&self, aviso: Aviso, ajustes: &Ajustes, ahora_secs: u64) -> bool {
        match self.ultimo {
            Some((ultimo_aviso, cuando)) if ultimo_aviso == aviso => {
                ahora_secs.saturating_sub(cuando) >= ajustes.enfriamiento_min * 60
            }
            _ => true,
        }
    }

    pub fn debe_avisar(
        &mut self,
        reading: Reading,
        ajustes: &Ajustes,
        ahora_secs: u64,
    ) -> Option<Aviso> {
        let aviso = clasificar(reading, ajustes);
        let nivel = reading.level.filter(|n| *n <= 100);
        if reading.state == State::Charging
            || nivel.is_some_and(|n| n > u64::from(ajustes.umbral_baja) + 5)
        {
            self.avisado_baja = false;
            self.avisado_critica = false;
        }
        if reading.state == State::Discharging && nivel.is_some_and(|n| n < 95) {
            self.avisado_completa = false;
        }
        let toca = match aviso {
            Aviso::Critica if !self.avisado_critica => Some(Aviso::Critica),
            Aviso::Baja if !self.avisado_baja => Some(Aviso::Baja),
            Aviso::Completa if ajustes.avisar_carga_completa && !self.avisado_completa => {
                Some(Aviso::Completa)
            }
            _ => None,
        }?;
        if !self.enfriado(toca, ajustes, ahora_secs) {
            return None;
        }
        match toca {
            Aviso::Critica => {
                self.avisado_critica = true;
                self.avisado_baja = true;
            }
            Aviso::Baja => self.avisado_baja = true,
            Aviso::Completa => self.avisado_completa = true,
            _ => {}
        }
        self.ultimo = Some((toca, ahora_secs));
        Some(toca)
    }
}

fn buscar_clip(nombre: &str) -> PathBuf {
    let mut candidatos: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidatos.push(dir.join("assets").join(nombre));
            if let Some(padre) = dir.parent() {
                candidatos.push(padre.join("assets").join(nombre));
            }
        }
    }
    candidatos.push(Path::new(DIR_INSTALACION).join(nombre));
    candidatos.push(Path::new("assets").join(nombre));
    candidatos
        .into_iter()
        .find(|p| p.is_file())
        .unwrap_or_else(|| Path::new(DIR_INSTALACION).join(nombre))
}

fn hablar_espeak(texto: &str, volumen: u8) -> Result<(), String> {
    let amplitud = (u32::from(volumen) * 2).min(200).to_string();
    let status = Command::new("/usr/bin/timeout")
        .args(["15s", "/usr/bin/espeak-ng", "-v", crate::idiomas::actual().voz_espeak(), "-s", "160", "-a", &amplitud, "--", texto])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|_| "espeak-ng no se pudo iniciar".to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("espeak-ng no pudo reproducir el aviso".into())
    }
}

fn reproducir_clip(aviso: Aviso, volumen: u8) -> Result<(), String> {
    let clip = buscar_clip(aviso.clip());
    let volumen = format!("{:.2}", f32::from(volumen) / 100.0);
    let status = Command::new("/usr/bin/timeout")
        .args(["10s", "/usr/bin/pw-play", "--volume", &volumen])
        .arg(&clip)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|_| "pw-play no se pudo iniciar".to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("El aviso sonoro no pudo reproducirse".into())
    }
}

pub fn anunciar(nombre: &str, reading: Reading, ajustes: &Ajustes) -> Result<String, String> {
    ajustes.validar()?;
    let texto = mensaje(nombre, reading, ajustes);
    if ajustes.voz_sintetizada && Path::new("/usr/bin/espeak-ng").is_file() {
        if hablar_espeak(&texto, ajustes.volumen).is_ok() {
            return Ok(format!("{texto} (voz espeak-ng)"));
        }
    }
    let aviso = clasificar(reading, ajustes);
    reproducir_clip(aviso, ajustes.volumen)
        .map(|()| format!("{texto} (aviso WAV)"))
        .map_err(|e| format!("{texto} {e}."))
}


#[cfg(test)]
mod tests {
    use super::*;

    fn lectura(nivel: Option<u64>, state: State) -> Reading {
        Reading { level: nivel, state, eta_minutes: None, source: "prueba" }
    }

    #[test]
    fn umbrales_configurables_y_sin_lectura() {
        let ajustes = Ajustes { umbral_baja: 30, umbral_critica: 15, ..Ajustes::default() };
        assert_eq!(clasificar(lectura(Some(15), State::Discharging), &ajustes), Aviso::Critica);
        assert_eq!(clasificar(lectura(Some(30), State::Discharging), &ajustes), Aviso::Baja);
        assert_eq!(clasificar(lectura(Some(31), State::Discharging), &ajustes), Aviso::Normal);
        assert_eq!(clasificar(lectura(Some(8), State::Charging), &ajustes), Aviso::Cargando);
        assert_eq!(clasificar(lectura(Some(100), State::Full), &ajustes), Aviso::Completa);
        assert_eq!(clasificar(lectura(None, State::Unknown), &ajustes), Aviso::SinLectura);
        assert_eq!(clasificar(lectura(Some(101), State::Discharging), &ajustes), Aviso::SinLectura);
        assert!(Ajustes { umbral_baja: 10, umbral_critica: 10, ..ajustes }.validar().is_err());
    }

    #[test]
    fn mensaje_dice_el_porcentaje_real_o_sin_lectura() {
        let ajustes = Ajustes::default();
        assert!(mensaje("los G733", lectura(Some(37), State::Discharging), &ajustes).contains("37 %"));
        let sin = mensaje("los G733", lectura(None, State::Unknown), &ajustes);
        assert!(sin.contains("Sin lectura"));
        assert!(!sin.contains('%'));
        let cargando = Reading { eta_minutes: Some(45), ..lectura(Some(62), State::Charging) };
        assert!(mensaje("los G733", cargando, &ajustes).contains("45 minutos"));
    }

    #[test]
    fn histeresis_no_repite_el_aviso_en_bucle() {
        let ajustes = Ajustes::default();
        let mut v = Vigilante::new();
        assert_eq!(v.debe_avisar(lectura(Some(18), State::Discharging), &ajustes, 0), Some(Aviso::Baja));
        assert_eq!(v.debe_avisar(lectura(Some(17), State::Discharging), &ajustes, 60), None);
        assert_eq!(v.debe_avisar(lectura(Some(9), State::Discharging), &ajustes, 120), Some(Aviso::Critica));
        assert_eq!(v.debe_avisar(lectura(Some(8), State::Discharging), &ajustes, 180), None);
        assert_eq!(v.debe_avisar(lectura(Some(50), State::Charging), &ajustes, 240), None);
        let despues = 240 + ajustes.enfriamiento_min * 60 + 1;
        assert_eq!(v.debe_avisar(lectura(Some(19), State::Discharging), &ajustes, despues), Some(Aviso::Baja));
    }

    #[test]
    fn enfriamiento_y_carga_completa_una_vez() {
        let ajustes = Ajustes { enfriamiento_min: 30, ..Ajustes::default() };
        let mut v = Vigilante::new();
        assert_eq!(v.debe_avisar(lectura(Some(100), State::Full), &ajustes, 0), Some(Aviso::Completa));
        assert_eq!(v.debe_avisar(lectura(Some(100), State::Full), &ajustes, 60), None);
        let sin = Ajustes { avisar_carga_completa: false, ..ajustes };
        let mut v2 = Vigilante::new();
        assert_eq!(v2.debe_avisar(lectura(Some(100), State::Full), &sin, 0), None);
        let mut v3 = Vigilante::new();
        assert_eq!(v3.debe_avisar(lectura(Some(18), State::Discharging), &ajustes, 0), Some(Aviso::Baja));
        assert_eq!(v3.debe_avisar(lectura(Some(60), State::Charging), &ajustes, 10), None);
        assert_eq!(v3.debe_avisar(lectura(Some(18), State::Discharging), &ajustes, 20), None);
    }

    #[test]
    fn ajustes_round_trip() {
        let ajustes = Ajustes { umbral_baja: 25, umbral_critica: 12, volumen: 60, ..Ajustes::default() };
        assert_eq!(Ajustes::decodificar(&ajustes.codificar()).unwrap(), ajustes);
        assert!(Ajustes::decodificar(r#"{"umbral_baja":5,"umbral_critica":9}"#).is_err());
        let parcial = Ajustes::decodificar(r#"{"volumen":50}"#).unwrap();
        assert_eq!(parcial.volumen, 50);
        assert_eq!(parcial.umbral_baja, 20);
    }

    #[test]
    fn clips_wav_existen_y_son_wave() {
        for aviso in [Aviso::Baja, Aviso::Cargando, Aviso::Normal, Aviso::SinLectura] {
            let bytes = match aviso.clip() {
                "bateria-baja.wav" => include_bytes!("../assets/bateria-baja.wav").as_slice(),
                "bateria-cargando.wav" => include_bytes!("../assets/bateria-cargando.wav").as_slice(),
                "bateria-normal.wav" => include_bytes!("../assets/bateria-normal.wav").as_slice(),
                _ => include_bytes!("../assets/bateria-sin-lectura.wav").as_slice(),
            };
            assert!(bytes.len() > 32000);
            assert_eq!(&bytes[..4], b"RIFF");
            assert_eq!(&bytes[8..12], b"WAVE");
        }
    }
}
