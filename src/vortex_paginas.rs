//! Pantallas «Vortex Glass» / «Khaos Forge» 0.6.4: la geometría
//! exacta de la especificación del PDF de Gemini (tarjetas de radio
//! 16, banner de Dispositivos de 134 px, Iluminación con tarjeta
//! superior del 50 % del alto, Macros 27 %/45 %/resto con hueco de
//! 16, banner de Catálogo de 106 px con radar, firmware del 58 %
//! del alto y Ajustes 57 %/resto), conectada a la lógica real de
//! Khaos. Los datos inventados del mockup del PDF no se copian: sin
//! fingir lecturas, firmwares ni descargas; lo que no consta dice
//! «Sin lectura» o «Sin verificar».
use crate::*;
use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};

/// Tarjeta de la especificación 0.6.4: radio 16, superficie de
/// vortex::fondo_tarjeta_formas (alfa 230, brillo superior, borde de
/// 1 px; bisel y barra de acento en Forge) pintada detrás del
/// contenido mediante un marcador de forma.
fn tarjeta(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    tarjeta_inset(ui, 20.0, add);
}
fn tarjeta_inset(ui: &mut egui::Ui, inset: f32, add: impl FnOnce(&mut egui::Ui)) {
    let ancho = ui.available_width();
    let marcador = ui.painter().add(egui::Shape::Noop);
    let respuesta = egui::Frame::none()
        .inner_margin(inset)
        .show(ui, |ui| { ui.set_min_width((ancho - inset * 2.0).max(0.0)); add(ui); });
    ui.painter().set(marcador,
        egui::Shape::Vec(vortex::fondo_tarjeta_formas(respuesta.response.rect, 16.0, false)));
}
fn titulo_tarjeta(ui: &mut egui::Ui, texto: &str) {
    titulo_tarjeta_tamano(ui, texto, 18.0);
}
fn titulo_tarjeta_tamano(ui: &mut egui::Ui, texto: &str, tamano: f32) {
    ui.label(RichText::new(texto).size(tamano).strong().extra_letter_spacing(0.3).color(theme::texto()));
}

impl Panel {
    /// Nombre real del dispositivo conectado de un tipo, cruzado con
    /// la biblioteca; si no hay ninguno, título honesto «Sin lectura»
    /// con el tipo como subtítulo. Nunca un nombre inventado.
    pub(crate) fn nombre_conectado(&self, tipo: universal::Tipo) -> (String, String, bool) {
        if let Some(inv) = &self.inventario {
            if let Some((_, n)) = nombres::para_tipo(&inv.dispositivos, &self.catalogo, tipo) {
                return (n.titulo, n.subtitulo, true);
            }
        }
        (format!("{} sin conectar", tipo.label()), format!("{} · Sin lectura", tipo.label()), false)
    }
    /// Aplica y guarda el tema editado (variante, acento, iconos).
    pub(crate) fn guardar_tema(&mut self) {
        theme::set(self.theme_edit);
        self.notice = Some(match theme::save(self.theme_edit, &theme::presets()) {
            Ok(()) => (true, idiomas::t("tema_guardado").to_string()),
            Err(e) => (false, e),
        });
    }
    /// Apagar todas las luces de una vez / restaurar el efecto anterior.
    pub(crate) fn alternar_luces(&mut self, ctx: &egui::Context) {
        if self.luces_apagadas {
            let ajuste = self.luz_anterior.unwrap_or(self.luz_ajuste);
            self.luz_ajuste = ajuste;
            self.luces_apagadas = false;
            self.run(ctx, move || ResultJob::SyncLuces(iluminacion::sincronizar_todos(&ajuste)));
        } else {
            self.luz_anterior = Some(self.luz_ajuste);
            self.luces_apagadas = true;
            self.run(ctx, || ResultJob::SyncLuces(iluminacion::apagar_todos()));
        }
    }
    fn resultados_sync(&self, ui: &mut egui::Ui) {
        if self.luz_resultados_sync.is_empty() { return; }
        let ok = self.luz_resultados_sync.iter().filter(|(_, r)| r.is_ok()).count();
        let total = self.luz_resultados_sync.len();
        ui.label(RichText::new(format!("✓ {ok} de {total} dispositivos aplicaron el efecto"))
            .size(13.5).color(if ok == total { theme::correcto() } else { theme::advertencia() }));
        for (nombre, resultado) in &self.luz_resultados_sync {
            if let Err(msg) = resultado {
                ui.label(RichText::new(format!("✗ {nombre}: {msg}")).size(12.5).color(theme::peligro()));
            }
        }
    }


