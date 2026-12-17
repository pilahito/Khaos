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
