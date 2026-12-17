mod hardware;
mod charge;
mod battery_voice;
mod macro_pad;
mod extras;
mod rgb;
mod timeline;
mod photos;
mod theme;
use eframe::egui::{
    self, Align, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2,
};
use hardware::Devices;
use std::sync::mpsc::{self, Receiver};


#[derive(Copy, Clone, PartialEq)]
enum Page {
    Home,
    Mouse,
    Headset,
    Keyboard,
    Macros,
    Updates,
    Ajustes,
}

enum ResultJob {
    Rgb(Result<String, String>),
    Status(Devices, Vec<String>),
    Control(Result<String, String>, Devices),
    Updates(Result<Vec<String>, String>),
    Macro(Result<String, String>),
    Charge(Option<charge::Reading>, Option<charge::Reading>, bool),
}

struct Panel {
    tower_ready: bool,
    timeline: timeline::Editor,
    show_timeline: bool,
    thumb_status: Option<&'static str>,
    tower_color: [u8; 3],
    page: Page,
    devices: Devices,
    packages: Vec<String>,
    result: Option<Receiver<ResultJob>>,
    notice: Option<(bool, String)>,
    available: Option<Vec<String>>,
    dpi: u32,
    sidetone: u8,
    smoke: bool,
    next_charge: std::time::Instant,
    extras: extras::Extras,
    macros: Vec<macro_pad::Macro>,
    macro_error: Option<String>,
    draft_name: String,
    draft_steps: Vec<macro_pad::Step>,
    draft_action: macro_pad::Action,
    draft_command: String,
    editing: Option<usize>,
    theme_edit: theme::Theme,
    mouse_photo: Option<egui::TextureHandle>,
    headset_photo: Option<egui::TextureHandle>,
    keyboard_photo: Option<egui::TextureHandle>,
}

impl Panel {
    fn new(cc: &eframe::CreationContext<'_>, smoke: bool) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = theme::bg();
        visuals.override_text_color = Some(Color32::from_rgb(234, 241, 247));
        visuals.selection.bg_fill = Color32::from_rgb(32, 79, 81);
        cc.egui_ctx.set_visuals(visuals);
        let (macros, macro_error) = match macro_pad::load() { Ok(m) => (m, None), Err(e) => (Vec::new(),Some(e)) };
        let mut panel = Self {
            tower_ready: false,
            timeline: timeline::Editor::from_disk(),
            show_timeline: false,
            thumb_status: None,
            tower_color: [32, 215, 187],
            page: Page::Home,
            devices: Devices::default(),
            packages: Vec::new(),
            result: None,
            notice: theme::load().err().map(|e| (false, e)),
            available: None,
            dpi: 800,
            sidetone: 0,
            smoke,
            next_charge: std::time::Instant::now() + std::time::Duration::from_secs(30),
            extras: extras::read(),
            macros,
            macro_error,
            draft_name: String::new(),
            draft_steps: Vec::new(),
            draft_action: macro_pad::Action::CloudTerm,
            draft_command: String::new(),
            editing: None,
            theme_edit: theme::current(),
            mouse_photo: photos::texture(&cc.egui_ctx, "logitech/g502-x-plus", photos::MOUSE),
            keyboard_photo: photos::texture(&cc.egui_ctx, "newskill/serike-v2", photos::KEYBOARD),
            headset_photo: photos::texture(&cc.egui_ctx, "logitech/g733", photos::HEADSET),
        };
        panel.run(&cc.egui_ctx, || {
            ResultJob::Status(hardware::devices(), hardware::packages())
        });
        panel
    }

    fn cancel_draft(&mut self) {
        self.draft_name.clear();
        self.draft_steps.clear();
        self.draft_command.clear();
        self.editing = None;
    }