    /// Textura de la imagen original de ese modelo (foto propia o
    /// biblioteca libre), con caché. None = «Sin imagen del modelo»:
    /// la tarjeta dibuja la silueta neón y lo dice, nunca otra foto.
    pub(crate) fn textura_modelo(&mut self, ctx: &egui::Context, nombre: &str)
        -> Option<egui::TextureHandle> {
        let clave = imagenes::slug(nombre);
        if let Some(cache) = self.imagenes_cache.get(&clave) {
            return cache.clone();
        }
        let textura = match imagenes::seleccionar(nombre) {
            imagenes::Fuente::Propia(ruta) => std::fs::read(&ruta).ok()
                .and_then(|bytes| photos::texture(ctx, &format!("foto-propia/{clave}"), &bytes)),
            imagenes::Fuente::Biblioteca(img) =>
                photos::texture(ctx, &format!("biblioteca/{clave}"), img.bytes),
            imagenes::Fuente::SinImagen => None,
        };
        self.imagenes_cache.insert(clave, textura.clone());
        textura
    }
    /// Controles «Poner mi foto» / quitar / buscar en línea para un
    /// modelo. La búsqueda solo se abre si el usuario la pide y avisa
    /// de revisar la licencia; Khaos no descarga nada por su cuenta.
    pub(crate) fn controles_foto(&mut self, ui: &mut egui::Ui, modelo_sugerido: &str) {
        if self.foto_modelo.is_empty() && !modelo_sugerido.is_empty() {
            self.foto_modelo = modelo_sugerido.to_string();
        }
        ui.label(RichText::new("Imagen original del dispositivo").size(15.0).strong().color(theme::texto()));
        ui.small("Al conectar un dispositivo sale su imagen original si está en la biblioteca libre de Khaos. Si no, pon tu propia foto: se guarda en tu configuración y cubre cualquier modelo.");
        ui.horizontal_wrapped(|ui| {
            ui.label("Modelo:");
            ui.add(egui::TextEdit::singleline(&mut self.foto_modelo).desired_width(260.0)
                .hint_text("Logitech G502 X PLUS"));
            ui.label("Foto (PNG/JPG):");
            ui.add(egui::TextEdit::singleline(&mut self.foto_ruta).desired_width(300.0)
                .hint_text("/home/tu-usuario/Imágenes/mi-raton.jpg"));
        });
        let modelo = self.foto_modelo.trim().to_string();
        ui.horizontal_wrapped(|ui| {
            if ui.button("Poner mi foto").clicked() {
                let origen = std::path::PathBuf::from(self.foto_ruta.trim());
                self.notice = Some(match imagenes::guardar_foto_propia(&modelo, &origen) {
                    Ok(ruta) => { self.imagenes_cache.clear();
                        (true, format!("Tu foto de {modelo} guardada en {}", ruta.display())) }
                    Err(e) => (false, e),
                });
            }
            if ui.button("Quitar mi foto").clicked() {
                self.notice = Some(match imagenes::quitar_foto_propia(&modelo) {
                    Ok(true) => { self.imagenes_cache.clear();
                        (true, format!("Foto propia de {modelo} quitada: vuelve la imagen de biblioteca o la silueta.")) }
                    Ok(false) => (false, format!("{modelo} no tenía foto propia.")),
                    Err(e) => (false, e),
                });
            }
            if ui.button("Buscar imagen en línea").clicked() {
                self.notice = Some(match imagenes::abrir_busqueda(&modelo) {
                    Ok(()) => (true, "Buscando en Wikimedia Commons. Revisa la licencia de cada imagen en su página antes de usarla; Khaos no descarga ni guarda nada de la web.".into()),
                    Err(e) => (false, e),
                });
            }
        });
        let fuente = imagenes::seleccionar(&modelo);
        ui.small(RichText::new(fuente.etiqueta()).color(theme::muted()));
    }
    pub(crate) fn vortex_home(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, busy: bool) {
        let tiempo = ui.input(|i| i.time);
        // Banner de 134 px: textos a la izquierda y onda desde el
        // 44 % del ancho (especificación 0.6.4).
        tarjeta_inset(ui, 20.0, |ui| {
            ui.set_min_height(94.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() * 0.44).max(320.0));
                    ui.horizontal(|ui| {
                        titulo_tarjeta(ui, &format!("{}: {}", idiomas::t("efecto_global"),
                            if self.luz_ajuste.efecto == iluminacion::Efecto::Ola { idiomas::t("onda_espectral") }
                            else { self.luz_ajuste.efecto.label() }));
                        let mut on = !self.luces_apagadas;
                        if vortex::interruptor(ui, &mut on) && !busy {
                            self.alternar_luces(ctx);
                        }
                    });
                    ui.label(RichText::new("Sincronización activa en todos los dispositivos compatibles")
                        .size(13.0).color(theme::muted()));
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        vortex::chip(ui, &format!("Velocidad: {}%", self.luz_ajuste.velocidad));
                        vortex::chip(ui, &format!("Brillo: {}%", self.luz_ajuste.brillo));
                        vortex::chip(ui, &format!("Dirección: {}", ["Horizontal", "Vertical", "Radial"][self.luz_direccion as usize % 3]));
                    });
                });
                let ancho = ui.available_width();
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ancho, 94.0), Sense::hover());
                vortex::onda(ui.painter(), rect, tiempo);
            });
        });
        ui.add_space(16.0);
        // Cuatro tarjetas verticales con datos reales o «Sin lectura».
        // Título principal: nombre real de lo conectado. Los datos
        // específicos (batería/DPI) solo existen para el hardware que
        // Khaos lee de verdad; si ese está en línea y aún no se buscó
        // en el inventario, su nombre consta por la propia lectura.
        let raton = self.nombre_conectado(universal::Tipo::Raton);
        let raton = if !raton.2 && self.devices.mouse_online {
            ("Logitech G502 X PLUS".to_string(), "Logitech · Ratón".to_string(), true)
        } else { raton };
        let teclado = self.nombre_conectado(universal::Tipo::Teclado);
        let teclado = if !teclado.2 && self.extras.keyboard {
            ("Newskill Serike V2".to_string(), "Newskill · Teclado".to_string(), true)
        } else { teclado };
        let auriculares = self.nombre_conectado(universal::Tipo::Auriculares);
        let auriculares = if !auriculares.2 && self.devices.headset_online {
            ("Logitech G733".to_string(), "Logitech · Auriculares".to_string(), true)
        } else { auriculares };
        let placa = self.nombre_conectado(universal::Tipo::Iluminacion);
        let placa = if !placa.2 {
            match &self.extras.board {
                Some(nombre) => (nombre.clone(), "Placa base".to_string(), self.extras.tower),
                None => placa,
            }
        } else { placa };
        let tarjetas: [(String, String, &str, Option<u64>, bool, String, Page); 4] = [
            (raton.0, raton.1, "raton", self.devices.mouse, self.devices.mouse_online || raton.2,
             format!("{} · {}", self.devices.dpi.map(|d| format!("{d} DPI")).unwrap_or("Sin lectura".into()),
                     self.devices.rate.clone().unwrap_or("Sin lectura".into())), Page::Mouse),
            (teclado.0, teclado.1, "teclado", None, self.extras.keyboard || teclado.2,
             if self.extras.keyboard || teclado.2 { "Conectado".into() } else { "Sin lectura".into() }, Page::Keyboard),
            (auriculares.0, auriculares.1, "auriculares", self.devices.headset, self.devices.headset_online || auriculares.2,
             format!("Batería {}", battery(self.devices.headset)), Page::Headset),
            (placa.0, placa.1, "placa", None, placa.2,
             if self.extras.tower { "Controlador ITE 048d:5702".into() } else { "Sin lectura".into() }, Page::Iluminacion),
        ];
        let texturas: Vec<Option<egui::TextureHandle>> = tarjetas.iter()
            .map(|t| self.textura_modelo(ctx, &t.0)).collect();
        let mut destino = None;
        // Alto de tarjeta: lo que queda de la ventana tras cabecera
        // (64), márgenes (16+16), banner (134) y hueco (16).
        let alto_tarjeta = (ctx.screen_rect().height() - 64.0 - 32.0 - 134.0 - 16.0).clamp(420.0, 600.0);
        ui.columns(4, |columnas| {
          for (indice, (nombre, subtitulo, silueta, bateria, online, datos, pagina)) in tarjetas.into_iter().enumerate() {
            let ui = &mut columnas[indice];
            let ancho = ui.available_width();
                let (rect, hit) = ui.allocate_exact_size(Vec2::new(ancho, alto_tarjeta), Sense::click());
                let p = ui.painter_at(rect.expand(8.0));
                p.rect_filled(rect.translate(Vec2::new(0.0, 10.0)), 16.0, vortex::alpha(Color32::BLACK, 90));
                vortex::fondo_tarjeta_hover(&p, rect, 16.0, hit.hovered());
                // Como Gemini: tipo en mayúsculas y nombre real debajo.
                let tipo_titulo = match silueta { "raton" => "RATÓN", "teclado" => "TECLADO", "auriculares" => "AURICULARES", _ => "PLACA BASE" };
                p.text(Pos2::new(rect.center().x, rect.min.y + 36.0), egui::Align2::CENTER_CENTER,
                    tipo_titulo, FontId::proportional(18.0), theme::texto());
                let tamano = if nombre.chars().count() > 26 { 14.0 } else if nombre.chars().count() > 19 { 15.0 } else { 16.5 };
                p.text(Pos2::new(rect.center().x, rect.min.y + 62.0), egui::Align2::CENTER_CENTER,
                    &nombre, FontId::proportional(tamano), theme::muted());
                let _ = &subtitulo;
                let zona = Rect::from_center_size(
                    Pos2::new(rect.center().x, rect.min.y + alto_tarjeta * 0.42),
                    Vec2::new(ancho - 40.0, alto_tarjeta * 0.42));
                match &texturas[indice] {
                    Some(textura) => vortex::imagen_dispositivo(&p, zona, textura),
                    None => {
                        vortex::silueta(&p, zona, silueta);
                        p.text(Pos2::new(rect.center().x, zona.max.y + 14.0),
                            egui::Align2::CENTER_CENTER, "Sin imagen del modelo",
                            FontId::proportional(12.0), theme::muted());
                    }
                }
                if bateria.is_some() || silueta == "raton" || silueta == "auriculares" {
                    vortex::anillo_bateria(&p, Pos2::new(rect.center().x, rect.max.y - 150.0), 32.0,
                        bateria, "Sin lectura");
                } else if silueta == "teclado" {
                    p.text(Pos2::new(rect.center().x, rect.max.y - 150.0), egui::Align2::CENTER_CENTER,
                        "Memoria integrada: Sin verificar", FontId::proportional(13.5), theme::muted());
                }
                // Pastilla de estado centrada.
                let estado = if online { "Conectado" } else { "Sin lectura" };
                let color = if online { theme::correcto() } else { theme::muted() };
                let pastilla = Rect::from_center_size(Pos2::new(rect.center().x, rect.max.y - 92.0), Vec2::new(140.0, 32.0));
                p.rect_filled(pastilla, 13.5, vortex::alpha(color, 34));
                p.rect_stroke(pastilla, 13.5, Stroke::new(1.0_f32, vortex::alpha(color, 150)));
                p.circle_filled(Pos2::new(pastilla.min.x + 16.0, pastilla.center().y), 4.0, color);
                p.text(pastilla.center() + Vec2::new(8.0, 0.0), egui::Align2::CENTER_CENTER,
                    estado, FontId::proportional(14.5), color);
                p.text(Pos2::new(rect.center().x, rect.max.y - 52.0), egui::Align2::CENTER_CENTER,
                    &datos, FontId::proportional(14.0), theme::muted());
                if hit.clicked() { destino = Some(pagina); }
          }
        });
        if let Some(pagina) = destino { self.page = pagina; }
        ui.add_space(70.0);
    }

    pub(crate) fn vortex_iluminacion(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, busy: bool) {
        let tiempo = ui.input(|i| i.time);
        // Tarjeta superior del 50 % del alto útil; título de 18 px en
        // (24, 18); onda con inset (28, 64)-(28, 44); dispositivos al
        // 12,5/37,5/62,5/87,5 % con halo de radio escala*1,45 y alfa
        // 46, escala = min(alto*0,34, ancho*0,08). Especificación 0.6.4.
        let alto = ((ctx.screen_rect().height() - 64.0 - 32.0) * 0.50).clamp(300.0, 430.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), alto), Sense::hover());
        let p = ui.painter_at(rect.expand(8.0));
        vortex::fondo_tarjeta(&p, rect, 16.0);
        p.text(rect.min + Vec2::new(24.0, 18.0), egui::Align2::LEFT_TOP,
            "SINCRONIZACIÓN GLOBAL RGB", FontId::proportional(18.0), theme::texto());
        let mut on = !self.luces_apagadas;
        let interruptor_rect = Rect::from_min_size(rect.min + Vec2::new(330.0, 14.0), Vec2::new(66.0, 34.0));
        let mut hijo = ui.new_child(egui::UiBuilder::new().max_rect(interruptor_rect));
        if vortex::interruptor(&mut hijo, &mut on) && !busy { self.alternar_luces(ctx); }
        let onda_rect = Rect::from_min_max(
            rect.min + Vec2::new(28.0, 64.0),
            rect.max - Vec2::new(28.0, 44.0));
        // Onda de luz que une los cuatro dispositivos.
        let onda_centrada = Rect::from_min_max(
            Pos2::new(onda_rect.min.x, onda_rect.center().y - 30.0),
            Pos2::new(onda_rect.max.x, onda_rect.center().y + 30.0));
        vortex::onda(&p, onda_centrada, tiempo);
        let escala = (alto * 0.34).min(rect.width() * 0.08);
        let nombres_luz = [
            self.nombre_conectado(universal::Tipo::Raton),
            self.nombre_conectado(universal::Tipo::Teclado),
            self.nombre_conectado(universal::Tipo::Auriculares),
            self.nombre_conectado(universal::Tipo::Iluminacion),
        ];
        let texturas_luz: Vec<Option<egui::TextureHandle>> = nombres_luz.iter()
            .map(|(nombre, _, _)| self.textura_modelo(ctx, nombre)).collect();
        for (i, (silueta, (nombre, _, conectado))) in ["raton", "teclado", "auriculares", "placa"]
            .into_iter().zip(nombres_luz.iter()).enumerate() {
            let cx = rect.min.x + rect.width() * (0.125 + 0.25 * i as f32);
            let centro = Pos2::new(cx, onda_rect.center().y);
            let color_halo = if i % 2 == 0 { theme::accent() } else { theme::accent2() };
            vortex::halo_malla(&p, centro, escala * 1.45, color_halo, 46);
            let zona = Rect::from_center_size(centro, Vec2::new(escala * 1.7, escala * 1.9));
            match &texturas_luz[i] {
                Some(textura) => vortex::imagen_dispositivo(&p, zona, textura),
                None => vortex::silueta(&p, zona, silueta),
            }
            let etiqueta = if *conectado { nombre.as_str() } else { "Sin lectura" };
            let tamano = if etiqueta.chars().count() > 24 { 13.0 } else { 15.0 };
            p.text(Pos2::new(cx, rect.max.y - 20.0), egui::Align2::CENTER_CENTER,
                etiqueta, FontId::proportional(tamano),
                if *conectado { theme::texto() } else { theme::muted() });
        }
        ui.add_space(16.0);
        ui.columns(2, |columnas| {
            tarjeta(&mut columnas[0], |ui| {
                titulo_tarjeta(ui, idiomas::t("efectos"));
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    for (efecto, etiqueta) in [
                        (iluminacion::Efecto::Ola, "Onda Espectral"),
                        (iluminacion::Efecto::Fijo, "Estático"),
                        (iluminacion::Efecto::Respiracion, "Respiración"),
                        (iluminacion::Efecto::Reactivo, "Reactivo"),
                        (iluminacion::Efecto::Apagado, "Apagado"),
                    ] {
                        if vortex::pastilla_elegible(ui, etiqueta, self.luz_ajuste.efecto == efecto) {
                            self.luz_ajuste.efecto = efecto;
                        }
                    }
                });
                ui.add_space(14.0);
                // Deslizadores en dos columnas, como Gemini.
                let ancho_col = ((ui.available_width() - 48.0) / 2.0).max(140.0);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ancho_col);
                        ui.label(RichText::new(format!("Velocidad: {}%", self.luz_ajuste.velocidad)).color(theme::muted()));
                        let mut v = self.luz_ajuste.velocidad as f32 / 100.0;
                        if vortex::deslizador(ui, &mut v, ancho_col) {
                            self.luz_ajuste.velocidad = (v * 100.0).round() as u8;
                        }
                        ui.add_space(8.0);
                        ui.label(RichText::new(format!("Brillo: {}%", self.luz_ajuste.brillo)).color(theme::muted()));
                        let mut b = self.luz_ajuste.brillo as f32 / 100.0;
                        if vortex::deslizador(ui, &mut b, ancho_col) {
                            self.luz_ajuste.brillo = (b * 100.0).round() as u8;
                        }
                    });
                    ui.add_space(24.0);
                    ui.vertical(|ui| {
                        ui.set_width(ancho_col);
                        ui.label(RichText::new(format!("Dirección: {}", ["Horizontal", "Vertical", "Radial"][self.luz_direccion as usize % 3])).color(theme::muted()));
                        let mut dir = self.luz_direccion as f32 / 2.0;
                        if vortex::deslizador(ui, &mut dir, ancho_col) {
                            self.luz_direccion = (dir * 2.0).round() as u8;
                        }
                    });
                });
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::hover());
                vortex::onda(ui.painter(), rect, tiempo);
                self.resultados_sync(ui);
            });
            tarjeta(&mut columnas[1], |ui| {
                titulo_tarjeta(ui, idiomas::t("paleta_color"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    vortex::rueda_color(ui, &mut self.luz_ajuste.color, 104.0);
                    ui.vertical(|ui| {
                        let hex = format!("#{:02X}{:02X}{:02X}",
                            self.luz_ajuste.color[0], self.luz_ajuste.color[1], self.luz_ajuste.color[2]);
                        ui.label(RichText::new(hex).size(17.0).strong().color(theme::texto()));
                        ui.horizontal_wrapped(|ui| {
                            for color in [[168,85,247],[45,212,191],[56,189,248],[124,58,237],[236,72,153],[34,197,94],[249,115,22]] {
                                let (rect, hit) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
                                let p = ui.painter_at(rect);
                                p.circle_filled(rect.center(), 15.0, Color32::from_rgb(color[0], color[1], color[2]));
                                if self.luz_ajuste.color == color {
                                    p.circle_stroke(rect.center(), 16.5, Stroke::new(2.0_f32, Color32::WHITE));
                                }
                                if hit.clicked() { self.luz_ajuste.color = color; }
                            }
                            ui.color_edit_button_srgb(&mut self.luz_ajuste.color);
                        });
                        if vortex::boton_degradado(ui, idiomas::t("aplicar_a_todos"), 210.0) && !busy {
                            let ajuste = self.luz_ajuste;
                            self.luces_apagadas = false;
                            self.run(ctx, move || ResultJob::SyncLuces(iluminacion::sincronizar_todos(&ajuste)));
                        }
                    });
                });
                ui.small("Quien no responda queda marcado, sin fingir.");
            });
        });
        ui.add_space(18.0);
    }

    pub(crate) fn vortex_catalogo(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, busy: bool) {
        // Banner de 106 px: título de 19 px en (24, 38), subtítulo de
        // 13 px en (24, 66), radar con centro en max.x-310 y radio 44
        // (velocidad 1,1; 4,2 escaneando) y botón degradado de
        // 220x42 con centro en max.x-132. Especificación 0.6.4.
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 106.0), Sense::hover());
        let p = ui.painter_at(rect.expand(8.0));
        vortex::fondo_tarjeta(&p, rect, 16.0);
        p.text(rect.min + Vec2::new(24.0, 38.0), egui::Align2::LEFT_CENTER,
            "DETECCIÓN Y CATÁLOGO", FontId::proportional(19.0), theme::texto());
        let n = self.inventario.as_ref().map(|i| i.dispositivos.len()).unwrap_or(0);
        p.text(rect.min + Vec2::new(24.0, 66.0), egui::Align2::LEFT_CENTER,
            format!("{n} dispositivos detectados · biblioteca de {} modelos · Linux HIDRAW",
                self.catalogo.entradas.len()),
            FontId::proportional(13.0), theme::muted());
        // Radar.
        let centro_radar = Pos2::new(rect.max.x - 310.0, rect.center().y);
        for r in [14.0, 29.0, 44.0] {
            p.circle_stroke(centro_radar, r, Stroke::new(1.2_f32, vortex::alpha(theme::accent2(), 90)));
        }
        let velocidad = if busy { 4.2 } else { 1.1 };
        let ang = (ui.input(|i| i.time) * velocidad) as f32;
        p.line_segment([centro_radar,
            Pos2::new(centro_radar.x + 44.0 * ang.cos(), centro_radar.y + 44.0 * ang.sin())],
            Stroke::new(2.4_f32, theme::accent2()));
        p.circle_filled(centro_radar, 4.0, theme::accent2());
        let boton_rect = Rect::from_center_size(
            Pos2::new(rect.max.x - 132.0, rect.center().y), Vec2::new(220.0, 42.0));
        let mut hijo = ui.new_child(egui::UiBuilder::new().max_rect(boton_rect));
        if vortex::boton_degradado_alto(&mut hijo, idiomas::t("buscar_usb_bt"), 220.0, 42.0, 12.0) && !busy {
            self.run(ctx, || ResultJob::Inventario(universal::detectar_todo()));
        }
        ui.add_space(14.0);
        ui.horizontal_wrapped(|ui| {
            for (i, etiqueta) in ["Todos", "Ratones", "Teclados", "Auriculares", "Placas base"].into_iter().enumerate() {
                if vortex::pastilla_elegible(ui, etiqueta, self.catalogo_filtro == i as u8) {
                    self.catalogo_filtro = i as u8;
                }
            }
            ui.add(egui::TextEdit::singleline(&mut self.busqueda_catalogo)
                .hint_text(idiomas::t("buscar_catalogo_hint")).desired_width(340.0));
        });
        ui.add_space(12.0);
        // Tarjetas del catálogo (detectados primero con su cruce).
        let tipo_filtro = ["", "raton", "teclado", "auriculares", "placa"][self.catalogo_filtro as usize % 5];
        let busqueda = self.busqueda_catalogo.to_lowercase();
        let entradas: Vec<_> = self.catalogo.entradas.iter()
            .filter(|d| tipo_filtro.is_empty() || d.tipo == tipo_filtro)
            .filter(|d| busqueda.is_empty() || d.nombre_completo().to_lowercase().contains(&busqueda))
            .take(6).cloned().collect();
        // Cruce real: cada entrada de la biblioteca sabe qué
        // dispositivo conectado la representa, con su nombre real.
        let detectados: Vec<(String, String, String)> = self.inventario.as_ref()
            .map(|i| i.dispositivos.iter().filter_map(|d| {
                let entrada = base_datos::cruzar(&self.catalogo, &d.nombre, &d.detalle)?;
                let n = nombres::para_detectado(d, &self.catalogo);
                Some((entrada.nombre_completo(), n.titulo, d.via.clone()))
            }).collect())
            .unwrap_or_default();
        let texturas_catalogo: std::collections::HashMap<String, Option<egui::TextureHandle>> =
            entradas.iter().map(|d| (d.nombre_completo(), self.textura_modelo(ctx, &d.nombre_completo()))).collect();
        for fila in entradas.chunks(3) {
            ui.columns(3, |columnas| {
                for (i, d) in fila.iter().enumerate() {
                    tarjeta(&mut columnas[i], |ui| {
                        ui.set_max_width(ui.available_width());
                        let conectado = detectados.iter()
                            .find(|(modelo, _, _)| *modelo == d.nombre_completo());
                        // Tarjeta ancha como Gemini: textos a la
                        // izquierda, silueta neón a la derecha.
                        ui.horizontal_top(|ui| {
                            ui.vertical(|ui| {
                                ui.set_width((ui.available_width() - 162.0).max(150.0));
                                vortex::chip(ui, &d.tipo.to_uppercase());
                                ui.add_space(8.0);
                                let titulo = conectado.map(|(_, real, _)| real.clone())
                                    .unwrap_or_else(|| d.nombre_completo());
                                ui.add(egui::Label::new(RichText::new(titulo).size(20.0).strong().color(theme::texto())).wrap());
                                ui.add_space(14.0);
                                if let Some((_, _, via)) = conectado {
                                    let etiqueta = if via.starts_with("Bluetooth") {
                                        "Conectado · Bluetooth".to_string()
                                    } else {
                                        format!("Conectado · vía {via}")
                                    };
                                    vortex::pastilla(ui, &etiqueta, theme::correcto());
                                } else {
                                    vortex::pastilla(ui, "Compatible", theme::muted());
                                }
                                ui.add_space(10.0);
                                ui.label(RichText::new(format!("Vías: {}", d.vias.join(", "))).size(13.5).color(theme::muted()));
                                ui.small(d.capacidades.iter().take(2)
                                    .map(|c| format!("{}{}", c.capacidad.label(), if c.conocido { "" } else { " (Sin verificar)" }))
                                    .collect::<Vec<_>>().join(" · "));
                            });
                            let (rect, _) = ui.allocate_exact_size(Vec2::new(150.0, 168.0), Sense::hover());
                            let zona = Rect::from_center_size(rect.center(), Vec2::new(144.0, 162.0));
                            match texturas_catalogo.get(&d.nombre_completo()).and_then(|t| t.as_ref()) {
                                Some(textura) => vortex::imagen_dispositivo(ui.painter(), zona, textura),
                                None => {
                                    vortex::silueta(ui.painter(), zona, &d.tipo);
                                    ui.painter().text(Pos2::new(rect.center().x, rect.max.y - 10.0),
                                        egui::Align2::CENTER_CENTER, "Sin imagen del modelo",
                                        FontId::proportional(11.0), theme::muted());
                                }
                            }
                        });
                    });
                }
            });
            ui.add_space(12.0);
        }
        // Dispositivos Bluetooth detectados (BlueZ, solo lectura):
        // nombre real bien visible, cruzados con la biblioteca si el
        // modelo consta. Nunca se empareja ni conecta nada solo.
        let bluetooth: Vec<universal::Detectado> = self.inventario.as_ref()
            .map(|i| i.dispositivos.iter()
                .filter(|d| d.via.starts_with("Bluetooth")).cloned().collect())
            .unwrap_or_default();
        tarjeta(ui, |ui| {
            let sugerido = detectados.first().map(|(_, real, _)| real.clone()).unwrap_or_default();
            self.controles_foto(ui, &sugerido);
        });
        ui.add_space(12.0);
        tarjeta(ui, |ui| {
            titulo_tarjeta(ui, "Dispositivos Bluetooth");
            ui.label(RichText::new("Detección en solo lectura con BlueZ: emparejar o conectar lo haces tú desde el aviso del sistema, nunca automáticamente.")
                .color(theme::muted()));
            if bluetooth.is_empty() {
                ui.label("Sin lectura: ningún dispositivo Bluetooth detectado todavía. Pulsa «Buscar dispositivos USB / BT».");
            }
            for d in &bluetooth {
                let n = nombres::para_detectado(d, &self.catalogo);
                let conectado = d.capacidades.iter().any(|c| c == "Bluetooth conectado");
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
                    let silueta = match d.tipo {
                        universal::Tipo::Raton => "raton",
                        universal::Tipo::Teclado => "teclado",
                        universal::Tipo::Auriculares => "auriculares",
                        _ => "otro",
                    };
                    vortex::silueta(ui.painter(), rect, silueta);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&n.titulo).size(17.0).strong().color(theme::texto()));
                        ui.small(format!("{}{}", n.subtitulo,
                            d.bateria.map(|b| format!(" · batería {b} %"))
                                .unwrap_or_else(|| " · batería sin lectura".into())));
                        match base_datos::cruzar(&self.catalogo, &d.nombre, &d.detalle) {
                            Some(entrada) => ui.small(RichText::new(format!(
                                "En la biblioteca: {} · vías {}", entrada.nombre_completo(),
                                entrada.vias.join(", "))).color(theme::accent2())),
                            None => ui.small("No está en la biblioteca todavía: se muestra con su nombre real."),
                        };
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if conectado {
                            vortex::pastilla(ui, "Conectado · Bluetooth", theme::correcto());
                        } else {
                            vortex::pastilla(ui, "Emparejado · Bluetooth", theme::muted());
                        }
                    });
                });
            }
        });
        ui.add_space(6.0);
    }

    pub(crate) fn vortex_actualizaciones(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, busy: bool) {
        // Firmware: 58 % del alto útil, inset 24, título 18 px, botón
        // de 180x36 radio 10 y filas con anillo de 46 px radio 20;
        // hueco de 18 hasta la tarjeta BIOS. Especificación 0.6.4.
        let alto_firmware = ((ctx.screen_rect().height() - 64.0 - 32.0) * 0.58).clamp(340.0, 470.0);
        tarjeta_inset(ui, 24.0, |ui| {
            ui.set_min_height(alto_firmware - 48.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    titulo_tarjeta(ui, idiomas::t("firmware_perifericos"));
                    ui.label(RichText::new("Sin método de firmware verificado para estos dispositivos: Khaos no finge versiones ni descargas.")
                        .color(theme::muted()));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_enabled(!busy, egui::Button::new("↻ Buscar actualizaciones").rounding(10.0)
                        .min_size(Vec2::new(180.0, 36.0))).clicked() {
                        self.run(ctx, || ResultJob::Updates(hardware::updates()));
                    }
                });
            });
            ui.separator();
            let filas_firmware = [
                ("raton", self.nombre_conectado(universal::Tipo::Raton)),
                ("teclado", self.nombre_conectado(universal::Tipo::Teclado)),
                ("auriculares", self.nombre_conectado(universal::Tipo::Auriculares)),
            ];
            for (silueta, (nombre, subtitulo, conectado)) in filas_firmware {
                let detalle = if conectado {
                    format!("{subtitulo} · Firmware: Sin verificar")
                } else {
                    "Sin lectura: no se detecta conectado".to_string()
                };
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
                    let p = ui.painter_at(rect);
                    p.circle_stroke(rect.center(), 20.0,
                        Stroke::new(1.4_f32, vortex::alpha(theme::accent2(), 120)));
                    vortex::silueta(&p, rect.shrink(7.0), silueta);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&nombre).size(19.0).strong().color(theme::texto()));
                        ui.small(&detalle);
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        vortex::pastilla(ui, "Sin verificar", theme::advertencia());
                    });
                });
                ui.separator();
            }
        });
        ui.add_space(18.0);
        // Tarjeta ámbar de BIOS con pasos, conectada a la lógica real.
        egui::Frame::none()
            .fill(vortex::alpha(theme::advertencia(), 15))
            .rounding(16.0)
            .stroke(Stroke::new(1.4_f32, vortex::alpha(theme::advertencia(), 190)))
            .inner_margin(24.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    titulo_tarjeta(ui, idiomas::t("bios_placa"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        vortex::pastilla(ui, &format!("⚠ {}", idiomas::t("precaucion_no_apagar")), theme::advertencia());
                    });
                });
                if self.bios_placa.is_none() {
                    self.bios_placa = Some(bios::leer_placa(std::path::Path::new("/sys/class/dmi/id")));
                }
                match &self.bios_placa {
                    Some(Ok(placa)) => {
                        ui.label(format!("{} {} · BIOS instalada: {}", placa.fabricante, placa.modelo, placa.version_bios));
                        if let Some(disponible) = &self.bios_disponible {
                            ui.label(RichText::new(format!("BIOS {} disponible en la web oficial.", disponible.version))
                                .strong().color(theme::accent2()));
                        }
                    }
                    Some(Err(e)) => { ui.label(RichText::new(e).color(theme::muted())); }
                    None => {}
                }
                ui.add_space(10.0);
                let paso = if self.bios_disponible.is_some() { 2 } else { 1 };
                ui.horizontal(|ui| {
                    for (n, etiqueta) in [(1, "1. Descargar"), (2, "2. Verificar"), (3, "3. Instalar")] {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(72.0), Sense::hover());
                        let p = ui.painter_at(rect);
                        let color = if n <= paso { theme::accent2() } else { theme::muted() };
                        p.circle_stroke(rect.center(), 32.0, Stroke::new(2.4_f32, color));
                        p.text(rect.center(), egui::Align2::CENTER_CENTER, n.to_string(),
                            FontId::proportional(26.0), theme::texto());
                        ui.vertical(|ui| {
                            ui.add_space(16.0);
                            ui.label(RichText::new(etiqueta).color(if n <= paso { theme::advertencia() } else { theme::muted() }));
                        });
                        if n < 3 {
                            let (linea, _) = ui.allocate_exact_size(Vec2::new(90.0, 3.0), Sense::hover());
                            vortex::degradado(ui.painter(), linea, 1.5, 200);
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_enabled(!busy, egui::Button::new(format!("{}  ›", idiomas::t("iniciar_asistente_bios")))
                            .fill(vortex::alpha(theme::advertencia(), 40))
                            .stroke(Stroke::new(1.4_f32, theme::advertencia()))
                            .rounding(12.0)).clicked() {
                            if let Some(Ok(placa)) = self.bios_placa.clone() {
                                self.run(ctx, move || ResultJob::BiosBusqueda(
                                    bios::buscar_bios(&placa).map(|b| (placa.clone(), b))));
                            }
                        }
                    });
                });
                ui.small("Khaos descarga y prepara la BIOS oficial con instrucciones; nunca flashea ni toca Secure Boot: instalas tú desde la propia BIOS (Q-Flash o equivalente).");
                // Confirmación de descarga reutilizando la caja real.
                if self.bios_disponible.is_some() {
                    self.caja_bios(ui, ctx, busy);
                }
            });
        ui.add_space(80.0);
    }

    pub(crate) fn vortex_ajustes(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context, _busy: bool) {
        // Izquierda 57 %, hueco 18, inset 24, título 18 px;
        // miniaturas de tema de 160 px de alto a mitad de ancho con
        // hueco de 14 (tarjeta_tema en main.rs) y acentos neón de la
        // especificación con separación de 12. Derecha: idioma/escala
        // (75-175 %) y sistema Linux. Especificación 0.6.4.
        let ancho_total = ui.available_width();
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new((ancho_total - 18.0) * 0.57, 700.0),
                egui::Layout::top_down(egui::Align::LEFT), |ui| {
            tarjeta_inset(ui, 24.0, |ui| {
                titulo_tarjeta(ui, idiomas::t("apariencia_tema"));
                ui.label(RichText::new("Configura el estilo visual y el color del acento neón de la interfaz")
                    .color(theme::muted()));
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    for estilo in [theme::EstiloTema::Vortex, theme::EstiloTema::Forge] {
                        if tarjeta_tema(ui, estilo, self.theme_edit.estilo == estilo) {
                            self.theme_edit = self.theme_edit.con_estilo(estilo);
                            theme::set(self.theme_edit);
                            self.notice = Some(match theme::save(self.theme_edit, &theme::presets()) {
                                Ok(()) => (true, idiomas::t("tema_guardado").to_string()),
                                Err(e) => (false, e),
                            });
                        }
                    }
                });
                ui.add_space(12.0);
                // Variantes de color de Vortex Glass: mismo diseño e
                // iconos de Gemini, diferentes colores.
                ui.label(RichText::new("VARIANTES DE COLOR · VORTEX GLASS").strong().color(theme::texto()));
                ui.small("El diseño de Gemini con diferentes colores. Se aplica y se guarda al momento.");
                ui.horizontal_wrapped(|ui| {
                    for (i, (nombre, accent, accent2)) in theme::VARIANTES_VORTEX.iter().enumerate() {
                        let elegida = self.theme_edit.estilo == theme::EstiloTema::Vortex
                            && self.theme_edit.variante == i as u8;
                        let (rect, hit) = ui.allocate_exact_size(Vec2::new(118.0, 58.0), Sense::click());
                        let p = ui.painter_at(rect);
                        p.rect_filled(rect, 14.0, vortex::alpha(theme::card(), 235));
                        p.rect_stroke(rect, 14.0, Stroke::new(if elegida { 2.2_f32 } else { 1.0 },
                            if elegida { theme::accent() } else { vortex::alpha(theme::texto(), 40) }));
                        let barra = Rect::from_min_size(rect.min + Vec2::new(10.0, 10.0),
                            Vec2::new(rect.width() - 20.0, 14.0));
                        for paso in 0..24 {
                            let t = paso as f32 / 23.0;
                            let x0 = barra.min.x + barra.width() * paso as f32 / 24.0;
                            let x1 = barra.min.x + barra.width() * (paso + 1) as f32 / 24.0;
                            p.rect_filled(Rect::from_min_max(Pos2::new(x0, barra.min.y),
                                Pos2::new(x1 + 1.0, barra.max.y)), 7.0,
                                theme::mezcla(Color32::from_rgb(accent2[0], accent2[1], accent2[2]),
                                    Color32::from_rgb(accent[0], accent[1], accent[2]), t));
                        }
                        p.text(Pos2::new(rect.center().x, rect.min.y + 40.0),
                            egui::Align2::CENTER_CENTER,
                            if elegida { format!("✓ {nombre}") } else { nombre.to_string() },
                            FontId::proportional(11.5), theme::texto());
                        if hit.clicked() {
                            self.theme_edit = self.theme_edit.con_variante(i as u8);
                            self.guardar_tema();
                        }
                    }
                });
                ui.add_space(12.0);
                ui.label(RichText::new("COLOR DE ACENTO NEÓN").strong().color(theme::texto()));
                ui.horizontal(|ui| {
                    for color in theme::ACENTOS_NEON {
                        let elegido = self.theme_edit.accent == color;
                        let boton = egui::Button::new(if elegido { "✓" } else { " " })
                            .fill(Color32::from_rgb(color[0], color[1], color[2])).rounding(20.0);
                        if ui.add_sized(Vec2::splat(42.0), boton).clicked() {
                            self.theme_edit.accent = color;
                            self.guardar_tema();
                        }
                        ui.add_space(12.0);
                    }
                    if ui.color_edit_button_srgb(&mut self.theme_edit.accent).changed() {
                        self.guardar_tema();
                    }
                });
                ui.add_space(12.0);
                ui.label(RichText::new("COLOR DE ICONOS Y SILUETAS").strong().color(theme::texto()));
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Los iconos siguen el acento").strong().color(theme::texto()));
                        ui.small("Como en el diseño de Gemini. Apágalo para elegir su color aparte.");
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mut siguen = self.theme_edit.iconos_siguen_acento;
                        if vortex::interruptor(ui, &mut siguen) {
                            self.theme_edit.iconos_siguen_acento = siguen;
                            self.guardar_tema();
                        }
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    for (nombre, color) in theme::ACENTOS {
                        let elegido = !self.theme_edit.iconos_siguen_acento
                            && self.theme_edit.icono_acento == color;
                        let boton = egui::Button::new(if elegido { "✓" } else { " " })
                            .fill(Color32::from_rgb(color[0], color[1], color[2])).rounding(20.0);
                        if ui.add_sized(Vec2::splat(36.0), boton).on_hover_text(nombre).clicked() {
                            self.theme_edit.icono_acento = color;
                            self.theme_edit.iconos_siguen_acento = false;
                            self.guardar_tema();
                        }
                    }
                    if ui.color_edit_button_srgb(&mut self.theme_edit.icono_acento).changed() {
                        self.theme_edit.iconos_siguen_acento = false;
                        self.guardar_tema();
                    }
                });
                ui.small("El icono de Khaos (khos.svg) se mantiene intacto; esto solo colorea los iconos de la interfaz.");
                ui.add_space(10.0);
                ui.label(RichText::new("OTROS TEMAS").strong().color(theme::texto()));
                ui.horizontal_wrapped(|ui| {
                    for estilo in [theme::EstiloTema::Neon, theme::EstiloTema::Pulso, theme::EstiloTema::Voltio] {
                        if tarjeta_tema(ui, estilo, self.theme_edit.estilo == estilo) {
                            self.theme_edit = self.theme_edit.con_estilo(estilo);
                            self.guardar_tema();
                        }
                    }
                });
                for (titulo, descripcion, valor) in [
                    ("Sincronizar acento con RGB", "Adapta el acento visual al color actual de los periféricos", &mut self.sync_acento_rgb),
                    ("Banner RGB en inicio", "Muestra la barra de efectos globales en la pantalla principal", &mut self.banner_rgb),
                    ("Barra lateral flotante", "Mantiene el dock izquierdo separado de los bordes", &mut self.barra_flotante),
                ] {
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(titulo).strong().color(theme::texto()));
                            ui.small(descripcion);
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            vortex::interruptor(ui, valor);
                        });
                    });
                }
                if self.sync_acento_rgb && self.theme_edit.accent != self.luz_ajuste.color {
                    // Solo refleja el color elegido en Iluminación.
                    ui.small("El acento seguirá el color de Iluminación al guardar colores.");
                }
            });
            });
            ui.add_space(18.0);
            ui.allocate_ui_with_layout(Vec2::new((ancho_total - 18.0) * 0.43, 700.0),
                egui::Layout::top_down(egui::Align::LEFT), |ui| {
                tarjeta_inset(ui, 24.0, |ui| {
                    titulo_tarjeta(ui, idiomas::t("idioma_escala"));
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        for idioma in idiomas::Idioma::ALL {
                            if vortex::pastilla_elegible(ui, idioma.nombre(), idiomas::actual() == idioma) {
                                if let Err(e) = idiomas::guardar(idioma) {
                                    self.notice = Some((false, e));
                                }
                            }
                        }
                    });
                    ui.add_space(10.0);
                    ui.label(format!("Escala UI: {}% (1080p / 1440p)", self.theme_edit.densidad));
                    if ui.add(egui::Slider::new(&mut self.theme_edit.densidad, 75..=175).show_value(false)).changed() {
                        theme::set(self.theme_edit);
                    }
                    ui.horizontal(|ui| {
                        for marca in ["75%", "100%", "125%", "150%", "175%"] {
                            ui.label(RichText::new(marca).size(11.0).color(theme::muted()));
                            ui.add_space(38.0);
                        }
                    });
                });
                ui.add_space(14.0);
                tarjeta_inset(ui, 24.0, |ui| {
                    titulo_tarjeta(ui, idiomas::t("sistema_linux"));
                    ui.label(RichText::new("Permisos y servicio de bajo nivel").color(theme::muted()));
                    let udev = std::path::Path::new("/etc/udev/rules.d").read_dir()
                        .map(|mut d| d.any(|e| e.map(|e| e.file_name().to_string_lossy().contains("khaos")
                            || e.file_name().to_string_lossy().contains("openrgb")
                            || e.file_name().to_string_lossy().contains("ratbag")).unwrap_or(false)))
                        .unwrap_or(false);
                    let hidraw = std::path::Path::new("/dev").read_dir()
                        .map(|d| d.filter_map(|e| e.ok())
                            .any(|e| e.file_name().to_string_lossy().starts_with("hidraw")))
                        .unwrap_or(false);
                    for (ok, titulo, descripcion) in [
                        (udev, "Reglas udev", if udev { "Reglas de Khaos/OpenRGB/libratbag encontradas" } else { "Sin verificar: no se encontraron reglas conocidas" }),
                        (hidraw, "Acceso /dev/hidraw", if hidraw { "Hay dispositivos hidraw en el sistema" } else { "Sin lectura: no hay hidraw visible" }),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(if ok { "✓" } else { "○" })
                                .color(if ok { theme::correcto() } else { theme::advertencia() }).size(18.0));
                            ui.vertical(|ui| {
                                ui.label(RichText::new(titulo).strong().color(theme::texto()));
                                ui.small(descripcion);
                            });
                        });
                    }
                    ui.small("Sin daemon propio ni latencias inventadas: Khaos usa las herramientas abiertas del sistema como programas externos.");
                });
            });
        });
        ui.add_space(14.0);
        // Créditos y colaboración visibles en la app.
        tarjeta(ui, |ui| {
            titulo_tarjeta(ui, "Créditos y colaboración");
            ui.label("Khaos se apoya en proyectos abiertos reales. Cada uno se cita con su autor, su repositorio y su licencia; el código GPL se usa como programa externo, nunca pegado. Solo se adapta a Rust código con licencia compatible.");
            ui.add_space(8.0);
            for (proyecto, autor, url, licencia, uso) in [
                ("libratbag / Piper", "Comunidad libratbag", "https://github.com/libratbag/libratbag", "MIT / GPL-2.0-or-later", "Ratones: DPI, botones y perfiles onboard"),
                ("OpenRGB", "Adam Honse (CalcProgrammer1) y comunidad", "https://gitlab.com/CalcProgrammer1/OpenRGB", "GPL-2.0-or-later", "RGB de dispositivos y placas"),
                ("HeadsetControl", "Tim Jonas (Sapd) y comunidad", "https://github.com/Sapd/HeadsetControl", "GPL-3.0", "Auriculares: batería, luces y retorno"),
                ("Solaar", "Comunidad Solaar", "https://github.com/pwr-Solaar/Solaar", "GPL-2.0-or-later", "Logitech inalámbrico HID++"),
                ("OpenRazer", "Comunidad OpenRazer", "https://github.com/openrazer/openrazer", "GPL-2.0", "Razer en Linux (vía externa)"),
                ("ckb-next", "Comunidad ckb-next", "https://github.com/ckb-next/ckb-next", "GPL-2.0", "Corsair en Linux (vía externa)"),
                ("liquidctl", "Comunidad liquidctl", "https://github.com/liquidctl/liquidctl", "GPL-3.0", "Refrigeración y controladores (vía externa)"),
                ("egui / eframe", "Emil Ernerfeldt y comunidad", "https://github.com/emilk/egui", "MIT OR Apache-2.0", "Interfaz nativa en Rust"),
            ] {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(proyecto);
                    ui.label(format!("· {autor} · {licencia} · {uso}"));
                    ui.hyperlink_to("Repositorio", url);
                });
            }
            ui.add_space(6.0);
            ui.small("¿Quieres colaborar? Aporta tu dispositivo a la biblioteca, una plantilla de macro o un tema: en el README del repositorio de Khaos está cómo hacerlo. Gracias a todas las comunidades citadas.");
        });
        ui.add_space(18.0);
    }

    pub(crate) fn vortex_macros(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, busy: bool) {
        // Tres columnas 27 % / 45 % / resto con hueco de 16, tarjetas
        // de radio 16 e inset 20, títulos de 17 px, buscador de 34 px
        // y filas de 44 px radio 10. Especificación 0.6.4.
        let ancho_total = ui.available_width();
        ui.horizontal_top(|ui| {
            // BIBLIOTECA
            ui.allocate_ui_with_layout(Vec2::new(ancho_total * 0.27, 700.0),
                egui::Layout::top_down(egui::Align::LEFT), |ui| {
                tarjeta(ui, |ui| {
                    titulo_tarjeta_tamano(ui, idiomas::t("biblioteca"), 17.0);
                    ui.label(RichText::new(format!("Macros guardadas ({})", self.macros.len())).color(theme::muted()));
                    ui.add_sized(Vec2::new(ui.available_width(), 34.0),
                        egui::TextEdit::singleline(&mut self.macro_busqueda)
                            .hint_text("Buscar macro…").desired_width(f32::INFINITY));
                    ui.separator();
                    let busqueda = self.macro_busqueda.to_lowercase();
                    let mut elegir = None;
                    for (i, m) in self.macros.iter().enumerate() {
                        if !busqueda.is_empty() && !m.name.to_lowercase().contains(&busqueda) { continue; }
                        let elegido = self.macro_seleccion == Some(i);
                        // Fila de 44 px radio 10; elegida: acento alfa
                        // 34, borde de 1,5 en acento y punto de 4 px.
                        let (rect, hit) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 44.0), Sense::click());
                        let p = ui.painter_at(rect);
                        if elegido {
                            p.rect_filled(rect, 10.0, vortex::alpha(theme::accent(), 34));
                            p.rect_stroke(rect, 10.0, Stroke::new(1.5_f32, theme::accent()));
                        } else {
                            p.rect_filled(rect, 10.0, vortex::alpha(theme::card_inner(), 160));
                            p.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, theme::borde()));
                        }
                        p.circle_filled(Pos2::new(rect.min.x + 16.0, rect.center().y), 2.0,
                            if elegido { theme::accent() } else { theme::muted() });
                        p.text(Pos2::new(rect.min.x + 28.0, rect.center().y),
                            egui::Align2::LEFT_CENTER, &m.name,
                            FontId::proportional(15.0), theme::texto());
                        if hit.clicked() {
                            elegir = Some(i);
                        }
                    }
                    if let Some(i) = elegir { self.macro_seleccion = Some(i); }
                    if self.macros.is_empty() {
                        ui.small("Todavía no tienes macros. Usa una plantilla de abajo o crea una nueva.");
                    }
                    ui.add_space(10.0);
                    if ui.add_sized(Vec2::new(ui.available_width(), 44.0),
                        egui::Button::new(format!("+ {}", idiomas::t("nueva_macro"))).rounding(12.0)).clicked() {
                        self.cancel_draft();
                        self.draft_name = "Nueva macro".into();
                    }
                });
            });
            ui.add_space(16.0);
            // SECUENCIA
            ui.allocate_ui_with_layout(Vec2::new(ancho_total * 0.45, 700.0),
                egui::Layout::top_down(egui::Align::LEFT), |ui| {
                tarjeta(ui, |ui| {
                    let seleccionada = self.macro_seleccion.and_then(|i| self.macros.get(i));
                    let (nombre, pasos): (String, Vec<macro_pad::Step>) = match seleccionada {
                        Some(m) => (m.name.clone(), m.actions.clone()),
                        None if !self.draft_steps.is_empty() => (self.draft_name.clone(), self.draft_steps.clone()),
                        None => ("Sin macro elegida".into(), Vec::new()),
                    };
                    titulo_tarjeta_tamano(ui, &format!("{}: {}", idiomas::t("secuencia"), nombre.to_uppercase()), 17.0);
                    ui.label(RichText::new(format!("Línea de tiempo visual · {} eventos", pasos.len())).color(theme::muted()));
                    ui.separator();
                    if pasos.is_empty() {
                        ui.label("Elige una macro de la biblioteca o una plantilla temática.");
                    }
                    for (i, paso) in pasos.iter().enumerate() {
                        if i > 0 {
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("│").color(theme::accent2()));
                            });
                        }
                        let color = if paso.emite_entrada() { theme::accent() } else { theme::accent2() };
                        ui.vertical_centered(|ui| {
                        egui::Frame::none()
                            .fill(vortex::alpha(color, 26))
                            .rounding(14.0)
                            .stroke(Stroke::new(1.4_f32, color))
                            .inner_margin(12.0)
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width() * 0.78);
                                ui.horizontal(|ui| {
                                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                                    vortex::icono_macro(ui.painter(), rect, color);
                                    ui.label(RichText::new(paso.label()).size(16.0).strong().color(theme::texto()));
                                });
                            });
                        });
                    }
                    // Selector visual de puntos de ratón sobre rejilla.
                    ui.add_space(12.0);
                    ui.label(RichText::new("Selector visual de puntos del ratón").strong().color(theme::texto()));
                    ui.small("Toca la rejilla para añadir un clic en ese punto (% de la pantalla) al borrador. «Clic aquí y clic allí»: añade dos puntos.");
                    let (rect, hit) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 150.0), Sense::click());
                    let p = ui.painter_at(rect);
                    p.rect_filled(rect, 14.0, vortex::alpha(theme::bg(), 220));
                    p.rect_stroke(rect, 14.0, Stroke::new(1.2_f32, theme::borde()));
                    for i in 1..4 {
                        let x = rect.min.x + rect.width() * i as f32 / 4.0;
                        let y = rect.min.y + rect.height() * i as f32 / 4.0;
                        p.line_segment([Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)],
                            Stroke::new(1.0_f32, vortex::alpha(theme::texto(), 28)));
                        p.line_segment([Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)],
                            Stroke::new(1.0_f32, vortex::alpha(theme::texto(), 28)));
                    }
                    // Puntos ya en el borrador/selección.
                    let mut numero = 0;
                    for paso in &pasos {
                        if let macro_pad::Step::Raton { x, y, .. } = paso {
                            numero += 1;
                            let centro = Pos2::new(rect.min.x + rect.width() * *x as f32 / 100.0,
                                rect.min.y + rect.height() * *y as f32 / 100.0);
                            p.circle_filled(centro, 13.0, theme::accent());
                            p.circle_stroke(centro, 13.0, Stroke::new(2.0_f32, Color32::WHITE));
                            p.text(centro, egui::Align2::CENTER_CENTER, numero.to_string(),
                                FontId::proportional(13.0), Color32::WHITE);
                        }
                    }
                    if hit.clicked() {
                        if let Some(pos) = hit.interact_pointer_pos() {
                            let x = (((pos.x - rect.min.x) / rect.width()) * 100.0).round().clamp(0.0, 100.0) as u8;
                            let y = (((pos.y - rect.min.y) / rect.height()) * 100.0).round().clamp(0.0, 100.0) as u8;
                            if self.draft_steps.len() < macro_pad::MAX_STEPS {
                                if self.draft_name.trim().is_empty() { self.draft_name = "Clic aquí y clic allí".into(); }
                                self.draft_steps.push(macro_pad::Step::Raton { x, y, clic: true });
                                self.macro_seleccion = None;
                                self.notice = Some((true, format!("Punto añadido al borrador: clic en ({x} %, {y} %). Guarda la macro abajo.")));
                            }
                        }
                    }
                });
            });
            ui.add_space(16.0);
            // PROPIEDADES Y GRABACIÓN (el resto del ancho)
            ui.allocate_ui_with_layout(Vec2::new((ancho_total * 0.28 - 32.0).max(220.0), 700.0),
                egui::Layout::top_down(egui::Align::LEFT), |ui| {
                tarjeta(ui, |ui| {
                    titulo_tarjeta_tamano(ui, idiomas::t("propiedades_grabacion"), 17.0);
                    ui.add_space(8.0);
                    ui.label(idiomas::t("grabar_macro"));
                    let grabar = egui::Button::new(RichText::new(format!("● {}", idiomas::t("grabar_macro"))).color(Color32::WHITE))
                        .fill(theme::mezcla(theme::card(), theme::peligro(), 0.22)).stroke(Stroke::new(1.5_f32, theme::peligro())).rounding(14.0);
                    if ui.add_sized(Vec2::new(ui.available_width(), 52.0), grabar).clicked() {
                        self.notice = Some((false,
                            "Sin verificar: grabar teclas y clics del sistema no tiene vía confirmada en Wayland. Crea la macro con plantillas, pasos de tecla o el selector visual de puntos.".into()));
                    }
                    ui.small("Presiona para capturar teclas y clics (vía no verificada en Wayland; se dice claro, no se finge).");
                    ui.separator();
                    ui.label(RichText::new("MODO DE REPETICIÓN").strong().color(theme::muted()));
                    ui.horizontal_wrapped(|ui| {
                        for (i, etiqueta) in ["Una vez", "Mantener", "Alternar"].into_iter().enumerate() {
                            if vortex::pastilla_elegible(ui, etiqueta, self.macro_repeticion == i as u8) {
                                self.macro_repeticion = i as u8;
                            }
                        }
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Guardar en memoria integrada").strong().color(theme::texto()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            vortex::interruptor(ui, &mut self.macro_memoria_integrada);
                        });
                    });
                    ui.small("En el ratón va por libratbag con doble confirmación en la sección Ratón; en auriculares no hay botones de macro: acciones rápidas en Auriculares.");
                    ui.add_space(10.0);
                    ui.label(RichText::new("Asignar a un dispositivo conectado").strong().color(theme::texto()));
                    let destinos = [
                        (universal::Tipo::Raton, Page::Mouse),
                        (universal::Tipo::Teclado, Page::Keyboard),
                        (universal::Tipo::Auriculares, Page::Headset),
                    ];
                    let mut ir_a = None;
                    for (tipo, pagina) in destinos {
                        let (nombre, subtitulo, conectado) = self.nombre_conectado(tipo);
                        let etiqueta = if conectado {
                            format!("{nombre}\n{subtitulo}")
                        } else {
                            format!("{}: sin conectar (Sin lectura)", tipo.label())
                        };
                        if ui.add_enabled(conectado, egui::Button::new(etiqueta).rounding(12.0))
                            .clicked() {
                            ir_a = Some(pagina);
                        }
                    }
                    if self.inventario.is_none() {
                        ui.small("Busca dispositivos en Catálogo para ver aquí sus nombres reales.");
                    }
                    if let Some(pagina) = ir_a { self.page = pagina; }
                    if vortex::boton_degradado(ui, idiomas::t("asignar_dispositivo"), ui.available_width()) {
                        self.page = Page::Mouse;
                    }
                    ui.add_space(10.0);
                    // Ejecutar la seleccionada, con confirmación si emite entrada.
                    if let Some(m) = self.macro_seleccion.and_then(|i| self.macros.get(i)).cloned() {
                        let emite = m.actions.iter().any(|p| p.emite_entrada());
                        if emite {
                            ui.checkbox(&mut self.macro_confirmar_entrada,
                                "Confirmo que emita teclas/clics reales (ydotool, «Sin verificar»)");
                        }
                        let puede = !busy && (!emite || self.macro_confirmar_entrada);
                        if ui.add_enabled(puede, accent_button("Ejecutar macro elegida")).clicked() {
                            self.macro_confirmar_entrada = false;
                            self.run(ctx, move || ResultJob::Macro(macro_pad::run(m)));
                        }
                    }
                });
            });
        });
        ui.add_space(16.0);
        // Plantillas temáticas fáciles.
        tarjeta(ui, |ui| {
            titulo_tarjeta(ui, "Plantillas de macros por temática");
            ui.label(RichText::new("Un montón de macros fáciles, listas para usar y editar. «Usar» la copia a tu biblioteca; las que emiten teclas o clics piden confirmación al ejecutar.")
                .color(theme::muted()));
            ui.horizontal_wrapped(|ui| {
                for tematica in plantillas::TEMATICAS {
                    let elegido = self.plantilla_tematica == tematica;
                    let boton = egui::Button::new(RichText::new(tematica)
                        .color(if elegido { Color32::WHITE } else { theme::texto() }))
                        .fill(if elegido { theme::accent() } else { vortex::alpha(theme::texto(), 14) })
                        .rounding(14.0);
                    if ui.add(boton).clicked() { self.plantilla_tematica = tematica.to_string(); }
                }
            });
            ui.add_space(10.0);
            let lista: Vec<_> = plantillas::PLANTILLAS.iter()
                .filter(|p| p.tematica == self.plantilla_tematica).collect();
            for fila in lista.chunks(3) {
                ui.columns(3, |columnas| {
                    for (i, plantilla) in fila.iter().enumerate() {
                        tarjeta(&mut columnas[i], |ui| {
                            ui.horizontal(|ui| {
                                let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                                vortex::icono_macro(ui.painter(), rect, theme::accent());
                                ui.label(RichText::new(plantilla.nombre).size(16.0).strong().color(theme::texto()));
                            });
                            ui.small(plantilla.descripcion);
                            ui.small(plantilla.a_macro().actions.iter().map(|p| p.label())
                                .collect::<Vec<_>>().join(" → "));
                            if plantilla.emite_entrada() {
                                ui.small(RichText::new("Emite teclas/clics: confirmación al ejecutar.").color(theme::advertencia()));
                            }
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("Usar plantilla").clicked() {
                                    let m = plantilla.a_macro();
                                    if self.macros.iter().any(|x| x.name == m.name) {
                                        self.notice = Some((false, format!("Ya tienes una macro llamada «{}».", m.name)));
                                    } else if self.macros.len() >= 32 {
                                        self.notice = Some((false, "Biblioteca llena (32 macros).".into()));
                                    } else {
                                        let mut next = self.macros.clone();
                                        next.push(m);
                                        match macro_pad::save(&next) {
                                            Ok(()) => {
                                                self.macro_seleccion = Some(next.len() - 1);
                                                self.macros = next;
                                                self.notice = Some((true, format!("Plantilla «{}» añadida a tu biblioteca.", plantilla.nombre)));
                                            }
                                            Err(e) => self.notice = Some((false, e)),
                                        }
                                    }
                                }
                                if ui.button("Editar como borrador").clicked() {
                                    let m = plantilla.a_macro();
                                    self.draft_name = m.name;
                                    self.draft_steps = m.actions;
                                    self.editing = None;
                                    self.macro_seleccion = None;
                                }
                            });
                        });
                    }
                });
                ui.add_space(10.0);
            }
        });
        ui.add_space(18.0);
    }
}
