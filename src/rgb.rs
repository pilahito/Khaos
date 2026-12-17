use std::process::{Command, Stdio};

const HELPER: &str = "/mnt/velocidad/Apps/KHOS-Rust/rgb/control-torre";

fn hex(color: [u8; 3]) -> String {
    format!("{:02X}{:02X}{:02X}",color[0],color[1],color[2])
}

fn call(args: &[&str]) -> Result<String, String> {
    let output=Command::new("/usr/bin/timeout").arg("42s").arg(HELPER).args(args)
        .stdin(Stdio::null()).output().map_err(|_|"No se pudo abrir OpenRGB en su entorno aislado.".to_owned())?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned());
    }
    let err=String::from_utf8_lossy(&output.stderr);
    let status=err.lines().rev().find(|line|!line.trim().is_empty())
        .unwrap_or("OpenRGB no respondió.");
    Err(status.chars().take(180).collect())
}

pub fn detect() -> Result<String,String> { call(&["detectar"]) }
pub fn apply(color: [u8; 3]) -> Result<String,String> { call(&["color",&hex(color)]) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn color_format_is_fixed() {
        assert_eq!(hex([0,139,255]),"008BFF");
        assert_eq!(hex([1,0,8]),"010008");
    }
}