    fn run(&mut self, ctx: &egui::Context, job: impl FnOnce() -> ResultJob + Send + 'static) {
        if self.result.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(job());
            ctx.request_repaint();
        });
        self.result = Some(rx);
        self.notice = None;
    }

    fn collect(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.result else { return };
        let job = match rx.try_recv() {
            Ok(j) => j,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => {
                self.result = None;
                self.notice = Some((false, "La operación no terminó.".into()));
                return;
            }
        };
        self.result = None;
        match job {
            ResultJob::Rgb(r) => {
                self.tower_ready = r.is_ok();
                self.notice = Some(outcome(r));
            }
            ResultJob::Status(d, p) => {
                if let Some(n) = d.dpi {
                    self.dpi = n;
                }
                self.devices = d;
                self.extras = extras::read();
                self.packages = p;
                if self.smoke {
                    println!("KHOS_NATIVE_UI_READY {:?}", self.devices);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            ResultJob::Control(r, d) => {
                self.devices = d;
                self.notice = Some(outcome(r));
            }
            ResultJob::Macro(r) => self.notice = Some(outcome(r)),
            ResultJob::Charge(h,m,p) => {
                self.devices.powerplay_usb = p;
                self.devices.headset_online = h.is_some();
                self.devices.headset_charge = h.unwrap_or_default();
                self.devices.headset = self.devices.headset_charge.level;
                if let Some(r) = m {
                    if self.devices.mouse_charge.state != charge::State::Conflict || self.devices.mouse_charge.level != r.level {
                        self.devices.mouse_charge = r;
                    }
                    self.devices.mouse_online = true;
                    self.devices.mouse = r.level;
                } else if self.devices.mouse_charge.source == "Linux HID++" {
                    self.devices.mouse = None;
                    self.devices.mouse_charge = charge::Reading::default();
                    self.devices.mouse_online = self.devices.dpi.is_some();
                }
            }
            ResultJob::Updates(r) => match r {
                Ok(items) => {
                    let msg = if items.is_empty() {
                        "No hay actualizaciones para estas herramientas."
                    } else {
                        "Hay actualizaciones disponibles."
                    };
                    self.notice = Some((true, msg.into()));
                    self.available = Some(items);
                }
                Err(e) => self.notice = Some((false, e)),
            },
        }
    }

    fn display(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let busy = self.result.is_some();
        match self.page {
            Page::Home => {
                title(
                    ui,
                    "Mis dispositivos",
                    "Tus periféricos y el RGB de TITAN, en un solo panel.",
                );
                let compact = ui.available_width() < 560.0;
                let mut devices = |ui: &mut egui::Ui, w: f32, page| {
                    let mouse = page == Page::Mouse;
                    let (name, what, on, battery, state) = if mouse {
                        (
                            "G502 X PLUS",
                            "RATÓN LIGHTSPEED",
                            self.devices.mouse_online,
                            self.devices.mouse,
                            self.devices.mouse_charge.state,
                        )
                    } else {
                        (
                            "G733",
                            "AURICULARES LIGHTSPEED",
                            self.devices.headset_online,
                            self.devices.headset,
                            self.devices.headset_charge.state,
                        )
                    };
                    let photo = if mouse {
                        self.mouse_photo.as_ref()
                    } else {
                        self.headset_photo.as_ref()
                    };
                    if device_tile(ui, w, name, what, on, battery, state, photo) {
                        self.page = page;
                    }
                };
                if compact {
                    let w = ui.available_width();
                    devices(ui, w, Page::Mouse);
                    ui.add_space(12.0);
                    devices(ui, w, Page::Headset);
                } else {
                    let w = (ui.available_width() - 13.0) / 2.0;
                    ui.horizontal(|ui| {
                        devices(ui, w, Page::Mouse);
                        ui.add_space(5.0);
                        devices(ui, w, Page::Headset);
                    });
                }
                ui.add_space(16.0);
                if ui.button("Personalizar el escritorio · Temas TITAN").clicked() {
                    let result = std::process::Command::new("/usr/bin/gtk-launch")
                        .arg("org.titan.SelectorTemas")
                        .spawn();
                    match result {
                        Ok(mut child) => { std::thread::spawn(move || { let _ = child.wait(); }); }
                        Err(_) => self.notice = Some((false,"No se pudo abrir el selector de temas.".into())),
                    }
                }
                ui.add_space(10.0);
                box_frame().show(ui, |ui| {
                    ui.heading("Newskill Serike V2");
                    ui.label(if self.extras.keyboard { "Teclado detectado por USB." } else { "No se detecta el teclado." });
                    if ui.button("Ver teclado y atajos RGB").clicked() { self.page = Page::Keyboard; }
                });
                ui.add_space(10.0);
                box_frame().show(ui, |ui| {
                    ui.heading("RGB de la torre");
                    ui.label(self.extras.board.as_deref().unwrap_or("Placa no identificada"));
                    if self.extras.tower {
                        ui.label("Controlador USB ITE 048d:5702 detectado.");
                        ui.label(RichText::new("Solo para las luces conectadas a la placa. No toca firmware ni ventiladores.").color(theme::muted()));
                        if ui.add_enabled(!busy, egui::Button::new("Comprobar control RGB")).clicked() {
                            self.run(ctx, || ResultJob::Rgb(rgb::detect()));
                        }
                        if self.tower_ready {
                            ui.horizontal(|ui| {
                                ui.label("Color de la torre");
                                ui.color_edit_button_srgb(&mut self.tower_color);
                                if ui.add_enabled(!busy, accent_button("Aplicar color")).clicked() {
                                    let color = self.tower_color;
                                    self.run(ctx, move || ResultJob::Rgb(rgb::apply(color)));
                                }
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Paletas");
                                for (i, c) in theme::presets().into_iter().enumerate() {
                                    let r = ui
                                        .add(egui::Button::new("   ").fill(Color32::from_rgb(c[0], c[1], c[2])))
                                        .on_hover_text("Clic para usar. Clic derecho para quitar.");
                                    if r.clicked() { self.tower_color = c; }
                                    if r.secondary_clicked() {
                                        let mut p = theme::presets();
                                        p.remove(i);
                                        if let Err(e) = guardar_paletas(p) { self.notice = Some((false, e)); }
                                    }
                                }
                                if ui.add_enabled(theme::presets().len() < theme::MAX_PRESETS, egui::Button::new("Guardar color actual")).clicked() {
                                    let mut p = theme::presets();
                                    p.push(self.tower_color);
                                    if let Err(e) = guardar_paletas(p) { self.notice = Some((false, e)); }
                                }
                            });
                        }
                    } else { ui.label("No se detectó el controlador USB ITE de TITAN."); }
                });
            }
            Page::Mouse => {
                title(ui, "G502 X PLUS", "SENSIBILIDAD DEL RATÓN");
                box_frame().show(ui, |ui| {
                    ui.set_min_width((ui.available_width() - 35.0).max(0.0));
                    ui.label(format!(
                        "Batería {}   ·   Intervalo {}",
                        battery(self.devices.mouse),
                        self.devices.rate.as_deref().unwrap_or("sin lectura")
                    ));
                    ui.label(format!("{}{}", self.devices.mouse_charge.state.label(), reading_source(self.devices.mouse_charge)));
                    ui.small(if self.devices.powerplay_usb {
                        "POWERPLAY identificado como dispositivo USB. El estado de carga corresponde al ratón."
                    } else {
                        "POWERPLAY no identificado como dispositivo USB. El estado que ves es el que informa el ratón."
                    });
                    ui.label(format!(
                        "PPP detectados: {}",
                        self.devices
                            .dpi
                            .map(|n| n.to_string())
                            .unwrap_or("Sin lectura".into())
                    ));
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.label("Nueva sensibilidad");
                        ui.add(
                            egui::DragValue::new(&mut self.dpi)
                                .range(100..=25600)
                                .speed(50)
                                .suffix(" PPP"),
                        );
                        if ui
                            .add_enabled(
                                !busy
                                    && self.devices.dpi.is_some()
                                    && hardware::valid_dpi(self.dpi),
                                accent_button("Aplicar"),
                            )
                            .clicked()
                        {
                            let dpi = self.dpi;
                            self.run(ctx, move || {
                                ResultJob::Control(hardware::set_dpi(dpi), hardware::devices())
                            });
                        }
                    });
                    ui.label(
                        RichText::new(
                            "Solo incrementos de 50 PPP. KHOS no cambia el perfil interno.",
                        )
                        .color(theme::muted()),
                    );
                });
                ui.add_space(14.0);
                box_frame().show(ui, |ui| {
                    ui.heading("Identificar un botón del ratón");
                    ui.label("Coloca el puntero sobre el recuadro y pulsa el botón del pulgar una vez. No se asignará una macro ni se cambiarán los DPI.");
                    let (rect, hit)=ui.allocate_exact_size(egui::vec2(ui.available_width(),62.0),egui::Sense::hover());
                    ui.painter().rect_filled(rect,7.0,if hit.hovered(){ theme::nav() } else { theme::bg() });
                    if hit.hovered() && ui.input(|i| i.focused) {
                        let found=ui.input(|i| [
                            (egui::PointerButton::Extra1,"Botón extra 1"),
                            (egui::PointerButton::Extra2,"Botón extra 2"),
                            (egui::PointerButton::Primary,"Botón principal"),
                            (egui::PointerButton::Secondary,"Botón secundario"),
                            (egui::PointerButton::Middle,"Botón central"),
                        ].into_iter().find(|(b,_)|i.pointer.button_pressed(*b)).map(|(_,label)|label));
                        if found.is_some() { self.thumb_status=found; }
                    }
                    ui.painter().text(rect.center(),egui::Align2::CENTER_CENTER,
                        self.thumb_status.unwrap_or("Esperando un clic en este recuadro"),
                        egui::FontId::proportional(14.0),theme::accent());
                    if ui.button("Limpiar lectura").clicked() { self.thumb_status=None; }
                    ui.small("La prueba solo escucha dentro de esta ventana. Si no se registra nada, el botón puede seguir reservado al cambio de DPI.");
                });
            }
            Page::Headset => {
                title(ui, "G733", "RETORNO DE MICRÓFONO E ILUMINACIÓN");
                box_frame().show(ui, |ui| {
                    ui.set_min_width((ui.available_width() - 35.0).max(0.0));
                    ui.label(format!("Batería: {} · {}{}", battery(self.devices.headset),
                        self.devices.headset_charge.state.label(), reading_source(self.devices.headset_charge)));
                    if let Some(n) = self.devices.headset_charge.eta_minutes {
                        ui.small(format!("Tiempo estimado hasta carga completa: {n} min."));
                    }
                    if ui.add_enabled(!busy, egui::Button::new("Escuchar batería")).clicked() {
                        self.run(ctx, || {
                            let devices = hardware::devices();
                            let result = battery_voice::announce(devices.headset_charge);
                            ResultJob::Control(result, devices)
                        });
                    }
                    ui.small("El aviso indica si está cargando o si tiene un 20 % o menos. Solo suena al pulsar el botón.");
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.add(egui::Slider::new(&mut self.sidetone, 0..=128).text("Retorno"));
                        if ui
                            .add_enabled(
                                !busy && self.devices.headset_online,
                                accent_button("Enviar nivel"),
                            )
                            .clicked()
                        {
                            let n = self.sidetone;
                            self.run(ctx, move || {
                                ResultJob::Control(
                                    hardware::set_headset(Some(n), None),
                                    hardware::devices(),
                                )
                            });
                        }
                    });
                    ui.label(
                        RichText::new("El controlador no permite leer el nivel actual del G733.")
                            .color(theme::muted()),
                    );
                    ui.add_space(9.0);
                    ui.horizontal(|ui| {
                        for (text, on) in [("Encender luces", true), ("Apagar luces", false)] {
                            if ui
                                .add_enabled(
                                    !busy && self.devices.headset_online,
                                    egui::Button::new(text),
                                )
                                .clicked()
                            {
                                self.run(ctx, move || {
                                    ResultJob::Control(
                                        hardware::set_headset(None, Some(on)),
                                        hardware::devices(),
                                    )
                                });
                            }
                        }
                    });
                });
            }
            Page::Keyboard => {
                title(ui, "Serike V2", "TECLADO NEWSKILL");
                box_frame().show(ui, |ui| {
                    ui.label(if self.extras.keyboard { "●  Conectado por USB" } else { "○  No se detecta por USB" });
                    if let Some(photo) = self.keyboard_photo.as_ref() {
                        let size = photo.size_vec2();
                        let scale = (ui.available_width()/size.x).min(1.0);
                        ui.image((photo.id(),size*scale));
                        ui.small("Imagen oficial; acabado negro de referencia.");
                    }
                    ui.separator();
                    ui.heading("Iluminación desde el teclado");
                    for (keys, description) in [
                        ("Fn + Insert", "Cambiar el efecto RGB"),
                        ("Fn + Supr", "Cambiar el color fijo"),
                        ("Fn + Fin", "Seleccionar iluminación fija")
                    ] {
                        ui.horizontal_wrapped(|ui| { ui.code(keys); ui.label(description); });
                    }
                    ui.label(RichText::new("KHOS no envía cambios de RGB ni asignaciones de teclas al Serike.").color(theme::muted()));
                    ui.hyperlink_to("Manual oficial de Newskill", "https://cdn.shopify.com/s/files/1/0986/3498/9907/files/SerikeV2_Manual-231005-a.pdf?v=1759402890");
                });
            }
            Page::Macros => {
                title(ui, "Macros", "PERSONALIZAR EN KHOS");
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.show_timeline,false,"Acciones de escritorio");
                    ui.selectable_value(&mut self.show_timeline,true,"Editor de ratón y teclado");
                });
                ui.add_space(12.0);
                if self.show_timeline {
                    box_frame().show(ui, |ui| self.timeline.panel(ui,ctx));
                    return;
                }
                let mut run = None;
                let mut remove = None;
                let mut edit = None;
                box_frame().show(ui, |ui| {
                    if self.macros.is_empty() { ui.label("Todavía no tienes secuencias guardadas."); }
                    for (i, m) in self.macros.iter().enumerate() {
                        ui.horizontal_wrapped(|ui| {
                            ui.strong(&m.name);
                            ui.label(format!("{} pasos", m.actions.len()));
                            if ui.add_enabled(!busy, egui::Button::new("Ejecutar")).clicked() { run = Some(m.clone()); }
                            if ui.add_enabled(!busy, egui::Button::new("Editar")).clicked() { edit = Some(i); }
                            if ui.add_enabled(!busy && self.macro_error.is_none(), egui::Button::new("Quitar")).clicked() { remove = Some(i); }
                        });
                        ui.small(m.actions.iter().map(|a| a.label()).collect::<Vec<_>>().join(" → "));
                    }
                });
                if let Some(i) = edit {
                    let m = self.macros[i].clone();
                    self.draft_name = m.name;
                    self.draft_steps = m.actions;
                    self.draft_command.clear();
                    self.editing = Some(i);
                    self.notice = None;
                }
                if let Some(m) = run { self.run(ctx, move || ResultJob::Macro(macro_pad::run(m))); }
                if let Some(i) = remove {
                    let mut next = self.macros.clone();
                    next.remove(i);
                    match macro_pad::save(&next) {
                        Ok(()) => {
                            self.macros = next;
                            self.cancel_draft();
                        }
                        Err(e) => self.notice = Some((false,e)),
                    }
                }
                ui.add_space(14.0);
                let editing = self.editing;
                box_frame().show(ui, |ui| {
                    ui.heading(if editing.is_some() { "Editar macro" } else { "Nueva macro" });
                    ui.label("1. Elige un ejemplo o añade pasos.   2. Guarda.   3. Pulsa Ejecutar.");
                    ui.horizontal_wrapped(|ui| {
                        for (name, steps) in [
                            ("Trabajo", vec![macro_pad::Step::Integrada(macro_pad::Action::CloudTerm), macro_pad::Step::Integrada(macro_pad::Action::Files)]),
                            ("Multimedia", vec![macro_pad::Step::Integrada(macro_pad::Action::Pause)]),
                            ("Volumen +5 %", vec![macro_pad::Step::Integrada(macro_pad::Action::Louder)]),
                        ] {
                            let label = format!("Usar ejemplo: {name}");
                            if ui.button(label).on_hover_text("Rellena el borrador sin ejecutarlo").clicked() {
                                self.draft_name = name.into();
                                self.draft_steps = steps;
                            }
                        }
                    });
                    if let Some(e) = &self.macro_error { ui.colored_label(Color32::LIGHT_RED,e); }
                    ui.add(egui::TextEdit::singleline(&mut self.draft_name).hint_text("Nombre").char_limit(45));
                    ui.horizontal_wrapped(|ui| {
                        egui::ComboBox::from_id_salt("macro_accion").selected_text(self.draft_action.label()).show_ui(ui, |ui| {
                            for action in macro_pad::Action::ALL {
                                ui.selectable_value(&mut self.draft_action, action, action.label());
                            }
                        });
                        if ui.add_enabled(self.draft_steps.len() < macro_pad::MAX_STEPS, egui::Button::new("Añadir acción")).clicked() {
                            self.draft_steps.push(macro_pad::Step::Integrada(self.draft_action));
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.draft_command).hint_text("Comando, p. ej. code ~/proyectos").char_limit(macro_pad::MAX_COMMAND_CHARS));
                        let puede = self.draft_steps.len() < macro_pad::MAX_STEPS && !self.draft_command.trim().is_empty();
                        if ui.add_enabled(puede, egui::Button::new("Añadir comando")).clicked() {
                            match macro_pad::validate_command(&self.draft_command) {
                                Ok(cmd) => {
                                    self.draft_steps.push(macro_pad::Step::Comando(cmd));
                                    self.draft_command.clear();
                                }
                                Err(e) => self.notice = Some((false, e)),
                            }
                        }
                    });
                    ui.label(RichText::new("Los comandos se ejecutan con tu usuario y sin shell: no usan tuberías ni variables. Escribe solo comandos de confianza.").color(theme::muted()).size(12.0));
                    let mut mover: Option<(usize, bool)> = None;
                    let mut quitar_paso: Option<usize> = None;
                    if self.draft_steps.is_empty() { ui.label("Sin pasos todavía."); }
                    for (i, step) in self.draft_steps.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(format!("{}. {}", i + 1, step.label()));
                            if ui.add_enabled(i > 0, egui::Button::new("↑")).clicked() { mover = Some((i, true)); }
                            if ui.add_enabled(i + 1 < self.draft_steps.len(), egui::Button::new("↓")).clicked() { mover = Some((i, false)); }
                            if ui.button("Quitar").clicked() { quitar_paso = Some(i); }
                        });
                    }
                    if let Some((i, arriba)) = mover {
                        let j = if arriba { i - 1 } else { i + 1 };
                        self.draft_steps.swap(i, j);
                    }
                    if let Some(i) = quitar_paso { self.draft_steps.remove(i); }
                    ui.horizontal(|ui| {
                        let texto = if editing.is_some() { "Guardar cambios" } else { "Guardar macro" };
                        let puede = !busy
                            && self.macro_error.is_none()
                            && !self.draft_name.trim().is_empty()
                            && !self.draft_steps.is_empty()
                            && (editing.is_some() || self.macros.len() < 32);
                        if ui.add_enabled(puede, accent_button(texto)).clicked() {
                            let mut next = self.macros.clone();
                            let nueva = macro_pad::Macro { name: self.draft_name.trim().into(), actions: self.draft_steps.clone() };
                            match editing {
                                Some(i) if i < next.len() => next[i] = nueva,
                                _ => next.push(nueva),
                            }
                            match macro_pad::save(&next) {
                                Ok(()) => {
                                    self.macros = next;
                                    self.cancel_draft();
                                    self.notice = Some((true, "Macro guardada.".into()));
                                }
                                Err(e) => self.notice = Some((false, e)),
                            }
                        }
                        if editing.is_some() && ui.button("Cancelar edición").clicked() {
                            self.cancel_draft();
                        }
                    });
                });
                ui.add_space(10.0);
                ui.label(RichText::new("Se ejecutan desde KHOS. No se asignan a teclas ni botones del hardware.").color(theme::muted()));
            }
            Page::Ajustes => {
                title(ui, "Ajustes", "COLORES DE KHOS");
                box_frame().show(ui, |ui| {
                    ui.heading("Colores de la interfaz");
                    ui.label("Los cambios se ven al momento. Pulsa Guardar para conservarlos al reabrir KHOS.");
                    ui.add_space(8.0);
                    egui::Grid::new("colores_khos").num_columns(2).spacing([18.0, 8.0]).show(ui, |ui| {
                        for (texto, color) in [
                            ("Fondo", &mut self.theme_edit.bg),
                            ("Barra lateral", &mut self.theme_edit.nav),
                            ("Tarjetas", &mut self.theme_edit.card),
                            ("Acento (botones y resaltados)", &mut self.theme_edit.accent),
                            ("Texto secundario", &mut self.theme_edit.muted),
                        ] {
                            ui.label(texto);
                            ui.color_edit_button_srgb(color);
                            ui.end_row();
                        }
                    });
                    if self.theme_edit != theme::current() {
                        theme::set(self.theme_edit);
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Guardar colores").clicked() {
                            match theme::save(self.theme_edit, &theme::presets()) {
                                Ok(()) => self.notice = Some((true, "Colores guardados.".into())),
                                Err(e) => self.notice = Some((false, e)),
                            }
                        }
                        if ui.button("Restaurar colores de fábrica").clicked() {
                            self.theme_edit = theme::DEFAULT;
                        }
                    });
                });
                ui.add_space(14.0);
                box_frame().show(ui, |ui| {
                    ui.heading("Luces de los periféricos");
                    ui.label("El color de la torre se cambia desde Dispositivos. Las luces del G733 y del G502 X Plus no tienen un método verificado en KHOS, así que no se pueden cambiar desde aquí.");
                });
            }
            Page::Updates => {
                title(ui, "Actualizaciones", "HERRAMIENTAS DE CACHYOS");
                box_frame().show(ui, |ui| {
                    ui.heading("Versiones instaladas");
                    for p in &self.packages { ui.monospace(p); }
                    ui.add_space(10.0);
                    if ui.add_enabled(!busy, accent_button("Buscar actualizaciones")).clicked() {
                        self.run(ctx, || ResultJob::Updates(hardware::updates()));
                    }
                    if let Some(items) = &self.available {
                        for p in items { ui.monospace(p); }
                    }
                    ui.label(RichText::new("Solo consulta repositorios. No instala paquetes ni cambia el kernel.").color(theme::muted()));
                    ui.separator();
                    ui.label("Firmware: no hay un método de actualización verificado para estos dispositivos.");
                });
            }
        }
        ui.add_space(14.0);
        if matches!(self.page, Page::Mouse | Page::Headset) {
            if ui.button("Abrir macros de escritorio").clicked() { self.page = Page::Macros; }
        }
        if busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Consultando…");
            });
        }
        if let Some((ok, msg)) = &self.notice {
            ui.label(RichText::new(msg).color(if *ok { theme::accent() } else { Color32::LIGHT_RED }));
        }
    }
}

