//! Widgets e iconos «Vortex Glass» / «Khaos Forge» 0.6.4, según la
//! especificación del PDF de Gemini que envió David: tarjetas de
//! radio 16 con relleno alfa 230, brillo superior blanco alfa 26 y
//! borde de 1 px (acento al pasar el ratón); en Forge, bisel de 45°
//! con corte de 12 px y barra de acento superior centrada del 24 %
//! del ancho. Fondo con halos radiales de malla y siluetas neón de
//! contorno fino. El código del PDF era un mockup sin funcionalidad
//! (datos inventados): aquí solo se aplica su geometría y paleta
//! sobre la arquitectura real de Khaos.
use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use crate::theme;
use theme::EstiloTema;

pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}
fn perimetro(rect: Rect, radio: f32) -> Vec<Pos2> {
    let r = radio.min(rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
    let esquinas = [
        (Pos2::new(rect.max.x - r, rect.min.y + r), -std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.max.x - r, rect.max.y - r), 0.0),
        (Pos2::new(rect.min.x + r, rect.max.y - r), std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.min.x + r, rect.min.y + r), std::f32::consts::PI),
    ];
    let mut puntos = Vec::new();
    for (centro, inicio) in esquinas {
        for i in 0..=8 {
            let a = inicio + i as f32 / 8.0 * std::f32::consts::FRAC_PI_2;
            puntos.push(Pos2::new(centro.x + r * a.cos(), centro.y + r * a.sin()));
        }
    }
    puntos
}
/// Rellena un rectángulo redondeado con degradado horizontal suave.
pub fn degradado_entre(p: &egui::Painter, rect: Rect, radio: f32, c1: Color32, c2: Color32) {
    let per = perimetro(rect, radio);
    let mut malla = egui::epaint::Mesh::default();
    let color_en = |x: f32| theme::mezcla(c1, c2, ((x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0));
    malla.vertices.push(egui::epaint::Vertex { pos: rect.center(), uv: egui::epaint::WHITE_UV, color: color_en(rect.center().x) });
    for punto in &per {
        malla.vertices.push(egui::epaint::Vertex { pos: *punto, uv: egui::epaint::WHITE_UV, color: color_en(punto.x) });
    }
    for i in 0..per.len() {
        malla.indices.extend_from_slice(&[0, 1 + i as u32, 1 + ((i + 1) % per.len()) as u32]);
    }
    p.add(egui::Shape::Mesh(malla));
}
pub fn degradado(p: &egui::Painter, rect: Rect, radio: f32, alfa: u8) {
    degradado_entre(p, rect, radio, alpha(theme::accent2(), alfa), alpha(theme::accent(), alfa));
}
/// Puntos del bisel Forge: rectángulo con las esquinas cortadas a
/// 45° (corte de 12 px según la especificación 0.6.4).
fn perimetro_bisel(rect: Rect, corte: f32) -> Vec<Pos2> {
    let c = corte.min(rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
    vec![
        Pos2::new(rect.min.x + c, rect.min.y),
        Pos2::new(rect.max.x - c, rect.min.y),
        Pos2::new(rect.max.x, rect.min.y + c),
        Pos2::new(rect.max.x, rect.max.y - c),
        Pos2::new(rect.max.x - c, rect.max.y),
        Pos2::new(rect.min.x + c, rect.max.y),
        Pos2::new(rect.min.x, rect.max.y - c),
        Pos2::new(rect.min.x, rect.min.y + c),
    ]
}
fn malla_degradado(rect: Rect, puntos: &[Pos2], c1: Color32, c2: Color32) -> egui::Shape {
    let color_en = |x: f32| theme::mezcla(c1, c2, ((x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0));
    let mut malla = egui::epaint::Mesh::default();
    malla.vertices.push(egui::epaint::Vertex { pos: rect.center(), uv: egui::epaint::WHITE_UV, color: color_en(rect.center().x) });
    for punto in puntos {
        malla.vertices.push(egui::epaint::Vertex { pos: *punto, uv: egui::epaint::WHITE_UV, color: color_en(punto.x) });
    }
    for i in 0..puntos.len() {
        malla.indices.extend_from_slice(&[0, 1 + i as u32, 1 + ((i + 1) % puntos.len()) as u32]);
    }
    egui::Shape::Mesh(malla)
}
/// Superficie de tarjeta de la especificación 0.6.4 como formas, para
/// poder pintarla detrás de un Frame (ver tarjeta() en
/// vortex_paginas.rs): relleno de tarjeta alfa 230 hacia el interior
/// de tarjeta, borde de 1 px en color de borde (acento con hover) y
/// brillo superior blanco alfa 26 entre x+16 y x−16, y+1..y+2. En
/// Forge manda el bisel de 45° (corte 12 px) y la barra de acento
/// superior centrada del 24 % del ancho, en vez del radio.
pub fn fondo_tarjeta_formas(rect: Rect, radio: f32, hover: bool) -> Vec<egui::Shape> {
    let claro = theme::current().es_claro();
    let alfa = if claro { 245 } else { 230 };
    let c1 = alpha(theme::card(), alfa);
    let c2 = alpha(theme::mezcla(theme::card(), theme::card_inner(), 0.65), alfa);
    let borde = if hover { theme::accent() } else { theme::borde() };
    let mut formas = Vec::new();
    if theme::current().estilo == EstiloTema::Forge {
        let puntos = perimetro_bisel(rect, 12.0);
        formas.push(malla_degradado(rect, &puntos, c1, c2));
        let mut cerrados = puntos.clone();
        cerrados.push(puntos[0]);
        formas.push(egui::Shape::line(cerrados, Stroke::new(1.0_f32, borde)));
        // Barra de acento superior centrada, 24 % del ancho.
        let ancho_barra = rect.width() * 0.24;
        let barra = Rect::from_min_size(
            Pos2::new(rect.center().x - ancho_barra / 2.0, rect.min.y),
            Vec2::new(ancho_barra, 3.0));
        formas.push(egui::Shape::rect_filled(barra, 1.5, theme::accent()));
    } else {
        formas.push(malla_degradado(rect, &perimetro(rect, radio), c1, c2));
        formas.push(egui::Shape::rect_stroke(rect, radio, Stroke::new(1.0_f32, borde)));
    }
    // Brillo superior blanco alfa 26 (x+16..x−16, y+1..y+2).
    if rect.width() > 40.0 {
        let brillo = Rect::from_min_max(
            Pos2::new(rect.min.x + 16.0, rect.min.y + 1.0),
            Pos2::new(rect.max.x - 16.0, rect.min.y + 2.0));
        formas.push(egui::Shape::rect_filled(brillo, 0.5, alpha(Color32::WHITE, 26)));
    }
    formas
}
/// Fondo de tarjeta «cristal» de la especificación 0.6.4.
pub fn fondo_tarjeta(p: &egui::Painter, rect: Rect, radio: f32) {
    fondo_tarjeta_hover(p, rect, radio, false);
}
pub fn fondo_tarjeta_hover(p: &egui::Painter, rect: Rect, radio: f32, hover: bool) {
    for forma in fondo_tarjeta_formas(rect, radio, hover) {
        p.add(forma);
    }
}
/// Halo radial de malla: centro con alfa y borde transparente.
pub fn halo_malla(p: &egui::Painter, centro: Pos2, radio: f32, color: Color32, alfa: u8) {
    let segmentos = 40;
    let mut malla = egui::epaint::Mesh::default();
    malla.vertices.push(egui::epaint::Vertex {
        pos: centro, uv: egui::epaint::WHITE_UV, color: alpha(color, alfa) });
    for i in 0..segmentos {
        let a = i as f32 / segmentos as f32 * std::f32::consts::TAU;
        malla.vertices.push(egui::epaint::Vertex {
            pos: Pos2::new(centro.x + radio * a.cos(), centro.y + radio * a.sin()),
            uv: egui::epaint::WHITE_UV, color: alpha(color, 0) });
    }
    for i in 0..segmentos {
        malla.indices.extend_from_slice(&[0, 1 + i as u32, 1 + ((i + 1) % segmentos) as u32]);
    }
    p.add(egui::Shape::Mesh(malla));
}
/// Fondo global 0.6.4: color de fondo con el alfa pedido (la
/// cabecera es translúcida, alfa 150) y los halos radiales de malla
/// de la especificación — acento en (min.x+120, max.y−60), radio 420,
/// alfa 34; secundario en (max.x−160, min.y+80), radio 400, alfa 26 —
/// calculados sobre la pantalla completa y recortados al rectángulo
/// que se está pintando, para que cabecera, dock y contenido formen
/// un solo fondo continuo.
pub fn fondo_global(p: &egui::Painter, recorte: Rect, pantalla: Rect, alfa_fondo: u8) {
    p.rect_filled(recorte, 0.0, alpha(theme::bg(), alfa_fondo));
    halo_malla(p, Pos2::new(pantalla.min.x + 120.0, pantalla.max.y - 60.0), 420.0, theme::accent(), 34);
    halo_malla(p, Pos2::new(pantalla.max.x - 160.0, pantalla.min.y + 80.0), 400.0, theme::accent2(), 26);
}
/// Píldora central de sincronización: relleno de interior de tarjeta,
/// borde con degradado secundario→acento, texto a la izquierda y
/// barra arcoíris a la derecha (fracción del espectro, 0.72 inicial).
pub fn pildora_sync(p: &egui::Painter, rect: Rect, texto: &str, fraccion: f32) {
    p.rect_filled(rect, rect.height() / 2.0, alpha(theme::card_inner(), 230));
    borde_degradado(p, rect, rect.height() / 2.0, 1.4);
    p.text(Pos2::new(rect.min.x + 16.0, rect.center().y), egui::Align2::LEFT_CENTER,
        texto, FontId::proportional(13.5), theme::texto());
    let barra = Rect::from_min_max(
        Pos2::new(rect.max.x - 128.0, rect.center().y - 4.0),
        Pos2::new(rect.max.x - 16.0, rect.center().y + 4.0));
    barra_arcoiris(p, barra, fraccion);
}
/// Borde con degradado turquesa→violeta.
pub fn borde_degradado(p: &egui::Painter, rect: Rect, radio: f32, grosor: f32) {
    let per = perimetro(rect, radio);
    for par in per.windows(2) {
        let t = ((par[0].x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
        let color = theme::mezcla(theme::accent2(), theme::accent(), t);
        p.line_segment([par[0], par[1]], Stroke::new(grosor + 3.0, alpha(color, 34)));
        p.line_segment([par[0], par[1]], Stroke::new(grosor, color));
    }
    if let (Some(a), Some(b)) = (per.last(), per.first()) {
        p.line_segment([*a, *b], Stroke::new(grosor, theme::accent2()));
    }
}
pub fn boton_degradado(ui: &mut egui::Ui, label: &str, ancho: f32) -> bool {
    boton_degradado_alto(ui, label, ancho, 50.0, 11.0)
}
/// Botón degradado con alto y radio exactos (Catálogo: 220×42).
pub fn boton_degradado_alto(ui: &mut egui::Ui, label: &str, ancho: f32, alto: f32, radio: f32) -> bool {
    let (rect, hit) = ui.allocate_exact_size(Vec2::new(ancho, alto), Sense::click());
    let p = ui.painter_at(rect.expand(6.0));
    degradado(&p, rect.translate(Vec2::new(0.0, 5.0)), radio, 85);
    degradado(&p, rect, radio, if hit.hovered() { 255 } else { 238 });
    p.rect_stroke(rect, radio, Stroke::new(1.0_f32, alpha(Color32::WHITE, 75)));
    p.text(rect.center(), egui::Align2::CENTER_CENTER, label, FontId::proportional(16.0), Color32::WHITE);
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    hit.clicked()
}
pub fn boton_cristal(ui: &mut egui::Ui, label: &str, ancho: f32) -> bool {
    let (rect, hit) = ui.allocate_exact_size(Vec2::new(ancho, 50.0), Sense::click());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 11.0, alpha(theme::texto(), if hit.hovered() { 26 } else { 13 }));
    p.rect_stroke(rect, 11.0, Stroke::new(1.0_f32, alpha(theme::texto(), 50)));
    p.text(rect.center(), egui::Align2::CENTER_CENTER, label, FontId::proportional(14.0), theme::texto());
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    hit.clicked()
}
/// Pastilla seleccionable: degradada si está elegida, cristal si no.
pub fn pastilla_elegible(ui: &mut egui::Ui, label: &str, elegida: bool) -> bool {
    let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(15.5), Color32::WHITE);
    let (rect, hit) = ui.allocate_exact_size(Vec2::new(galley.size().x + 42.0, 38.0), Sense::click());
    let p = ui.painter_at(rect.expand(4.0));
    if elegida {
        degradado(&p, rect.translate(Vec2::new(0.0, 3.0)), 17.0, 75);
        degradado(&p, rect, 17.0, 245);
    } else {
        p.rect_filled(rect, 17.0, alpha(theme::texto(), if hit.hovered() { 30 } else { 16 }));
        p.rect_stroke(rect, 17.0, Stroke::new(1.0_f32, alpha(theme::texto(), 64)));
    }
    p.text(rect.center(), egui::Align2::CENTER_CENTER, label, FontId::proportional(15.5),
        if elegida { Color32::WHITE } else { theme::texto() });
    hit.clicked()
}
pub fn interruptor(ui: &mut egui::Ui, on: &mut bool) -> bool {
    let (rect, hit) = ui.allocate_exact_size(Vec2::new(66.0, 34.0), Sense::click());
    let p = ui.painter_at(rect.expand(4.0));
    if *on {
        degradado(&p, rect.translate(Vec2::new(0.0, 3.0)), 17.0, 90);
        degradado(&p, rect, 17.0, 255);
    } else {
        p.rect_filled(rect, 14.0, alpha(theme::texto(), 20));
        p.rect_stroke(rect, 14.0, Stroke::new(1.0_f32, alpha(theme::texto(), 42)));
    }
    let cx = if *on { rect.max.x - 18.0 } else { rect.min.x + 18.0 };
    p.circle_filled(Pos2::new(cx, rect.center().y), 13.0, Color32::WHITE);
    p.text(Pos2::new(if *on { rect.min.x + 18.0 } else { rect.max.x - 18.0 }, rect.center().y),
        egui::Align2::CENTER_CENTER, if *on { "ON" } else { "OFF" },
        FontId::proportional(9.5), if *on { Color32::WHITE } else { theme::muted() });
    if hit.clicked() { *on = !*on; true } else { false }
}
pub fn pastilla(ui: &mut egui::Ui, texto: &str, color: Color32) {
    let galley = ui.painter().layout_no_wrap(texto.to_string(), FontId::proportional(14.0), color);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(galley.size().x + 40.0, 32.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 13.0, alpha(color, 28));
    p.rect_stroke(rect, 13.0, Stroke::new(1.0_f32, alpha(color, 135)));
    p.circle_filled(Pos2::new(rect.min.x + 14.0, rect.center().y), 3.6, color);
    p.galley(Pos2::new(rect.min.x + 23.0, rect.center().y - galley.size().y / 2.0), galley, color);
}
pub fn chip(ui: &mut egui::Ui, texto: &str) {
    let galley = ui.painter().layout_no_wrap(texto.to_string(), FontId::proportional(14.5), theme::texto());
    let (rect, _) = ui.allocate_exact_size(Vec2::new(galley.size().x + 34.0, 36.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 14.5, alpha(theme::texto(), 18));
    p.rect_stroke(rect, 14.5, Stroke::new(1.0_f32, alpha(theme::texto(), 70)));
    p.galley(Pos2::new(rect.center().x - galley.size().x / 2.0, rect.center().y - galley.size().y / 2.0), galley, theme::texto());
}
/// Onda espectral suave sin rejilla, extremos desvanecidos.
pub fn onda(p: &egui::Painter, rect: Rect, tiempo: f64) {
    for (fase, amp, grosor) in [(0.0, 0.30, 3.0f32), (2.6, 0.16, 1.4)] {
        let puntos: Vec<Pos2> = (0..=90).map(|i| {
            let t = i as f32 / 90.0;
            let envolvente = (std::f32::consts::PI * t).sin().max(0.0).powf(0.6);
            let y = rect.center().y + (t * std::f32::consts::TAU * 1.35 + fase + tiempo as f32 * 0.6).sin() * rect.height() * amp * envolvente;
            Pos2::new(rect.min.x + rect.width() * t, y)
        }).collect();
        for par in puntos.windows(2) {
            let t = (par[0].x - rect.min.x) / rect.width().max(1.0);
            let color = theme::mezcla(theme::accent(), theme::accent2(), t);
            p.line_segment([par[0], par[1]], Stroke::new(grosor + 7.0, alpha(color, 30)));
            p.line_segment([par[0], par[1]], Stroke::new(grosor, color));
        }
    }
}

/// Deslizador degradado con mando, como los de Gemini. Valor 0..=1.
pub fn deslizador(ui: &mut egui::Ui, valor: &mut f32, ancho: f32) -> bool {
    let (rect, hit) = ui.allocate_exact_size(Vec2::new(ancho, 26.0), Sense::click_and_drag());
    let p = ui.painter_at(rect.expand(4.0));
    let pista = Rect::from_min_max(Pos2::new(rect.min.x + 10.0, rect.center().y - 3.0), Pos2::new(rect.max.x - 10.0, rect.center().y + 3.0));
    p.rect_filled(pista, 3.0, alpha(theme::texto(), 24));
    let lleno = Rect::from_min_max(pista.min, Pos2::new(pista.min.x + pista.width() * valor.clamp(0.0, 1.0), pista.max.y));
    if lleno.width() > 4.0 { degradado(&p, lleno, 3.0, 255); }
    let cx = pista.min.x + pista.width() * valor.clamp(0.0, 1.0);
    p.circle_filled(Pos2::new(cx, rect.center().y), 10.0, alpha(theme::accent2(), 55));
    p.circle_filled(Pos2::new(cx, rect.center().y), 8.0, theme::card());
    p.circle_stroke(Pos2::new(cx, rect.center().y), 8.0, Stroke::new(2.4_f32, theme::accent2()));
    if hit.dragged() || hit.clicked() {
        if let Some(pos) = hit.interact_pointer_pos() {
            let nuevo = ((pos.x - pista.min.x) / pista.width()).clamp(0.0, 1.0);
            if (nuevo - *valor).abs() > f32::EPSILON { *valor = nuevo; return true; }
        }
    }
    false
}
pub fn barra_arcoiris(p: &egui::Painter, rect: Rect, fraccion: f32) {
    let colores = [[239,68,68],[249,115,22],[234,179,8],[34,197,94],[6,182,212],[59,130,246],[168,85,247],[236,72,153]];
    for i in 0..56 {
        let t = i as f32 / 55.0;
        let pos = t * (colores.len() - 1) as f32;
        let a = colores[pos.floor() as usize];
        let b = colores[(pos.ceil() as usize).min(colores.len() - 1)];
        let color = theme::mezcla(Color32::from_rgb(a[0],a[1],a[2]), Color32::from_rgb(b[0],b[1],b[2]), pos.fract());
        p.circle_filled(Pos2::new(rect.min.x + rect.width() * t, rect.center().y), rect.height() / 2.0, color);
    }
    let cx = rect.min.x + rect.width() * fraccion.clamp(0.0, 1.0);
    p.circle_stroke(Pos2::new(cx, rect.center().y), rect.height() * 0.72, Stroke::new(2.4_f32, Color32::WHITE));
}
pub fn anillo_bateria(p: &egui::Painter, centro: Pos2, radio: f32, valor: Option<u64>, sin_lectura: &str) {
    p.circle_stroke(centro, radio, Stroke::new(3.4_f32, alpha(theme::muted(), 58)));
    match valor {
        Some(n) => {
            let color = if n <= 15 { theme::peligro() } else if n <= 35 { theme::advertencia() } else { theme::accent2() };
            for i in 0..56 {
                let t = i as f32 / 56.0;
                if t > n as f32 / 100.0 { break; }
                let a = -std::f32::consts::FRAC_PI_2 + t * std::f32::consts::TAU;
                p.circle_filled(Pos2::new(centro.x + radio * a.cos(), centro.y + radio * a.sin()), 2.2, color);
            }
            let bat = Rect::from_center_size(centro + Vec2::new(0.0, -8.0), Vec2::new(17.0, 9.5));
            p.rect_stroke(bat, 2.5, Stroke::new(1.5_f32, color));
            p.rect_filled(Rect::from_min_size(bat.min + Vec2::new(2.0, 2.0), Vec2::new(13.0 * n as f32 / 100.0, 5.5)), 1.5, color);
            p.text(centro + Vec2::new(0.0, 10.0), egui::Align2::CENTER_CENTER, format!("{n}%"), FontId::proportional(14.5), theme::texto());
        }
        None => { p.text(centro, egui::Align2::CENTER_CENTER, sin_lectura, FontId::proportional(10.0), theme::muted()); }
    }
}
fn hsv(h: f32, s: f32, v: f32) -> [u8; 3] {
    let c = v * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h * 6.0) as i32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    [((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8]
}
pub fn rueda_color(ui: &mut egui::Ui, color: &mut [u8; 3], radio: f32) -> bool {
    let (rect, hit) = ui.allocate_exact_size(Vec2::splat(radio * 2.0 + 16.0), Sense::click_and_drag());
    let p = ui.painter_at(rect);
    let centro = rect.center();
    for i in 0..160 {
        let t = i as f32 / 160.0;
        let c = hsv(t, 0.85, 1.0);
        let a = t * std::f32::consts::TAU;
        p.circle_filled(Pos2::new(centro.x + radio * a.cos(), centro.y + radio * a.sin()), radio * 0.17, Color32::from_rgb(c[0], c[1], c[2]));
    }
    let (r, g, b) = (color[0] as f32 / 255.0, color[1] as f32 / 255.0, color[2] as f32 / 255.0);
    let max = r.max(g).max(b); let min = r.min(g).min(b);
    let tono = if (max - min).abs() < 0.001 { 0.78 } else if max == r { (((g - b) / (max - min)) % 6.0) / 6.0 }
        else if max == g { ((b - r) / (max - min) + 2.0) / 6.0 } else { ((r - g) / (max - min) + 4.0) / 6.0 };
    let ang = tono.rem_euclid(1.0) * std::f32::consts::TAU;
    let mando = Pos2::new(centro.x + radio * ang.cos(), centro.y + radio * ang.sin());
    p.circle_filled(mando, 13.0, Color32::from_rgb(color[0], color[1], color[2]));
    p.circle_stroke(mando, 13.0, Stroke::new(2.6_f32, Color32::WHITE));
    if hit.dragged() || hit.clicked() {
        if let Some(pos) = hit.interact_pointer_pos() {
            let d = pos - centro;
            if d.length() > 8.0 {
                *color = hsv((d.y.atan2(d.x) / std::f32::consts::TAU).rem_euclid(1.0), 0.85, 1.0);
                return true;
            }
        }
    }
    false
}
/// Iconos de navegación de trazo fino, como los de Gemini.
pub fn icono_nav(p: &egui::Painter, rect: Rect, clave: &str, color: Color32) {
    // Resplandor neón suave detrás, como los iconos de Gemini.
    p.circle_filled(rect.center(), rect.width() * 0.42, alpha(color, 22));
    p.circle_filled(rect.center(), rect.width() * 0.30, alpha(color, 26));
    let c = rect.center(); let w = rect.width();
    let t = Stroke::new(1.9_f32, color);
    match clave {
        "dispositivos" => {
            let pantalla = Rect::from_center_size(c + Vec2::new(0.0, -w * 0.07), Vec2::new(w * 0.8, w * 0.56));
            p.rect_stroke(pantalla, 4.0, t);
            p.line_segment([Pos2::new(c.x, pantalla.max.y), Pos2::new(c.x, c.y + w * 0.32)], t);
            p.line_segment([Pos2::new(c.x - w * 0.2, c.y + w * 0.36), Pos2::new(c.x + w * 0.2, c.y + w * 0.36)], t);
        }
        "iluminacion" => {
            let centro = c + Vec2::new(0.0, -w * 0.1);
            p.circle_stroke(centro, w * 0.23, t);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::PI / 3.0 + 0.5;
                p.line_segment([Pos2::new(centro.x + w * 0.33 * a.cos(), centro.y + w * 0.33 * a.sin()),
                                Pos2::new(centro.x + w * 0.43 * a.cos(), centro.y + w * 0.43 * a.sin())], t);
            }
            p.line_segment([Pos2::new(c.x - w * 0.11, c.y + w * 0.28), Pos2::new(c.x + w * 0.11, c.y + w * 0.28)], t);
            p.line_segment([Pos2::new(c.x - w * 0.08, c.y + w * 0.38), Pos2::new(c.x + w * 0.08, c.y + w * 0.38)], t);
        }
        "macros" => {
            let caja = Rect::from_center_size(c, Vec2::new(w * 0.8, w * 0.68));
            p.rect_stroke(caja, 6.0, t);
            p.add(egui::Shape::line(vec![Pos2::new(c.x - w * 0.24, c.y - w * 0.14), Pos2::new(c.x - w * 0.05, c.y), Pos2::new(c.x - w * 0.24, c.y + w * 0.14)], t));
            p.line_segment([Pos2::new(c.x + w * 0.06, c.y + w * 0.16), Pos2::new(c.x + w * 0.26, c.y + w * 0.16)], t);
        }
        "catalogo" => {
            for (dx, dy) in [(-0.26,-0.26),(0.04,-0.26),(-0.26,0.04),(0.04,0.04)] {
                p.rect_stroke(Rect::from_min_size(Pos2::new(c.x + w * dx, c.y + w * dy), Vec2::splat(w * 0.22)), 4.0, t);
            }
        }
        "actualizaciones" => {
            for inicio in [0.5f32, 0.5 + std::f32::consts::PI] {
                let puntos: Vec<Pos2> = (0..=20).map(|i| {
                    let a = inicio + i as f32 / 20.0 * std::f32::consts::PI * 0.78;
                    Pos2::new(c.x + w * 0.32 * a.cos(), c.y + w * 0.32 * a.sin())
                }).collect();
                let punta = *puntos.last().unwrap();
                let dir = (punta - puntos[puntos.len() - 3]).normalized();
                let perp = Vec2::new(-dir.y, dir.x);
                p.add(egui::Shape::line(puntos, t));
                p.line_segment([punta, punta - dir * w * 0.16 + perp * w * 0.1], t);
                p.line_segment([punta, punta - dir * w * 0.16 - perp * w * 0.1], t);
            }
        }
        _ => {
            p.circle_stroke(c, w * 0.2, t);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::PI / 4.0;
                p.line_segment([Pos2::new(c.x + w * 0.28 * a.cos(), c.y + w * 0.28 * a.sin()),
                                Pos2::new(c.x + w * 0.4 * a.cos(), c.y + w * 0.4 * a.sin())], Stroke::new(2.6_f32, color));
            }
            p.circle_stroke(c, w * 0.09, t);
        }
    }
}
fn trazo_degradado(p: &egui::Painter, puntos: &[Pos2], grosor: f32, c1: Color32, c2: Color32, cerrar: bool) {
    let n = puntos.len();
    let tramos = if cerrar { n } else { n.saturating_sub(1) };
    for i in 0..tramos {
        let color = theme::mezcla(c1, c2, i as f32 / tramos.max(1) as f32);
        p.line_segment([puntos[i], puntos[(i + 1) % n]], Stroke::new(grosor + 16.0, alpha(color, 26)));
        p.line_segment([puntos[i], puntos[(i + 1) % n]], Stroke::new(grosor + 8.0, alpha(color, 48)));
        p.line_segment([puntos[i], puntos[(i + 1) % n]], Stroke::new(grosor, color));
    }
}
fn elipse(centro: Pos2, rx: f32, ry: f32) -> Vec<Pos2> {
    (0..=40).map(|i| { let a = i as f32 / 40.0 * std::f32::consts::TAU;
        Pos2::new(centro.x + rx * a.cos(), centro.y + ry * a.sin()) }).collect()
}
/// Siluetas con volumen como Gemini: relleno oscuro degradado,
/// contorno neón grueso y resplandor fuerte. Nada de trazo vacío.
fn relleno_poligono(p: &egui::Painter, puntos: &[Pos2], c1: Color32, c2: Color32) {
    if puntos.len() < 3 { return; }
    let centro = puntos.iter().fold(Pos2::ZERO, |a, q| Pos2::new(a.x + q.x, a.y + q.y));
    let centro = Pos2::new(centro.x / puntos.len() as f32, centro.y / puntos.len() as f32);
    let (minx, maxx) = puntos.iter().fold((f32::MAX, f32::MIN), |(a, b), q| (a.min(q.x), b.max(q.x)));
    let color_en = |x: f32| theme::mezcla(c1, c2, ((x - minx) / (maxx - minx).max(1.0)).clamp(0.0, 1.0));
    let mut malla = egui::epaint::Mesh::default();
    malla.vertices.push(egui::epaint::Vertex { pos: centro, uv: egui::epaint::WHITE_UV, color: color_en(centro.x) });
    for q in puntos {
        malla.vertices.push(egui::epaint::Vertex { pos: *q, uv: egui::epaint::WHITE_UV, color: color_en(q.x) });
    }
    for i in 0..puntos.len() {
        malla.indices.extend_from_slice(&[0, 1 + i as u32, 1 + ((i + 1) % puntos.len()) as u32]);
    }
    p.add(egui::Shape::Mesh(malla));
}
pub fn silueta(p: &egui::Painter, rect: Rect, tipo: &str) {
    let a = theme::icono(); let a2 = theme::icono2();
    let oscuro1 = alpha(theme::mezcla(theme::bg(), a, 0.10), 255);
    let oscuro2 = alpha(theme::mezcla(theme::bg(), a2, 0.08), 255);
    let c = rect.center(); let (w, h) = (rect.width(), rect.height());
    match tipo {
        "raton" => {
            // Perfil de ratón gaming: hombros arriba, cintura y base redonda.
            let perfil = [(0.0,-0.49),(0.16,-0.47),(0.27,-0.40),(0.31,-0.28),(0.30,-0.12),(0.27,0.02),(0.30,0.18),(0.33,0.32),(0.28,0.44),(0.16,0.49),(0.0,0.50)];
            let escala = w.min(h * 0.95);
            // Suavizado Catmull-Rom del perfil para que no se vean ángulos.
            let crudos: Vec<Pos2> = perfil.iter().map(|(x,y)| Pos2::new(c.x + x * escala, c.y + y * h))
                .chain(perfil.iter().rev().skip(1).map(|(x,y)| Pos2::new(c.x - x * escala, c.y + y * h))).collect();
            let mut puntos = Vec::new();
            for i in 0..crudos.len() {
                let p0 = crudos[(i + crudos.len() - 1) % crudos.len()];
                let p1 = crudos[i];
                let p2 = crudos[(i + 1) % crudos.len()];
                let p3 = crudos[(i + 2) % crudos.len()];
                for j in 0..6 {
                    let t = j as f32 / 6.0;
                    let f = |a: f32, b: f32, cc: f32, d: f32| 0.5 * ((2.0 * b) + (-a + cc) * t + (2.0 * a - 5.0 * b + 4.0 * cc - d) * t * t + (-a + 3.0 * b - 3.0 * cc + d) * t * t * t);
                    puntos.push(Pos2::new(f(p0.x, p1.x, p2.x, p3.x), f(p0.y, p1.y, p2.y, p3.y)));
                }
            }
            relleno_poligono(p, &puntos, oscuro1, oscuro2);
            // Brillo interior izquierdo (volumen).
            let brillo: Vec<Pos2> = puntos.iter().map(|q| Pos2::new(c.x + (q.x - c.x) * 0.72 - w * 0.03, c.y + (q.y - c.y) * 0.9)).collect();
            relleno_poligono(p, &brillo, alpha(a, 26), alpha(a2, 10));
            trazo_degradado(p, &puntos, 3.4, a, a2, true);
            // Botones: línea central y separación horizontal.
            p.line_segment([Pos2::new(c.x, c.y - h * 0.48), Pos2::new(c.x, c.y - h * 0.1)], Stroke::new(1.8_f32, alpha(theme::texto(), 95)));
            let sep: Vec<Pos2> = (0..=20).map(|i| {
                let t = i as f32 / 20.0;
                Pos2::new(c.x + (t - 0.5) * w.min(h * 0.95) * 0.52, c.y - h * 0.1 + (t - 0.5).abs() * h * 0.05)
            }).collect();
            trazo_degradado(p, &sep, 1.6, alpha(a, 170), alpha(a2, 170), false);
            // Rueda luminosa.
            let rueda = Rect::from_center_size(Pos2::new(c.x, c.y - h * 0.32), Vec2::new(11.0, h * 0.17));
            p.rect_filled(rueda, 5.5, alpha(a2, 70));
            p.rect_stroke(rueda, 5.5, Stroke::new(2.2_f32, a2));
            p.line_segment([Pos2::new(c.x, rueda.min.y + 4.0), Pos2::new(c.x, rueda.max.y - 4.0)], Stroke::new(3.2_f32, a2));
            p.rect_stroke(Rect::from_center_size(Pos2::new(c.x, c.y - h * 0.13), Vec2::new(12.0, 20.0)), 6.0, Stroke::new(1.8_f32, alpha(theme::texto(), 110)));
            // Tiras laterales de luz.
            for lado in [-1.0f32, 1.0] {
                let tira: Vec<Pos2> = (0..=20).map(|i| {
                    let t = i as f32 / 20.0;
                    Pos2::new(c.x + lado * w.min(h * 0.95) * (0.24 + 0.07 * t), c.y + h * (-0.02 + 0.42 * t))
                }).collect();
                trazo_degradado(p, &tira, 3.4, a, a2, false);
            }
        }
        "teclado" => {
            let r = Rect::from_center_size(c, Vec2::new(w * 0.99, h * 0.62));
            degradado_entre(p, r.translate(Vec2::new(0.0, 6.0)), 12.0, alpha(a, 55), alpha(a2, 55));
            degradado_entre(p, r, 12.0, oscuro1, oscuro2);
            borde_degradado(p, r, 12.0, 3.0);
            let (filas, cols) = (5, 14);
            for fila in 0..filas { for col in 0..cols {
                if fila == filas - 1 && (4..=9).contains(&col) && col != 4 { continue; }
                let ancho_tecla = if fila == filas - 1 && col == 4 { 6.0 } else { 1.0 };
                let kw = (r.width() - 20.0) / cols as f32;
                let kh = (r.height() - 18.0) / filas as f32;
                let tecla = Rect::from_min_size(Pos2::new(r.min.x + 10.0 + col as f32 * kw, r.min.y + 9.0 + fila as f32 * kh),
                    Vec2::new(kw * ancho_tecla - 4.0, kh - 4.0));
                let color = theme::mezcla(a, a2, col as f32 / (cols - 1) as f32);
                degradado_entre(p, tecla, 3.5, alpha(color, 95), alpha(color, 55));
                p.rect_stroke(tecla, 3.5, Stroke::new(1.5_f32, alpha(color, 230)));
            } }
        }
        "auriculares" => {
            let radio = w * 0.27;
            let centro = Pos2::new(c.x, c.y + h * 0.16);
            // Diadema gruesa doble con resplandor.
            for (extra, grosor, alfa) in [(2.0, 7.0, 255u8), (-13.0, 3.0, 200)] {
                let arco: Vec<Pos2> = (0..=44).map(|i| {
                    let ang = std::f32::consts::PI * (1.0 - i as f32 / 44.0);
                    Pos2::new(centro.x + (radio + extra) * ang.cos(), centro.y - (radio + extra) * 1.05 * ang.sin())
                }).collect();
                trazo_degradado(p, &arco, grosor, alpha(a, alfa), alpha(a2, alfa), false);
            }
            for lado in [-1.0f32, 1.0] {
                let copa_c = Pos2::new(centro.x + lado * radio, centro.y + h * 0.15);
                // Horquilla que baja a la copa.
                trazo_degradado(p, &[Pos2::new(copa_c.x, centro.y - 6.0), Pos2::new(copa_c.x, copa_c.y - h * 0.27)], 4.0, a2, a, false);
                // Copa rellena grande, inclinada como Gemini (elipse).
                let copa = elipse(copa_c, w * 0.12, h * 0.28);
                relleno_poligono(p, &copa, oscuro1, oscuro2);
                trazo_degradado(p, &copa, 3.6, a2, a, true);
                let interior = elipse(copa_c + Vec2::new(-lado * w * 0.02, 0.0), w * 0.078, h * 0.21);
                relleno_poligono(p, &interior, alpha(a, 60), alpha(a2, 45));
                trazo_degradado(p, &interior, 2.4, alpha(a, 235), alpha(a2, 235), true);
                let nucleo = elipse(copa_c + Vec2::new(-lado * w * 0.02, 0.0), w * 0.04, h * 0.13);
                relleno_poligono(p, &nucleo, alpha(a, 90), alpha(a2, 70));
            }
        }
        "placa" => {
            let r = Rect::from_center_size(c, Vec2::new(w * 0.74, h * 0.98));
            degradado_entre(p, r.translate(Vec2::new(0.0, 6.0)), 9.0, alpha(a, 50), alpha(a2, 50));
            degradado_entre(p, r, 9.0, oscuro1, oscuro2);
            borde_degradado(p, r, 9.0, 3.0);
            let x = |f: f32| r.min.x + r.width() * f;
            let y = |f: f32| r.min.y + r.height() * f;
            let panel = |p: &egui::Painter, rect: Rect, color: Color32| {
                degradado_entre(p, rect, 4.0, alpha(color, 70), alpha(color, 34));
                p.rect_stroke(rect, 4.0, Stroke::new(2.0_f32, alpha(color, 235)));
            };
            panel(p, Rect::from_min_size(Pos2::new(x(0.05), y(0.05)), Vec2::new(r.width() * 0.16, r.height() * 0.3)), a);
            panel(p, Rect::from_min_size(Pos2::new(x(0.26), y(0.05)), Vec2::new(r.width() * 0.3, r.height() * 0.09)), a);
            let cpu = Rect::from_center_size(Pos2::new(x(0.44), y(0.3)), Vec2::new(r.width() * 0.34, r.height() * 0.27));
            panel(p, cpu, a2);
            panel(p, cpu.shrink(9.0), a2);
            degradado_entre(p, cpu.shrink(20.0), 3.0, alpha(a, 110), alpha(a2, 80));
            for i in 0..4 {
                let rx = x(0.74 + i as f32 * 0.06);
                let color = theme::mezcla(a, a2, i as f32 / 3.0);
                p.line_segment([Pos2::new(rx, y(0.05)), Pos2::new(rx, y(0.44))], Stroke::new(9.0_f32, alpha(color, 80)));
                p.line_segment([Pos2::new(rx, y(0.05)), Pos2::new(rx, y(0.44))], Stroke::new(3.6_f32, color));
            }
            panel(p, Rect::from_min_size(Pos2::new(x(0.08), y(0.5)), Vec2::new(r.width() * 0.52, r.height() * 0.07)), a2);
            for fy in [0.64, 0.76, 0.88] {
                p.line_segment([Pos2::new(x(0.08), y(fy)), Pos2::new(x(0.6), y(fy))], Stroke::new(10.0_f32, alpha(a2, 70)));
                p.line_segment([Pos2::new(x(0.08), y(fy)), Pos2::new(x(0.6), y(fy))], Stroke::new(4.0_f32, alpha(a2, 240)));
            }
            let chip = Rect::from_center_size(Pos2::new(x(0.8), y(0.68)), Vec2::new(r.width() * 0.3, r.height() * 0.2));
            panel(p, chip, a);
            p.line_segment([chip.min + Vec2::new(6.0, chip.height() - 6.0), Pos2::new(chip.max.x - 6.0, chip.min.y + 6.0)], Stroke::new(2.0_f32, alpha(a, 180)));
            p.circle_stroke(Pos2::new(x(0.82), y(0.9)), r.width() * 0.055, Stroke::new(2.0_f32, alpha(theme::texto(), 160)));
            for i in 0..3 { p.circle_filled(Pos2::new(x(0.14 + i as f32 * 0.14), y(0.95)), 4.0, theme::mezcla(a, a2, i as f32 / 2.0)); }
        }
        _ => {
            let circulo = elipse(c, w.min(h) * 0.32, w.min(h) * 0.32);
            relleno_poligono(p, &circulo, oscuro1, oscuro2);
            trazo_degradado(p, &circulo, 3.2, a, a2, true);
            p.circle_filled(c, 6.0, a2);
        }
    }
}
pub fn icono_macro(p: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center(); let w = rect.width();
    p.rect_stroke(Rect::from_center_size(c, Vec2::new(w * 0.9, w * 0.72)), 5.0, Stroke::new(1.6_f32, color));
    for i in 0..3 { p.circle_filled(Pos2::new(c.x + (i as f32 - 1.0) * w * 0.22, c.y), 2.2, theme::icono2()); }
}

/// Imagen original del modelo integrada en la tarjeta: resplandor
/// del acento detrás y foto contenida sin deformar, como Gemini.
pub fn imagen_dispositivo(p: &egui::Painter, rect: Rect, textura: &egui::TextureHandle) {
    let a = theme::icono(); let a2 = theme::icono2();
    halo_malla(p, rect.center(), rect.width().max(rect.height()) * 0.52, a, 52);
    halo_malla(p, rect.center(), rect.width().max(rect.height()) * 0.38, a2, 44);
    let marco = rect.shrink(4.0);
    degradado_entre(p, marco.translate(Vec2::new(0.0, 6.0)), 14.0, alpha(a, 60), alpha(a2, 60));
    degradado_entre(p, marco, 14.0, alpha(theme::bg(), 235), alpha(theme::bg(), 215));
    borde_degradado(p, marco, 14.0, 2.0);
    let tam = textura.size_vec2();
    let escala = ((marco.width() - 16.0) / tam.x.max(1.0)).min((marco.height() - 16.0) / tam.y.max(1.0));
    let destino = Rect::from_center_size(marco.center(), tam * escala);
    p.image(textura.id(), destino, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
}
