use eframe::egui;
pub const MOUSE: &[u8] = include_bytes!("../assets/g502-x-plus-negro.png");
pub const KEYBOARD: &[u8] = include_bytes!("../assets/serike-v2-negro.png");
pub const HEADSET: &[u8] = include_bytes!("../assets/g733-negro.png");

pub fn texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let pixels = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(name, pixels, egui::TextureOptions::LINEAR))
}

/// True si la imagen incrustada es el marcador neutro del repositorio
/// público (casi un solo color), no una foto real del dispositivo.
/// En ese caso la interfaz dibuja una silueta propia en su lugar.
pub fn es_marcador(bytes: &[u8]) -> bool {
    let Ok(img) = image::load_from_memory(bytes) else {
        return true;
    };
    let rgba = img.to_rgba8();
    let mut colores = std::collections::HashSet::new();
    for pixel in rgba.pixels().step_by(37) {
        colores.insert([pixel[0] / 16, pixel[1] / 16, pixel[2] / 16]);
        if colores.len() > 24 {
            return false;
        }
    }
    true
}
