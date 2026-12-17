use serde_json::Value;
use std::{fs, path::Path};

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub enum State { #[default] Unknown, Charging, Discharging, Full, Idle, Conflict }
impl State {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unknown => "Carga no informada",
            Self::Charging => "Cargando",
            Self::Discharging => "Descargando",
            Self::Full => "Carga completa",
            Self::Idle => "Sin cargar",
            Self::Conflict => "Lecturas de carga distintas",
        }
    }
}
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct Reading {
    pub level: Option<u64>,
    pub state: State,
    pub eta_minutes: Option<u64>,
    pub source: &'static str,
}

pub fn headset(raw: &Value) -> Reading {
    let code = raw.pointer("/battery/status").and_then(Value::as_str);
    let state = match code {
        Some("BATTERY_CHARGING") => State::Charging,
        Some("BATTERY_DISCHARGING") => State::Discharging,
        Some("BATTERY_FULL") => State::Full,
        _ => State::Unknown,
    };
    let valid = !matches!(code, Some("BATTERY_ERROR" | "BATTERY_TIMEOUT" | "BATTERY_UNAVAILABLE"));
    Reading {
        state,
        level: valid.then(||raw.pointer("/battery/level").and_then(Value::as_u64).filter(|n| *n <= 100)).flatten(),
        eta_minutes: (state == State::Charging).then(||raw.pointer("/battery/time_to_full_min").and_then(Value::as_u64).filter(|n| (1..=1440).contains(n))).flatten(),
        source: "HeadsetControl",
    }
}

pub fn solaar(out: &str) -> Option<Reading> {
    out.lines().filter_map(|line|line.trim().strip_prefix("Battery:")).find_map(|data| {
        let level = data.split_once('%').and_then(|(v,_)| v.trim().parse::<u64>().ok()).filter(|n|*n<=100);
        let token = data.split(|ch: char| !ch.is_ascii_alphanumeric() && ch!='_' && ch!='.')
            .find_map(|t|t.strip_prefix("BatteryStatus.").map(|v|v.trim_end_matches(char::from(46))));
        let state = match token {
            Some("RECHARGING" | "SLOW_RECHARGE" | "ALMOST_FULL") => State::Charging,
            Some("DISCHARGING") => State::Discharging,
            Some("FULL") => State::Full,
            _ => State::Unknown,
        };
        (level.is_some() || state!=State::Unknown).then_some(Reading{level,state,source:"Solaar",eta_minutes:None})
    })
}

pub fn g502_kernel(dir: &Path) -> Option<Reading> {
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let base=entry.path();
        let fields=|name:&str|fs::read_to_string(base.join(name)).unwrap_or_default();
        if fields("model_name").trim()!="G502 X PLUS" || fields("manufacturer").trim()!="Logitech" ||
            fields("scope").trim()!="Device" || fields("type").trim()!="Battery" { continue; }
        let state=match fields("status").trim() {
            "Charging"=>State::Charging,
            "Discharging"=>State::Discharging,
            "Full"=>State::Full,
            "Not charging"=>State::Idle,
            _=>State::Unknown,
        };
        let level=fields("capacity").trim().parse::<u64>().ok().filter(|n|*n<=100);
        if level.is_some() || state!=State::Unknown {
            return Some(Reading{level,state,eta_minutes:None,source:"Linux HID++"});
        }
    }
    None
}

pub fn merge(kernel: Option<Reading>, solaar: Option<Reading>) -> Option<Reading> {
    match (kernel,solaar) {
        (Some(k),Some(s)) if k.state!=State::Unknown && s.state!=State::Unknown && k.state!=s.state=>{
            Some(Reading{state:State::Conflict,source:"Linux HID++ y Solaar",level:k.level.or(s.level),eta_minutes:None})
        }
        (Some(k),Some(s)) if k.state==State::Unknown && s.state!=State::Unknown=>Some(s),
        (Some(k),_)=>Some(k),(_,s)=>s,
    }
}

pub fn powerplay(dir: &Path) -> bool {
    fs::read_dir(dir).ok().is_some_and(|entries|entries.flatten().any(|e| {
        let item=e.path();
        fs::read_to_string(item.join("idVendor")).is_ok_and(|s|s.trim()=="046d") &&
            fs::read_to_string(item.join("product")).is_ok_and(|s|s.to_ascii_lowercase().contains("powerplay"))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn charge_only_from_explicit_headset_status() {
        let r=headset(&json!({"battery":{"status":"BATTERY_CHARGING","level":62,"time_to_full_min":45}}));
        assert_eq!((r.state,r.level,r.eta_minutes),(State::Charging,Some(62),Some(45)));
        assert_eq!(headset(&json!({"battery":{"status":"BATTERY_AVAILABLE","level":62}})).state,State::Unknown);
        assert!(headset(&json!({"battery":{"status":"BATTERY_TIMEOUT","level":62}})).level.is_none());
    }
    #[test]
    fn solaar_parser_keeps_state_and_flags_conflicts() {
        let a=solaar("     Battery: 84%, BatteryStatus.DISCHARGING.");
        let b=solaar("     Battery: 84%, BatteryStatus.RECHARGING.");
        assert_eq!(a.unwrap().state,State::Discharging);
        assert_eq!(b.unwrap().state,State::Charging);
        assert_eq!(merge(a,b).unwrap().state,State::Conflict);
        assert_eq!(solaar("Battery: 84%").unwrap().state,State::Unknown);
    }
    #[test]
    fn kernel_selects_only_exact_logitech_device_model() {
        let root=std::env::temp_dir().join(format!("khos-charge-{}",std::process::id()));
        let node=root.join("test");
        fs::create_dir_all(&node).unwrap();
        for (f,data) in [("model_name","G502 X PLUS\n"),("manufacturer","Logitech"),("scope","Device"),("type","Battery"),("status","Discharging"),("capacity","84")] {
            fs::write(node.join(f),data).unwrap();
        }
        assert_eq!(g502_kernel(&root).unwrap().state,State::Discharging);
        fs::write(node.join("manufacturer"),"Other").unwrap();
        assert!(g502_kernel(&root).is_none());
        fs::remove_dir_all(root).unwrap();
    }
}
