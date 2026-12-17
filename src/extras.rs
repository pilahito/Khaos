use std::{fs,path::Path};

#[derive(Default, Debug)]
pub struct Extras { pub keyboard: bool, pub tower: bool, pub board: Option<String> }

fn ids(s: &str) -> Option<(u32,u32,&str)> {
    let mut id = s.lines().find_map(|l| l.strip_prefix("HID_ID="))?.split(':');
    let _bus = id.next()?;
    let vendor = u32::from_str_radix(id.next()?,16).ok()?;
    let product = u32::from_str_radix(id.next()?,16).ok()?;
    let name = s.lines().find_map(|l| l.strip_prefix("HID_NAME="))?;
    Some((vendor,product,name))
}

pub fn from_nodes(dir: &Path) -> Extras {
    let mut found = Extras::default();
    let Ok(items) = fs::read_dir(dir) else { return found; };
    for node in items.flatten() {
        let Ok(ev) = fs::read_to_string(node.path().join("device/uevent")) else { continue; };
        match ids(&ev) {
            Some((0x05ac,0x024f,name)) if name.contains("Newskill Serike V2") => found.keyboard = true,
            Some((0x048d,0x5702,_)) => found.tower = true,
            _ => {}
        }
    }
    found
}

pub fn read() -> Extras {
    let mut found = from_nodes(Path::new("/sys/class/hidraw"));
    found.board=fs::read_to_string("/sys/class/dmi/id/board_name").ok().map(|s|s.trim().into());
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_hid_signatures_only() {
        let root=std::env::temp_dir().join(format!("khos-inventory-{}",std::process::id()));
        for (i,name) in ["Apple Keyboard","BY Tech Newskill Serike V2","ITE Device"].iter().enumerate() {
            let dir=root.join(i.to_string()).join("device");
            fs::create_dir_all(&dir).unwrap();
            let id=if i<2 {"0003:000005AC:0000024F"} else {"0003:0000048D:00005702"};
            fs::write(dir.join("uevent"),format!("HID_ID={id}\nHID_NAME={name}\n")).unwrap();
            if i==0 { assert!(!from_nodes(&root).keyboard); }
        }
        let d=from_nodes(&root);
        assert!(d.keyboard && d.tower);
        fs::remove_dir_all(root).unwrap();
    }
}