fn guardar_paletas(paletas: Vec<[u8; 3]>) -> Result<(), String> {
    theme::save(theme::current(), &paletas)?;
    theme::set_presets(paletas);
    Ok(())
}

fn reading_source(reading: charge::Reading) -> String {
    if reading.source.is_empty() { String::new() } else { format!(" ({})", reading.source) }
}

fn battery(value: Option<u64>) -> String {
    value
        .map(|n| format!("{n}%"))
        .unwrap_or("sin lectura".into())
}
fn outcome(r: Result<String, String>) -> (bool, String) {
    match r {
        Ok(s) => (true, s),
        Err(s) => (false, s),
    }
}
fn box_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(theme::card())
        .rounding(10.0)
        .inner_margin(16.0)
}
fn accent_button(label: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(label).strong().color(theme::bg())).fill(theme::accent())
}
fn title(ui: &mut egui::Ui, text: &str, sub: &str) {
    ui.label(RichText::new(text).size(41.0).strong());
    ui.label(RichText::new(sub).color(theme::muted()).size(14.0));
    ui.add_space(21.0);
}

fn device_tile(
    ui: &mut egui::Ui,
    w: f32,
    name: &str,
    kind: &str,
    on: bool,
    charge: Option<u64>,
    state: charge::State,
    photo: Option<&egui::TextureHandle>,
) -> bool {
    let (rect, hit) = ui.allocate_exact_size(Vec2::new(w, 270.0), Sense::click());
    let p = ui.painter_at(rect);
    let active = hit.hovered() || hit.has_focus();
    p.rect_filled(
        rect,
        11.0,
        if active {
            Color32::from_rgb(38, 53, 61)
        } else {
            theme::card()
        },
    );
    p.rect_stroke(
        rect,
        11.0,
        Stroke::new(
            1.0_f32,
            if active {
                theme::accent()
            } else {
                Color32::from_rgb(48, 62, 70)
            },
        ),
    );
    let anchor = rect.left_top();
    let t = |x, y| anchor + Vec2::new(x, y);
    let battery_text = if on {
        format!("●  {}  ·  {}", battery(charge), state.label())
    } else {
        "○   Sin lectura".into()
    };
    p.text(
        t(18.0, 17.0),
        egui::Align2::LEFT_TOP,
        battery_text,
        FontId::proportional(14.0),
        if on { theme::accent() } else { theme::muted() },
    );
    if let Some(photo) = photo {
        let scale = (w.min(252.0) / photo.size_vec2().x).min(154.0 / photo.size_vec2().y);
        let image_rect = Rect::from_center_size(
            rect.center_top() + Vec2::new(0.0, 104.0),
            photo.size_vec2() * scale,
        );
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        p.image(photo.id(), image_rect, uv, Color32::WHITE);
        p.text(
            rect.center_top() + Vec2::new(0.0, 177.0),
            egui::Align2::CENTER_TOP,
            "Foto oficial · negro de referencia",
            FontId::proportional(11.0),
            theme::muted(),
        );
    } else {
        p.text(
            rect.center_top() + Vec2::new(0.0, 98.0),
            egui::Align2::CENTER_CENTER,
            "Imagen no disponible",
            FontId::proportional(14.0),
            theme::muted(),
        );
    }
    p.text(
        t(17.0, 194.0),
        egui::Align2::LEFT_TOP,
        kind,
        FontId::proportional(11.0),
        theme::muted(),
    );
    p.text(
        t(17.0, 209.0),
        egui::Align2::LEFT_TOP,
        name,
        FontId::proportional(29.0),
        Color32::WHITE,
    );
    p.text(
        t(w - 18.0, 227.0),
        egui::Align2::RIGHT_TOP,
        "›",
        FontId::proportional(28.0),
        theme::accent(),
    );
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    hit.clicked()
}

