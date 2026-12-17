use crate::charge::{self, Reading};
use serde_json::Value;
use std::process::Command;

#[derive(Default, Debug)]
pub struct Devices {
    pub headset: Option<u64>,
    pub headset_online: bool,
    pub mouse: Option<u64>,
    pub mouse_online: bool,
    pub dpi: Option<u32>,
    pub rate: Option<String>,
    pub headset_charge: Reading,
    pub mouse_charge: Reading,
    pub powerplay_usb: bool,
}

const MOUSE: &str = "G502 X PLUS";
const HEADSET: &str = "046d:0afe";
const TOOLS: [&str; 6] = ["solaar", "headsetcontrol", "libratbag", "piper", "fwupd", "openrgb"];

fn exec(seconds: &str, program: &str, args: &[&str]) -> Result<(i32, String), String> {
    let output = Command::new("/usr/bin/timeout")
        .args([seconds, program])
        .args(args)
        .output()
        .map_err(|_| "No se pudo ejecutar la herramienta local.".to_owned())?;
    if output.status.code() == Some(124) {
        return Err("La herramienta local no respondió.".to_owned());
    }
    Ok((
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
    ))
}

fn headset(args: &[&str]) -> Option<Value> {
    let mut p = vec!["-d", HEADSET];
    p.extend_from_slice(args);
    p.extend_from_slice(&["-o", "json"]);
    let (_, out) = exec("8s", "/usr/bin/headsetcontrol", &p).ok()?;
    let json: Value = serde_json::from_str(&out).ok()?;
    json.get("devices")?.get(0).cloned()
}

fn dpi_read() -> Option<u32> {
    let (rc, out) = exec("8s", "/usr/bin/solaar", &["config", MOUSE, "dpi"]).ok()?;
    if rc != 0 {
        return None;
    }
    out.lines()
        .filter_map(|line| line.trim().strip_prefix("dpi = "))
        .find_map(|s| s.trim().parse().ok())
}

pub fn fast_charge() -> (Option<Reading>,Option<Reading>,bool) {
    (headset(&["-b"]).as_ref().map(charge::headset),
     charge::g502_kernel(std::path::Path::new("/sys/class/power_supply")),
     charge::powerplay(std::path::Path::new("/sys/bus/usb/devices")))
}

pub fn devices() -> Devices {
    let mut info = Devices::default();
    let (h,k,powerplay) = fast_charge();
    info.powerplay_usb = powerplay;
    if let Some(h) = h {
        info.headset_online = true;
        info.headset = h.level;
        info.headset_charge = h;
    }
    let mut s = None;
    let wait = if k.is_some() { "3s" } else { "8s" };
    if let Ok((0, out)) = exec(wait, "/usr/bin/solaar", &["show", MOUSE]) {
        info.mouse_online = out.contains(MOUSE);
        s = charge::solaar(&out);
        info.rate = out.lines()
            .filter_map(|line| line.trim().strip_prefix("Report Rate"))
            .filter_map(|line| line.trim().strip_prefix(':'))
            .map(|s| s.trim().to_owned())
            .next();
        info.dpi = dpi_read();
    }
    if let Some(m) = charge::merge(k,s) {
        info.mouse_online = true;
        info.mouse = m.level;
        info.mouse_charge = m;
    }
    info
}

pub fn valid_dpi(value: u32) -> bool {
    (100..=25600).contains(&value) && value % 50 == 0
}

pub fn set_dpi(value: u32) -> Result<String, String> {
    if !valid_dpi(value) {
        return Err("PPP entre 100 y 25 600, en intervalos de 50.".into());
    }
    let (rc, _) = exec(
        "8s",
        "/usr/bin/solaar",
        &["config", MOUSE, "dpi", &value.to_string()],
    )?;
    if rc != 0 || dpi_read() != Some(value) {
        return Err("El ratón no confirmó el ajuste. KHOS conserva el perfil interno.".into());
    }
    Ok(format!("Ratón: {value} PPP confirmados."))
}

pub fn set_headset(sidetone: Option<u8>, lights: Option<bool>) -> Result<String, String> {
    let (flag, value) = match (sidetone, lights) {
        (Some(n), None) if n <= 128 => ("-s", n),
        (None, Some(n)) => ("-l", u8::from(n)),
        _ => return Err("Ajuste no válido.".into()),
    };
    match headset(&[flag, &value.to_string()])
        .and_then(|v| v.get("status").and_then(Value::as_str).map(str::to_owned))
    {
        Some(s) if s == "success" => Ok("HeadsetControl confirmó el envío al G733.".into()),
        _ => Err("El G733 no aceptó el ajuste o no está conectado.".into()),
    }
}

fn filtered(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| {
            l.split_whitespace()
                .next()
                .is_some_and(|p| TOOLS.contains(&p))
        })
        .map(str::to_owned)
        .collect()
}

pub fn packages() -> Vec<String> {
    exec("5s", "/usr/bin/pacman", &["-Q"])
        .map(|(_, x)| filtered(&x))
        .unwrap_or_default()
}

pub fn updates() -> Result<Vec<String>, String> {
    match exec("75s", "/usr/bin/checkupdates", &["--nocolor"])? {
        (0 | 2, out) => Ok(filtered(&out)),
        _ => Err("No se pudo consultar el repositorio de CachyOS.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dpi_requires_supported_steps() {
        for n in [0, 149, 25650] {
            assert!(!valid_dpi(n));
        }
        for n in [100, 800, 25600] {
            assert!(valid_dpi(n));
        }
        assert!(set_dpi(801).is_err());
    }
    #[test]
    fn filters_updates() {
        assert_eq!(
            filtered("linux 1 -> 2\nsolaar 1 -> 2\nheadsetcontrol 2 -> 3"),
            vec!["solaar 1 -> 2", "headsetcontrol 2 -> 3"]
        );
        assert!(set_headset(Some(129), None).is_err());
        assert!(set_headset(Some(0), Some(true)).is_err());
    }
}
