use std::process::{Command, Stdio};

const LOW: &str = "/mnt/velocidad/Apps/KHOS-Rust/assets/bateria-baja.wav";
const OK: &str = "/mnt/velocidad/Apps/KHOS-Rust/assets/bateria-normal.wav";
const UNKNOWN: &str = "/mnt/velocidad/Apps/KHOS-Rust/assets/bateria-sin-lectura.wav";

fn status(level: Option<u64>) -> (&'static str, String) {
    match level {
        Some(n @ 0..=20) => (LOW, format!("Batería baja de los G733: {n} %.")),
        Some(n @ 21..=100) => (OK, format!("Batería de los G733: {n} %.")),
        _ => (UNKNOWN, "No se pudo leer la batería de los auriculares.".into()),
    }
}

pub fn announce(reading: crate::charge::Reading) -> Result<String, String> {
    let (clip, label) = if reading.state == crate::charge::State::Charging {
        ("/mnt/velocidad/Apps/KHOS-Rust/assets/bateria-cargando.wav",
         reading.level.map(|n|format!("G733 cargando: {n} %.")).unwrap_or_else(||"Los G733 están cargando.".into()))
    } else { status(reading.level) };
    let status = Command::new("/usr/bin/timeout")
        .args(["10s", "/usr/bin/pw-play", "--volume", "0.35", clip])
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status()
        .map_err(|_| format!("{label} No se pudo iniciar el aviso sonoro."))?;
    if status.success() {
        Ok(label)
    } else {
        Err(format!("{label} El aviso sonoro no pudo reproducirse."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threshold_uses_low_clip_and_unknown_is_not_low() {
        assert_eq!(status(Some(20)).0, LOW);
        assert_eq!(status(Some(21)).0, OK);
        assert_eq!(status(None).0, UNKNOWN);
        assert_eq!(status(Some(101)).0, UNKNOWN);
    }
    #[test]
    fn offline_voice_clips_are_wave_files() {
        for wave in [
            include_bytes!("../assets/bateria-baja.wav").as_slice(),
            include_bytes!("../assets/bateria-cargando.wav").as_slice(),
            include_bytes!("../assets/bateria-normal.wav").as_slice(),
            include_bytes!("../assets/bateria-sin-lectura.wav").as_slice()
        ] {
            assert!(wave.len() > 32000);
            assert_eq!(&wave[..4], b"RIFF");
            assert_eq!(&wave[8..12], b"WAVE");
        }
    }
}