impl eframe::App for Panel {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.collect(ctx);
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = theme::bg();
        visuals.override_text_color = Some(Color32::from_rgb(234, 241, 247));
        visuals.selection.bg_fill = Color32::from_rgb(32, 79, 81);
        ctx.set_visuals(visuals);
        let now = std::time::Instant::now();
        if self.result.is_none() && now >= self.next_charge {
            self.next_charge = now + std::time::Duration::from_secs(30);
            let old = self.notice.take();
            self.run(ctx, || { let (h,m,p)=hardware::fast_charge(); ResultJob::Charge(h,m,p) });
            self.notice = old;
        }
        ctx.request_repaint_after(self.next_charge.saturating_duration_since(now).max(std::time::Duration::from_secs(1)));
        egui::SidePanel::left("sidebar")
            .exact_width(180.0)
            .resizable(false)
            .frame(egui::Frame::none().fill(theme::nav()).inner_margin(16.0))
            .show(ctx, |ui| {
                ui.label(RichText::new("KHOS").size(30.0).strong().color(theme::accent()));
                ui.label(
                    RichText::new("CONTROL DE DISPOSITIVOS")
                        .size(9.0)
                        .color(theme::muted()),
                );
                ui.add_space(27.0);
                for (page, label) in [
                    (Page::Home, "Dispositivos"),
                    (Page::Mouse, "Ratón"),
                    (Page::Headset, "Auriculares"),
                    (Page::Keyboard, "Teclado"),
                    (Page::Macros, "Macros"),
                    (Page::Updates, "Actualizaciones"),
                    (Page::Ajustes, "Ajustes"),
                ] {
                    if ui
                        .add_sized(
                            [144.0, 36.0],
                            egui::Button::new(label).selected(self.page == page),
                        )
                        .clicked()
                    {
                        self.page = page;
                        self.notice = None;
                    }
                    ui.add_space(3.0);
                }
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.label(
                        RichText::new("Local · Sin telemetría propia")
                            .size(10.0)
                            .color(theme::muted()),
                    );
                });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::bg()).inner_margin(24.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("TITAN   /   CACHYOS").size(11.0).color(theme::muted()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                self.result.is_none(),
                                egui::Button::new("Actualizar estado"),
                            )
                            .clicked()
                        {
                            self.run(ctx, || {
                                ResultJob::Status(hardware::devices(), hardware::packages())
                            });
                        }
                    });
                });
                ui.separator();
                ui.add_space(16.0);
                egui::ScrollArea::vertical().show(ui, |ui| self.display(ui, ctx));
            });
    }
}

fn main() -> eframe::Result<()> {
    let arg = std::env::args().nth(1);
    if arg.as_deref() == Some("--diagnostico") {
        println!("{:?}", hardware::devices());
        println!("{:?}", hardware::packages());
        println!("{:?}", extras::read());
        return Ok(());
    }
    let smoke = arg.as_deref() == Some("--prueba-gui");
    eframe::run_native(
        "KHOS · Dispositivos de TITAN",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_app_id("org.titan.KhosRust")
                .with_inner_size([1060.0, 700.0])
                .with_min_inner_size([550.0, 485.0]),
            ..Default::default()
        },
        Box::new(move |cc| Ok(Box::new(Panel::new(cc, smoke)))),
    )
}

#[cfg(test)]
mod photo_tests {
    use super::*;
    #[test]
    fn official_photos_are_embedded_and_painted_on_both_cards() {
        let ctx = egui::Context::default();
        for bytes in [photos::MOUSE, photos::HEADSET] {
            let rgba = image::load_from_memory(bytes).unwrap().to_rgba8();
            assert_eq!(rgba.dimensions(), (544, 466));
            assert!(rgba.pixels().any(|p| p[3] == 0));
            assert!(rgba.pixels().any(|p| p[3] == 255));
        }
        let m = photos::texture(&ctx, "test/mouse", photos::MOUSE).unwrap();
        let h = photos::texture(&ctx, "test/headset", photos::HEADSET).unwrap();
        let frame = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let _ = device_tile(
                        ui,
                        320.0,
                        "G502 X PLUS",
                        "RATÓN LIGHTSPEED",
                        true,
                        Some(85),
                        charge::State::Discharging,
                        Some(&m),
                    );
                    let _ = device_tile(
                        ui,
                        320.0,
                        "G733",
                        "AURICULARES LIGHTSPEED",
                        true,
                        Some(10),
                        charge::State::Charging,
                        Some(&h),
                    );
                });
            });
        });
        let primitives = ctx.tessellate(frame.shapes, frame.pixels_per_point);
        for id in [m.id(), h.id()] {
            assert!(frame.textures_delta.set.iter().any(|(i, _)| *i == id));
            assert!(primitives.iter().any(|p| matches!(
                &p.primitive, egui::epaint::Primitive::Mesh(mesh) if mesh.texture_id == id && mesh.indices.len() >= 6
            )));
        }
    }
}
