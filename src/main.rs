mod hardware;
mod charge;
mod battery_voice;
mod macro_pad;
mod extras;
mod rgb;
mod timeline;
mod photos;
mod theme;
mod iluminacion;
mod macros_dispositivos;
mod vistas;
mod universal;
mod base_datos;
mod idiomas;
mod actualizaciones;
mod editor;
mod bios;
mod vortex;
mod plantillas;
mod vortex_paginas;
mod nombres;
mod imagenes;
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
    Iluminacion,
    Macros,
    Deteccion,
    Updates,
    Ajustes,
}

enum ResultJob {
    Rgb(Result<String, String>),
    Status(Devices, Vec<String>),
    Control(Result<String, String>, Devices),
    Updates(Result<Vec<String>, String>),
    Macro(Result<String, String>),
    Texto(Result<String, String>),
    Ratones(Result<Vec<(String, String)>, String>),
    Charge(Option<charge::Reading>, Option<charge::Reading>, bool),
    Inventario(universal::Inventario),
    Actualizacion(Result<actualizaciones::Estado, String>),
    DescargaActualizacion(Result<actualizaciones::Descarga, String>),
    SustitucionActualizacion(Result<String, String>),
    SyncLuces(Vec<(String, Result<String, String>)>),
    BiosBusqueda(Result<(bios::PlacaInfo, bios::BiosDisponible), String>),
    BiosDescarga(Result<bios::BiosDescargada, String>),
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
    luz_ajuste: iluminacion::Ajuste,
    luz_dispositivos: [bool; 4],
    luz_sincronizado: bool,
    luz_config: iluminacion::Config,
    luz_perfil_nombre: String,
    bateria_ajustes: battery_voice::Ajustes,
    vigilante_g733: battery_voice::Vigilante,
    vigilante_g502: battery_voice::Vigilante,
    inicio: std::time::Instant,
    ratones_ratbag: Vec<(String, String)>,
    raton_macro_id: String,
    raton_perfil: u8,
    raton_boton: u8,
    raton_secuencia: String,
    raton_confirmar: bool,
    asignaciones_teclado: Vec<macros_dispositivos::AsignacionTeclado>,
    teclado_combinacion: String,
    teclado_macro: String,
    sin_trabajos: bool,
    inventario: Option<universal::Inventario>,
    catalogo: base_datos::Catalogo,
    catalogo_aviso: Option<String>,
    busqueda_catalogo: String,
    fuente_cjk: bool,
    perfil_activo: String,
    perfil_nombre_exportar: String,
    perfil_exportado: String,
    perfil_a_importar: String,
    udev_confirmar_1: bool,
    udev_confirmar_2: bool,
    mostrar_bienvenida: bool,
    upd_config: actualizaciones::Config,
    upd_estado: Option<actualizaciones::Estado>,
    upd_descarga: Option<actualizaciones::Descarga>,
    upd_descartada_sesion: bool,
    upd_confirmar_sustitucion: bool,
    upd_comprobar_al_arrancar: bool,
    editor_seleccion: Option<usize>,
    editor_dpi: u16,
    editor_hz: u16,
    editor_sidetone: u8,
    luz_resultados_sync: Vec<(String, Result<String, String>)>,
    luz_arranque_pendiente: bool,
    bios_placa: Option<Result<bios::PlacaInfo, String>>,
    bios_disponible: Option<bios::BiosDisponible>,
    bios_confirmar_descarga: bool,
    luces_apagadas: bool,
    luz_anterior: Option<iluminacion::Ajuste>,
    macro_confirmar_entrada: bool,
    plantilla_tematica: String,
    sync_acento_rgb: bool,
    banner_rgb: bool,
    barra_flotante: bool,
    macro_busqueda: String,
    macro_seleccion: Option<usize>,
    macro_repeticion: u8,
    macro_memoria_integrada: bool,
    catalogo_filtro: u8,
    luz_direccion: u8,
    imagenes_cache: std::collections::HashMap<String, Option<egui::TextureHandle>>,
    foto_modelo: String,
    foto_ruta: String,
    mouse_photo: Option<egui::TextureHandle>,
    headset_photo: Option<egui::TextureHandle>,
    keyboard_photo: Option<egui::TextureHandle>,
}

impl Panel {
    fn new(cc: &eframe::CreationContext<'_>, smoke: bool) -> Self {
        let mut panel = Self::con_contexto(&cc.egui_ctx, smoke);
        panel.run(&cc.egui_ctx, || {
            ResultJob::Status(hardware::devices(), hardware::packages())
        });
        panel
    }

    fn con_contexto(ctx: &egui::Context, smoke: bool) -> Self {
        idiomas::cargar();
        let fuente_cjk = idiomas::aplicar_fuente_cjk(ctx);
        // El tema se carga antes de pintar para que la primera vista
        // ya salga con el estilo guardado («Neón de acero» si no hay
        // ninguno guardado).
        let theme_error = theme::load().err();
        theme::aplicar_visuals(ctx);
        let (macros, macro_error) = match macro_pad::load() { Ok(m) => (m, None), Err(e) => (Vec::new(),Some(e)) };
        let (luz_config, luz_error) = match iluminacion::cargar() {
            Ok(c) => (c, None),
            Err(e) => (iluminacion::Config::default(), Some(e)),
        };
        let (bateria_ajustes, bateria_error) = match battery_voice::cargar_ajustes() {
            Ok(a) => (a, None),
            Err(e) => (battery_voice::Ajustes::default(), Some(e)),
        };
        let (asignaciones_teclado, teclado_error) = match macros_dispositivos::cargar_asignaciones() {
            Ok(a) => (a, None),
            Err(e) => (Vec::new(), Some(e)),
        };
        let aviso_inicial = theme_error.or(luz_error).or(bateria_error).or(teclado_error);
        let (catalogo, catalogo_aviso) = base_datos::cargar();
        let upd_config = actualizaciones::cargar_config();
        let upd_comprobar_al_arrancar =
            actualizaciones::debe_comprobar_auto(&upd_config, actualizaciones::ahora_epoch());
        let luz_arranque = luz_config.aplicar_al_arrancar;
        let panel = Self {
            tower_ready: false,
            timeline: timeline::Editor::from_disk(),
            show_timeline: false,
            thumb_status: None,
            tower_color: [32, 215, 187],
            page: Page::Home,
            devices: Devices::default(),
            packages: Vec::new(),
            result: None,
            notice: aviso_inicial.map(|e| (false, e)),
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
            luz_ajuste: iluminacion::Ajuste { efecto: iluminacion::Efecto::Ola, color: [168, 85, 247], brillo: 100, velocidad: 75 },
            luz_dispositivos: [true, true, true, true],
            luz_sincronizado: true,
            luz_config,
            luz_perfil_nombre: String::new(),
            bateria_ajustes,
            vigilante_g733: battery_voice::Vigilante::new(),
            vigilante_g502: battery_voice::Vigilante::new(),
            inicio: std::time::Instant::now(),
            ratones_ratbag: Vec::new(),
            raton_macro_id: String::new(),
            raton_perfil: 0,
            raton_boton: 4,
            raton_secuencia: String::new(),
            raton_confirmar: false,
            asignaciones_teclado,
            teclado_combinacion: String::new(),
            teclado_macro: String::new(),
            sin_trabajos: false,
            inventario: None,
            catalogo,
            catalogo_aviso,
            busqueda_catalogo: String::new(),
            fuente_cjk,
            perfil_activo: "Perfil principal".into(),
            perfil_nombre_exportar: String::new(),
            perfil_exportado: String::new(),
            perfil_a_importar: String::new(),
            udev_confirmar_1: false,
            udev_confirmar_2: false,
            mostrar_bienvenida: universal::bienvenida_pendiente(),
            upd_config,
            upd_estado: None,
            upd_descarga: None,
            upd_descartada_sesion: false,
            upd_confirmar_sustitucion: false,
            upd_comprobar_al_arrancar,
            editor_seleccion: None,
            editor_dpi: 1600,
            editor_hz: 1000,
            editor_sidetone: 64,
            luz_resultados_sync: Vec::new(),
            luz_arranque_pendiente: luz_arranque,
            bios_placa: None,
            bios_disponible: None,
            bios_confirmar_descarga: false,
            // Si la imagen incrustada es el marcador neutro del repo
            // público, se dibuja una silueta propia en su lugar.
            luces_apagadas: false,
            luz_anterior: None,
            macro_confirmar_entrada: false,
            plantilla_tematica: "Gaming FPS".into(),
            sync_acento_rgb: true,
            banner_rgb: true,
            barra_flotante: true,
            macro_busqueda: String::new(),
            macro_seleccion: None,
            macro_repeticion: 0,
            macro_memoria_integrada: true,
            catalogo_filtro: 0,
            imagenes_cache: std::collections::HashMap::new(),
            foto_modelo: String::new(),
            foto_ruta: String::new(),
            luz_direccion: 0,
            mouse_photo: if photos::es_marcador(photos::MOUSE) {
                None
            } else {
                photos::texture(ctx, "logitech/g502-x-plus", photos::MOUSE)
            },
            keyboard_photo: if photos::es_marcador(photos::KEYBOARD) {
                None
            } else {
                photos::texture(ctx, "newskill/serike-v2", photos::KEYBOARD)
            },
            headset_photo: if photos::es_marcador(photos::HEADSET) {
                None
            } else {
                photos::texture(ctx, "logitech/g733", photos::HEADSET)
            },
        };
        panel
    }

    fn seleccion_luz(&self) -> Vec<iluminacion::Dispositivo> {
        iluminacion::Dispositivo::ALL
            .into_iter()
            .filter(|d| self.luz_dispositivos[*d as usize])
            .collect()
    }

    /// Avisos automáticos de batería (baja, crítica, carga completa) con
    /// histéresis y enfriamiento; solo suenan si hay lectura real.
    fn revisar_avisos_bateria(&mut self, ctx: &egui::Context) {
        if self.sin_trabajos || self.result.is_some() {
            return;
        }
        let ahora = self.inicio.elapsed().as_secs();
        let ajustes = self.bateria_ajustes;
        if self
            .vigilante_g733
            .debe_avisar(self.devices.headset_charge, &ajustes, ahora)
            .is_some()
        {
            let lectura = self.devices.headset_charge;
            let aviso_previo = self.notice.take();
            self.run(ctx, move || {
                ResultJob::Texto(battery_voice::anunciar("los G733", lectura, &ajustes))
            });
            self.notice = aviso_previo;
            return;
        }
        if self
            .vigilante_g502
            .debe_avisar(self.devices.mouse_charge, &ajustes, ahora)
            .is_some()
        {
            let lectura = self.devices.mouse_charge;
            let aviso_previo = self.notice.take();
            self.run(ctx, move || {
                ResultJob::Texto(battery_voice::anunciar("el ratón G502", lectura, &ajustes))
            });
            self.notice = aviso_previo;
        }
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
                self.revisar_avisos_bateria(ctx);
            }
            ResultJob::Control(r, d) => {
                self.devices = d;
                self.notice = Some(outcome(r));
            }
            ResultJob::Macro(r) => self.notice = Some(outcome(r)),
            ResultJob::Texto(r) => self.notice = Some(outcome(r)),
            ResultJob::Ratones(r) => match r {
                Ok(lista) => {
                    if lista.is_empty() {
                        self.notice = Some((false, "Sin lectura: libratbag no ve ningún ratón. Conecta el G502 X PLUS por cable y revisa que ratbagd esté en marcha.".into()));
                    } else {
                        self.notice = Some((true, format!("libratbag ve {} ratón(es). Elige uno para asignarle la macro.", lista.len())));
                        if self.raton_macro_id.is_empty() {
                            self.raton_macro_id = lista[0].0.clone();
                        }
                    }
                    self.ratones_ratbag = lista;
                }
                Err(e) => self.notice = Some((false, e)),
            },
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
                self.revisar_avisos_bateria(ctx);
            }
            ResultJob::Inventario(inv) => {
                let n = inv.dispositivos.len();
                let faltan = inv.faltantes().len();
                self.notice = Some((true, format!(
                    "Detección terminada: {n} dispositivo(s) en el inventario, {faltan} herramienta(s) sin instalar. Lo no leído queda «Sin lectura»."
                )));
                self.inventario = Some(inv);
            }
            ResultJob::Actualizacion(r) => match r {
                Ok(estado) => {
                    self.upd_config.ultima_comprobacion = actualizaciones::ahora_epoch();
                    let _ = actualizaciones::guardar_config(&self.upd_config);
                    self.notice = Some((true, match &estado {
                        actualizaciones::Estado::SinReleases =>
                            idiomas::t("upd_sin_releases").to_string(),
                        actualizaciones::Estado::Actualizado { .. } =>
                            idiomas::t("upd_al_dia").to_string(),
                        actualizaciones::Estado::Disponible(r) => format!(
                            "{}: Khaos {}",
                            idiomas::t("upd_disponible"),
                            r.version
                        ),
                        actualizaciones::Estado::Saltada(_) =>
                            idiomas::t("upd_saltada").to_string(),
                    }));
                    self.upd_estado = Some(estado);
                }
                Err(e) => self.notice = Some((false, e)),
            },
            ResultJob::DescargaActualizacion(r) => match r {
                Ok(descarga) => {
                    self.notice = Some((true, format!(
                        "Khaos {} descargado y verificado ({}). Queda en {} sin tocar tu instalación actual.",
                        descarga.version,
                        descarga.verificacion,
                        descarga.fichero.display()
                    )));
                    self.upd_descarga = Some(descarga);
                    self.upd_confirmar_sustitucion = false;
                }
                Err(e) => self.notice = Some((false, e)),
            },
            ResultJob::SustitucionActualizacion(r) => {
                self.upd_confirmar_sustitucion = false;
                self.notice = Some(outcome(r));
            }
            ResultJob::SyncLuces(resultados) => {
                let todo_bien = resultados.iter().all(|(_, r)| r.is_ok());
                let texto = iluminacion::resumen_sync(&resultados);
                self.luz_resultados_sync = resultados;
                self.notice = Some((todo_bien, texto));
            }
            ResultJob::BiosBusqueda(r) => match r {
                Ok((placa, disponible)) => {
                    self.notice = Some((true, format!(
                        "BIOS {} disponible para {} {} en la web oficial. Descárgala solo si la quieres; Khaos no la flashea.",
                        disponible.version, placa.fabricante, placa.modelo
                    )));
                    self.bios_placa = Some(Ok(placa));
                    self.bios_disponible = Some(disponible);
                    self.bios_confirmar_descarga = false;
                }
                Err(e) => self.notice = Some((false, e)),
            },
            ResultJob::BiosDescarga(r) => match r {
                Ok(descarga) => {
                    self.bios_confirmar_descarga = false;
                    self.notice = Some((true, format!(
                        "BIOS {} descargada y verificada ({}) en {} (carpeta {}). Sigue INSTRUCCIONES-BIOS.txt; Khaos no flashea nada.",
                        descarga.version,
                        descarga.verificacion,
                        descarga.fichero.display(),
                        descarga.carpeta.display()
                    )));
                }
                Err(e) => self.notice = Some((false, e)),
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


    /// Caja «Actualización de Khaos»: buscar, descargar con
    /// confirmación y sustituir el binario con copia de seguridad.
    /// Nada se descarga ni se instala sin que el usuario lo pida.
    fn caja_actualizacion_app(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, busy: bool) {
        box_frame().show(ui, |ui| {
            ui.heading(idiomas::t("upd_titulo"));
            ui.label(format!(
                "{}: Khaos {}",
                idiomas::t("upd_version_actual"),
                actualizaciones::VERSION_ACTUAL
            ));
            ui.small(RichText::new(idiomas::t("upd_nota_red")).color(theme::muted()));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(!busy, accent_button(idiomas::t("upd_buscar")))
                    .clicked()
                {
                    let config = self.upd_config.clone();
                    self.run(ctx, move || {
                        ResultJob::Actualizacion(actualizaciones::consultar(&config))
                    });
                }
                if busy {
                    ui.spinner();
                    ui.label(idiomas::t("upd_buscando"));
                }
            });
            match &self.upd_estado {
                None => {}
                Some(actualizaciones::Estado::SinReleases) => {
                    ui.add_space(6.0);
                    ui.label(idiomas::t("upd_sin_releases"));
                }
                Some(actualizaciones::Estado::Actualizado { ultima }) => {
                    ui.add_space(6.0);
                    ui.label(match ultima {
                        Some(v) => format!("{} ({v})", idiomas::t("upd_al_dia")),
                        None => idiomas::t("upd_al_dia").to_string(),
                    });
                }
                Some(actualizaciones::Estado::Saltada(release)) => {
                    ui.add_space(6.0);
                    ui.label(format!(
                        "Khaos {} · {}",
                        release.version,
                        idiomas::t("upd_saltada")
                    ));
                }
                Some(actualizaciones::Estado::Disponible(release)) => {
                    let release = (**release).clone();
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!(
                            "{}: Khaos {}",
                            idiomas::t("upd_disponible"),
                            release.version
                        ))
                        .strong()
                        .color(theme::accent()),
                    );
                    if !release.fecha.is_empty() {
                        ui.small(format!("{} {}", idiomas::t("upd_publicada"), release.fecha));
                    }
                    ui.label(actualizaciones::resumir_notas(&release.notas));
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add_enabled(!busy, accent_button(idiomas::t("upd_descargar")))
                            .clicked()
                        {
                            let release = release.clone();
                            self.run(ctx, move || {
                                ResultJob::DescargaActualizacion(
                                    actualizaciones::descargar(&release),
                                )
                            });
                        }
                        if ui.button(idiomas::t("upd_ahora_no")).clicked() {
                            self.upd_descartada_sesion = true;
                        }
                        if ui.button(idiomas::t("upd_saltar")).clicked() {
                            self.upd_config.version_saltada =
                                Some(release.version.to_string());
                            match actualizaciones::guardar_config(&self.upd_config) {
                                Ok(()) => {
                                    self.upd_estado = Some(
                                        actualizaciones::Estado::Saltada(Box::new(
                                            release.clone(),
                                        )),
                                    );
                                    self.notice =
                                        Some((true, idiomas::t("upd_saltada").to_string()));
                                }
                                Err(e) => self.notice = Some((false, e)),
                            }
                        }
                    });
                }
            }
            if let Some(descarga) = self.upd_descarga.clone() {
                ui.separator();
                ui.label(format!(
                    "Khaos {} · {}",
                    descarga.version, descarga.verificacion
                ));
                ui.small(descarga.fichero.display().to_string());
                ui.small(descarga.carpeta.display().to_string());
                if descarga.binario.is_some() {
                    if !self.upd_confirmar_sustitucion {
                        if ui
                            .add_enabled(!busy, egui::Button::new(idiomas::t("upd_sustituir")))
                            .clicked()
                        {
                            self.upd_confirmar_sustitucion = true;
                        }
                    } else {
                        ui.label(
                            "Se guardará una copia del binario actual para volver atrás.                              La instalación estable no se toca y Khaos no se reinicia solo.",
                        );
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !busy,
                                    accent_button(idiomas::t("upd_sustituir_confirmar")),
                                )
                                .clicked()
                            {
                                let descarga = descarga.clone();
                                self.run(ctx, move || {
                                    ResultJob::SustitucionActualizacion(
                                        actualizaciones::sustituir_binario(&descarga),
                                    )
                                });
                            }
                            if ui.button(idiomas::t("upd_ahora_no")).clicked() {
                                self.upd_confirmar_sustitucion = false;
                            }
                        });
                    }
                }
            }
            ui.separator();
            ui.checkbox(
                &mut self.upd_config.incluir_prereleases,
                idiomas::t("upd_prereleases"),
            );
            ui.checkbox(
                &mut self.upd_config.automatico,
                idiomas::t("upd_automatico"),
            );
            if self.upd_config.automatico {
                ui.horizontal(|ui| {
                    ui.label(idiomas::t("upd_frecuencia"));
                    let mut horas = self.upd_config.frecuencia_horas;
                    if ui
                        .add(egui::DragValue::new(&mut horas).range(1..=720))
                        .changed()
                    {
                        self.upd_config.frecuencia_horas = horas;
                    }
                });
            }
            if ui.button(idiomas::t("upd_guardar_ajustes")).clicked() {
                match actualizaciones::guardar_config(&self.upd_config) {
                    Ok(()) => {
                        self.notice =
                            Some((true, idiomas::t("upd_guardar_ajustes").to_string()))
                    }
                    Err(e) => self.notice = Some((false, e)),
                }
            }
        });
    }

    fn display(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let busy = self.result.is_some();
        match self.page {
            Page::Home => {
                self.vortex_home(ui, ctx, busy);
                title(
                    ui,
                    idiomas::t("titulo_dispositivos"),
                    idiomas::t("sub_dispositivos"),
                );
                if self.mostrar_bienvenida {
                    box_frame().show(ui, |ui| {
                        ui.heading(idiomas::t("bienvenido"));
                        ui.label(idiomas::t("bienvenida_texto"));
                        ui.label(idiomas::t("bienvenida_pasos"));
                        ui.horizontal_wrapped(|ui| {
                            if ui.add_enabled(!busy, accent_button(idiomas::t("buscar_dispositivos"))).clicked() {
                                self.run(ctx, || ResultJob::Inventario(universal::detectar_todo()));
                            }
                            if ui.button(idiomas::t("ir_deteccion")).clicked() { self.page = Page::Deteccion; }
                            if ui.button(idiomas::t("entendido")).clicked() {
                                universal::marcar_bienvenida_vista();
                                self.mostrar_bienvenida = false;
                            }
                        });
                    });
                    ui.add_space(14.0);
                }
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
                    let tipo = if mouse {
                        universal::Tipo::Raton
                    } else {
                        universal::Tipo::Auriculares
                    };
                    if device_tile(ui, w, name, what, on, battery, state, photo, tipo) {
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
                box_frame().show(ui, |ui| {
                    ui.set_min_width((ui.available_width() - 35.0).max(0.0));
                    ui.heading(idiomas::t("deteccion_universal"));
                    match &self.inventario {
                        Some(inv) => {
                            ui.label(format!("{} dispositivo(s) en el inventario · {} herramienta(s) sin instalar.", inv.dispositivos.len(), inv.faltantes().len()));
                            for d in inv.dispositivos.iter().take(6) {
                                let n = nombres::para_detectado(d, &self.catalogo);
                                ui.label(format!("● {} · {}", n.titulo, n.subtitulo));
                            }
                            if inv.dispositivos.is_empty() {
                                ui.label("Todavía no se detecta ningún dispositivo. En Detección tienes los pasos y los comandos de instalación.");
                            }
                        }
                        None => {
                            ui.label("Busca cualquier dispositivo conectado: ratones, teclados, auriculares y luces RGB, sea de la marca que sea.");
                        }
                    }
                    ui.horizontal_wrapped(|ui| {
                        if ui.add_enabled(!busy, accent_button(idiomas::t("buscar_dispositivos"))).clicked() {
                            self.run(ctx, || ResultJob::Inventario(universal::detectar_todo()));
                        }
                        if ui.button(idiomas::t("ver_deteccion")).clicked() { self.page = Page::Deteccion; }
                    });
                });
                ui.add_space(10.0);
                box_frame().show(ui, |ui| {
                    ui.set_min_width((ui.available_width() - 35.0).max(0.0));
                    ui.heading("Newskill Serike V2");
                    ui.label(if self.extras.keyboard { "Teclado detectado por USB." } else { "No se detecta el teclado." });
                    if ui.button("Ver teclado y atajos RGB").clicked() { self.page = Page::Keyboard; }
                });
                ui.add_space(10.0);
                box_frame().show(ui, |ui| {
                    ui.set_min_width((ui.available_width() - 35.0).max(0.0));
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
                    if ui.button("Efectos de colores de todos los dispositivos").clicked() {
                        self.page = Page::Iluminacion;
                    }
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
                ui.add_space(14.0);
                box_frame().show(ui, |ui| {
                    ui.heading("Macro en un botón del ratón");
                    ui.label("Asigna una macro de teclas y pausas a un botón con libratbag/ratbagctl. Solo teclas y pausas caben en la memoria del ratón; clics y movimientos, no.");
                    ui.small(RichText::new("«Sin verificar»: el G502 X PLUS puede necesitar cable y la correspondencia entre el número de botón de ratbagctl y el botón físico no está confirmada. Por eso se pide doble confirmación.").color(theme::muted()));
                    if ui.add_enabled(!busy, egui::Button::new("Buscar ratones con libratbag")).clicked() {
                        self.run(ctx, || ResultJob::Ratones(macros_dispositivos::listar_ratones()));
                    }
                    if !self.ratones_ratbag.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Ratón");
                            egui::ComboBox::from_id_salt("raton_ratbag")
                                .selected_text(self.ratones_ratbag.iter().find(|(id, _)| *id == self.raton_macro_id).map(|(_, modelo)| modelo.clone()).unwrap_or_else(|| "Elige un ratón".to_string()))
                                .show_ui(ui, |ui| {
                                    for (id, modelo) in &self.ratones_ratbag {
                                        ui.selectable_value(&mut self.raton_macro_id, id.clone(), format!("{modelo} ({id})"));
                                    }
                                });
                        });
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::DragValue::new(&mut self.raton_perfil).range(0..=15).prefix("Perfil "));
                        ui.add(egui::DragValue::new(&mut self.raton_boton).range(0..=31).prefix("Botón "));
                    });
                    ui.add(egui::TextEdit::singleline(&mut self.raton_secuencia).hint_text("Secuencia, p. ej. Ctrl+C pausa:200 Ctrl+V").char_limit(300));
                    match macros_dispositivos::analizar_secuencia(&self.raton_secuencia) {
                        Ok(tokens) if !self.raton_secuencia.trim().is_empty() => {
                            ui.small(format!("Se enviará: {}", tokens.join(" ")));
                        }
                        Err(e) if !self.raton_secuencia.trim().is_empty() => {
                            ui.colored_label(theme::peligro(), e);
                        }
                        _ => {}
                    }
                    ui.checkbox(&mut self.raton_confirmar, "Confirmo que quiero escribir esta macro en el botón elegido del ratón");
                    let puede = !busy
                        && self.raton_confirmar
                        && !self.raton_macro_id.is_empty()
                        && macros_dispositivos::analizar_secuencia(&self.raton_secuencia).is_ok();
                    if ui.add_enabled(puede, accent_button("Enviar macro al ratón")).clicked() {
                        let id = self.raton_macro_id.clone();
                        let perfil = self.raton_perfil;
                        let boton = self.raton_boton;
                        let tokens = macros_dispositivos::analizar_secuencia(&self.raton_secuencia).unwrap_or_default();
                        self.raton_confirmar = false;
                        self.run(ctx, move || {
                            ResultJob::Texto(macros_dispositivos::asignar_macro_raton(&id, perfil, boton, &tokens))
                        });
                    }
                    ui.add_space(8.0);
                    if ui.add_enabled(!busy, egui::Button::new("Escuchar batería del ratón")).clicked() {
                        let ajustes = self.bateria_ajustes;
                        self.run(ctx, move || {
                            let devices = hardware::devices();
                            let result = battery_voice::anunciar("el ratón G502", devices.mouse_charge, &ajustes);
                            ResultJob::Control(result, devices)
                        });
                    }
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
                        let ajustes = self.bateria_ajustes;
                        self.run(ctx, move || {
                            let devices = hardware::devices();
                            let result = battery_voice::anunciar("los G733", devices.headset_charge, &ajustes);
                            ResultJob::Control(result, devices)
                        });
                    }
                    ui.label("Acciones rápidas asignables: luces, retorno de micrófono y acciones de sistema (volumen, pausa, silencio) desde Macros. Ecualizador: «Sin verificar» si HeadsetControl no lo declara para tu modelo; Khaos no finge botones que el auricular no tiene.");
                    ui.small("El aviso dice el porcentaje real leído; sin lectura, dice «Sin lectura». Con espeak-ng instalado lo dice con voz en español; si no, usa los WAV de Khaos.");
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
                ui.add_space(14.0);
                box_frame().show(ui, |ui| {
                    ui.heading("Avisos sonoros de batería");
                    ui.label("Valen para los G733 y para el ratón. Los avisos automáticos suenan una vez por umbral, con histéresis y enfriamiento, solo si hay lectura real.");
                    ui.add(egui::Slider::new(&mut self.bateria_ajustes.umbral_baja, 5..=90).text("Avisar batería baja al llegar a %"));
                    ui.add(egui::Slider::new(&mut self.bateria_ajustes.umbral_critica, 1..=89).text("Avisar batería crítica al llegar a %"));
                    ui.add(egui::Slider::new(&mut self.bateria_ajustes.volumen, 0..=100).text("Volumen del aviso %"));
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Enfriamiento entre avisos iguales (minutos)");
                        ui.add(egui::DragValue::new(&mut self.bateria_ajustes.enfriamiento_min).range(0..=1440));
                    });
                    ui.checkbox(&mut self.bateria_ajustes.avisar_carga_completa, "Avisar al completar la carga");
                    ui.checkbox(&mut self.bateria_ajustes.voz_sintetizada, "Voz con el porcentaje exacto (espeak-ng si está instalado; si no, WAV)");
                    if ui.button("Guardar ajustes de batería").clicked() {
                        match battery_voice::guardar_ajustes(&self.bateria_ajustes) {
                            Ok(()) => self.notice = Some((true, "Ajustes de batería guardados.".into())),
                            Err(e) => self.notice = Some((false, e)),
                        }
                    }
                    if let Err(e) = self.bateria_ajustes.validar() {
                        ui.colored_label(theme::peligro(), e);
                    }
                });
                ui.add_space(14.0);
                box_frame().show(ui, |ui| {
                    ui.heading("Macros y acciones rápidas");
                    ui.label("Los G733 no tienen botones para macros, así que no se les pueden asignar. En su lugar, acciones rápidas desde este panel:");
                    ui.horizontal_wrapped(|ui| {
                        for action in [macro_pad::Action::Pause, macro_pad::Action::Louder, macro_pad::Action::Quieter, macro_pad::Action::Mute] {
                            if ui.add_enabled(!busy, egui::Button::new(action.label())).clicked() {
                                let m = macro_pad::Macro { name: action.label().into(), actions: vec![macro_pad::Step::Integrada(action)] };
                                self.run(ctx, move || ResultJob::Macro(macro_pad::run(m)));
                            }
                        }
                    });
                    if ui.button("Ir a Iluminación para los colores del G733").clicked() {
                        self.page = Page::Iluminacion;
                    }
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
                    ui.label(RichText::new("Khaos no escribe en el Serike: sus colores van por OpenRGB si lo detecta («Sin verificar») y las macros, por combinación de teclas de abajo.").color(theme::muted()));
                    ui.hyperlink_to("Manual oficial de Newskill", "https://cdn.shopify.com/s/files/1/0986/3498/9907/files/SerikeV2_Manual-231005-a.pdf?v=1759402890");
                });
                ui.add_space(14.0);
                box_frame().show(ui, |ui| {
                    ui.heading("Macros por combinación de teclas");
                    ui.label("Asigna una combinación (p. ej. Ctrl+Alt+T) a una macro de escritorio de Khaos. La grabación de macros dentro del Serike V2 es «Sin verificar» (protocolo desconocido): Khaos no escribe en el teclado.");
                    ui.small("En Hyprland la combinación se dispara con un bind que llama a Khaos; copia la línea generada en tu configuración. Khaos no toca tu configuración de Hyprland ni emite teclas a otras ventanas.");
                    let mut quitar = None;
                    if self.asignaciones_teclado.is_empty() {
                        ui.label("Todavía no tienes combinaciones asignadas.");
                    }
                    for (i, asignacion) in self.asignaciones_teclado.iter().enumerate() {
                        ui.horizontal_wrapped(|ui| {
                            ui.strong(&asignacion.combinacion);
                            ui.label(format!("→ macro «{}»", asignacion.macro_nombre));
                            if ui.button("Quitar").clicked() {
                                quitar = Some(i);
                            }
                        });
                        ui.code(asignacion.linea_hyprland("khos-rust"));
                    }
                    if let Some(i) = quitar {
                        let mut lista = self.asignaciones_teclado.clone();
                        lista.remove(i);
                        match macros_dispositivos::guardar_asignaciones(&lista) {
                            Ok(()) => self.asignaciones_teclado = lista,
                            Err(e) => self.notice = Some((false, e)),
                        }
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.teclado_combinacion).hint_text("Combinación, p. ej. Ctrl+Alt+T").char_limit(30));
                        egui::ComboBox::from_id_salt("teclado_macro")
                            .selected_text(if self.teclado_macro.is_empty() { "Elige una macro".to_string() } else { self.teclado_macro.clone() })
                            .show_ui(ui, |ui| {
                                for m in &self.macros {
                                    ui.selectable_value(&mut self.teclado_macro, m.name.clone(), &m.name);
                                }
                            });
                    });
                    if self.macros.is_empty() {
                        ui.small("Primero crea una macro en la sección Macros.");
                    }
                    let combinacion = macros_dispositivos::validar_combinacion(&self.teclado_combinacion);
                    if let Err(e) = &combinacion {
                        if !self.teclado_combinacion.trim().is_empty() {
                            ui.colored_label(theme::peligro(), e);
                        }
                    }
                    let puede = combinacion.is_ok()
                        && !self.teclado_macro.is_empty()
                        && self.asignaciones_teclado.len() < macros_dispositivos::MAX_ASIGNACIONES;
                    if ui.add_enabled(puede, accent_button("Guardar combinación")).clicked() {
                        let mut lista = self.asignaciones_teclado.clone();
                        lista.push(macros_dispositivos::AsignacionTeclado {
                            combinacion: combinacion.clone().unwrap_or_default(),
                            macro_nombre: self.teclado_macro.clone(),
                        });
                        match macros_dispositivos::guardar_asignaciones(&lista) {
                            Ok(()) => {
                                self.asignaciones_teclado = lista;
                                self.teclado_combinacion.clear();
                                self.notice = Some((true, "Combinación guardada. Copia su línea bind en Hyprland para dispararla.".into()));
                            }
                            Err(e) => self.notice = Some((false, e)),
                        }
                    }
                    if ui.button("Ir a Iluminación para los colores del teclado").clicked() {
                        self.page = Page::Iluminacion;
                    }
                });
            }

            Page::Iluminacion => {
                self.vortex_iluminacion(ui, ctx, busy);
                title(ui, idiomas::t("titulo_iluminacion"), idiomas::t("sub_iluminacion"));
                box_frame().show(ui, |ui| {
                    ui.heading("Efecto");
                    ui.horizontal_wrapped(|ui| {
                        for efecto in iluminacion::Efecto::ALL {
                            ui.selectable_value(&mut self.luz_ajuste.efecto, efecto, efecto.label());
                        }
                    });
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Color");
                        ui.color_edit_button_srgb(&mut self.luz_ajuste.color);
                        ui.add(egui::Slider::new(&mut self.luz_ajuste.brillo, 0..=100).text("Brillo %"));
                    });
                    if self.luz_ajuste.efecto.usa_velocidad() {
                        ui.add(egui::Slider::new(&mut self.luz_ajuste.velocidad, 0..=100).text("Velocidad %"));
                    }
                    ui.add_space(8.0);
                    ui.heading("Dispositivos");
                    for dispositivo in iluminacion::Dispositivo::ALL {
                        ui.checkbox(
                            &mut self.luz_dispositivos[dispositivo as usize],
                            dispositivo.label(),
                        );
                        ui.small(RichText::new(dispositivo.nota_via()).color(theme::muted()));
                    }
                    ui.checkbox(&mut self.luz_sincronizado, "Sincronizado: el mismo efecto y color en todos los elegidos");
                    ui.add_space(10.0);
                    let seleccion = self.seleccion_luz();
                    if ui
                        .add_enabled(!busy && !seleccion.is_empty(), accent_button("Aplicar efecto"))
                        .clicked()
                    {
                        let ajuste = self.luz_ajuste;
                        self.run(ctx, move || {
                            let resultados = iluminacion::aplicar_a(&seleccion, &ajuste);
                            let todo_bien = resultados.iter().all(|(_, r)| r.is_ok());
                            let texto = iluminacion::resumen(&resultados);
                            ResultJob::Texto(if todo_bien { Ok(texto) } else { Err(texto) })
                        });
                    }
                    ui.small("Cada dispositivo responde por separado: si uno no tiene vía confirmada, dirá «Sin verificar» y no se fingirá el éxito. La placa solo admite color fijo por su helper aislado.");
                    ui.separator();
                    ui.heading(idiomas::t("sincronizar_todos"));
                    ui.label("Un solo control maestro: el efecto, color, brillo y velocidad de arriba se aplican a la vez a todos los dispositivos que OpenRGB detecte, más la placa por su helper si OpenRGB no la expone.");
                    if ui.add_enabled(!busy, accent_button(idiomas::t("sincronizar_todos"))).clicked() {
                        let ajuste = self.luz_ajuste;
                        self.run(ctx, move || {
                            ResultJob::SyncLuces(iluminacion::sincronizar_todos(&ajuste))
                        });
                    }
                    for (nombre, resultado) in &self.luz_resultados_sync {
                        match resultado {
                            Ok(msg) => ui.label(RichText::new(format!("✓ {nombre}: {msg}")).color(theme::accent())),
                            Err(msg) => ui.label(RichText::new(format!("✗ {nombre}: {msg}")).color(theme::peligro())),
                        };
                    }
                });
                ui.add_space(14.0);
                box_frame().show(ui, |ui| {
                    ui.heading("Perfiles de iluminación");
                    if self.luz_config.perfiles.is_empty() {
                        ui.label("Todavía no tienes perfiles guardados.");
                    }
                    let mut aplicar_perfil = None;
                    let mut quitar_perfil = None;
                    for (i, perfil) in self.luz_config.perfiles.iter().enumerate() {
                        ui.horizontal_wrapped(|ui| {
                            ui.strong(&perfil.nombre);
                            ui.label(format!(
                                "{} · {} dispositivo(s){}",
                                perfil.ajuste.efecto.label(),
                                perfil.seleccionados().len(),
                                if perfil.sincronizado { " · sincronizado" } else { "" }
                            ));
                            if ui.add_enabled(!busy, egui::Button::new("Aplicar")).clicked() {
                                aplicar_perfil = Some(i);
                            }
                            if ui.button("Quitar").clicked() {
                                quitar_perfil = Some(i);
                            }
                        });
                    }
                    if let Some(i) = aplicar_perfil {
                        let perfil = self.luz_config.perfiles[i].clone();
                        self.luz_ajuste = perfil.ajuste;
                        self.luz_dispositivos = perfil.dispositivos;
                        self.luz_sincronizado = perfil.sincronizado;
                        let seleccion = perfil.seleccionados();
                        self.run(ctx, move || {
                            let resultados = iluminacion::aplicar_a(&seleccion, &perfil.ajuste);
                            let todo_bien = resultados.iter().all(|(_, r)| r.is_ok());
                            let texto = iluminacion::resumen(&resultados);
                            ResultJob::Texto(if todo_bien { Ok(texto) } else { Err(texto) })
                        });
                    }
                    if let Some(i) = quitar_perfil {
                        let mut config = self.luz_config.clone();
                        config.perfiles.remove(i);
                        match iluminacion::guardar(&config) {
                            Ok(()) => self.luz_config = config,
                            Err(e) => self.notice = Some((false, e)),
                        }
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.luz_perfil_nombre).hint_text("Nombre del perfil").char_limit(45));
                        let puede = !self.luz_perfil_nombre.trim().is_empty()
                            && !self.seleccion_luz().is_empty()
                            && self.luz_config.perfiles.len() < iluminacion::MAX_PERFILES;
                        if ui.add_enabled(puede, egui::Button::new("Guardar perfil actual")).clicked() {
                            let mut config = self.luz_config.clone();
                            config.perfiles.push(iluminacion::Perfil {
                                nombre: self.luz_perfil_nombre.trim().into(),
                                ajuste: self.luz_ajuste,
                                dispositivos: self.luz_dispositivos,
                                sincronizado: self.luz_sincronizado,
                            });
                            match iluminacion::guardar(&config) {
                                Ok(()) => {
                                    self.luz_config = config;
                                    self.luz_perfil_nombre.clear();
                                    self.notice = Some((true, "Perfil de iluminación guardado.".into()));
                                }
                                Err(e) => self.notice = Some((false, e)),
                            }
                        }
                    });
                    ui.add_space(8.0);
                    let mut apagar = self.luz_config.apagar_al_cerrar;
                    if ui.checkbox(&mut apagar, "Apagar las luces de los dispositivos elegidos al cerrar Khaos").changed() {
                        let mut config = self.luz_config.clone();
                        config.apagar_al_cerrar = apagar;
                        match iluminacion::guardar(&config) {
                            Ok(()) => self.luz_config = config,
                            Err(e) => self.notice = Some((false, e)),
                        }
                    }
                    ui.small("Solo si lo activas tú. Al cerrar se envía «Apagado» a los dispositivos marcados arriba.");
                    ui.separator();
                    let mut al_arrancar = self.luz_config.aplicar_al_arrancar;
                    if ui.checkbox(&mut al_arrancar, "Aplicar mi perfil de sincronización al abrir Khaos").changed() {
                        let mut config = self.luz_config.clone();
                        config.aplicar_al_arrancar = al_arrancar;
                        if al_arrancar && config.perfil_arranque.is_none() {
                            config.perfil_arranque =
                                config.perfiles.first().map(|p| p.nombre.clone());
                        }
                        match iluminacion::guardar(&config) {
                            Ok(()) => self.luz_config = config,
                            Err(e) => self.notice = Some((false, e)),
                        }
                    }
                    if self.luz_config.aplicar_al_arrancar {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Perfil al arrancar:");
                            let nombres: Vec<String> = self
                                .luz_config
                                .perfiles
                                .iter()
                                .map(|p| p.nombre.clone())
                                .collect();
                            if nombres.is_empty() {
                                ui.small("Guarda primero un perfil de sincronización.");
                            }
                            for nombre in nombres {
                                let elegido =
                                    self.luz_config.perfil_arranque.as_deref() == Some(&nombre);
                                if ui.selectable_label(elegido, &nombre).clicked() {
                                    let mut config = self.luz_config.clone();
                                    config.perfil_arranque = Some(nombre);
                                    match iluminacion::guardar(&config) {
                                        Ok(()) => self.luz_config = config,
                                        Err(e) => self.notice = Some((false, e)),
                                    }
                                }
                            }
                        });
                    }
                });
                ui.add_space(14.0);
                box_frame().show(ui, |ui| {
                    ui.heading("Placa base y zonas RGB");
                    ui.label(self.extras.board.as_deref().unwrap_or("Placa no identificada"));
                    ui.label(if self.extras.tower {
                        "Controlador ITE 048d:5702 detectado. El color fijo va por el helper aislado; las zonas solo se conocen si el OpenRGB del sistema expone la placa."
                    } else {
                        "No se detecta el controlador ITE 048d:5702."
                    });
                    if ui.add_enabled(!busy, egui::Button::new("Consultar zonas que expone OpenRGB")).clicked() {
                        self.run(ctx, || {
                            ResultJob::Texto(match iluminacion::zonas_placa() {
                                Ok(zonas) => Ok(format!("Zonas RGB de la placa según OpenRGB: {}", zonas.join(", "))),
                                Err(e) => Err(e),
                            })
                        });
                    }
                    ui.small("Sin tocar BIOS ni firmware: solo iluminación.");
                });
                ui.add_space(14.0);
                self.caja_bios(ui, ctx, busy);
            }
            Page::Macros => {
                self.vortex_macros(ui, ctx, busy);
                title(ui, idiomas::t("titulo_macros"), idiomas::t("sub_macros"));
                box_frame().show(ui, |ui| {
                    ui.heading("Macros por dispositivo");
                    ui.label("Ratón G502 X PLUS: macro de teclas en un botón, desde la sección Ratón (ratbagctl, doble confirmación, «Sin verificar»).");
                    ui.label("Teclado Serike V2: combinaciones de teclas desde la sección Teclado; dentro del teclado, «Sin verificar».");
                    ui.label("Auriculares G733: sin macros (no tiene botones); acciones rápidas desde la sección Auriculares.");
                    ui.small("El editor de abajo es el simulador local seguro: nunca emite entrada real a otras ventanas.");
                });
                ui.add_space(12.0);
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
                    if let Some(e) = &self.macro_error { ui.colored_label(theme::peligro(),e); }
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
            Page::Deteccion => self.pagina_deteccion(ui, ctx, busy),
            Page::Ajustes => {
                self.vortex_ajustes(ui, ctx, busy);
                title(ui, idiomas::t("titulo_ajustes"), idiomas::t("sub_ajustes"));
                box_frame().show(ui, |ui| {
                    ui.heading(idiomas::t("personalizacion"));
                    ui.label(
                        RichText::new(idiomas::t("tema_interfaz"))
                            .strong()
                            .color(theme::texto()),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for estilo in theme::EstiloTema::ALL {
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
                    ui.add_space(10.0);
                    ui.label(idiomas::t("acento"));
                    ui.horizontal_wrapped(|ui| {
                        for (nombre, color) in theme::ACENTOS {
                            let boton = egui::Button::new("   ")
                                .fill(Color32::from_rgb(color[0], color[1], color[2]))
                                .rounding(8.0);
                            if ui.add(boton).on_hover_text(nombre).clicked() {
                                self.theme_edit.accent = color;
                            }
                        }
                        ui.color_edit_button_srgb(&mut self.theme_edit.accent);
                    });
                    ui.horizontal_wrapped(|ui| {
                        // Oscuro/claro dentro del estilo elegido,
                        // con acento legible en ambos modos.
                        if ui
                            .selectable_label(!self.theme_edit.es_claro(), idiomas::t("modo_oscuro"))
                            .clicked()
                        {
                            self.theme_edit = self.theme_edit.con_modo(false);
                        }
                        if ui
                            .selectable_label(self.theme_edit.es_claro(), idiomas::t("modo_claro"))
                            .clicked()
                        {
                            self.theme_edit = self.theme_edit.con_modo(true);
                        }
                    });
                    ui.add(egui::Slider::new(&mut self.theme_edit.densidad, 75..=175)
                        .text(idiomas::t("densidad")));
                    ui.add_space(8.0);
                    ui.label(idiomas::t("icono"));
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
                        dibujar_icono_khaos(ui.painter(), rect);
                        ui.vertical(|ui| {
                            ui.horizontal_wrapped(|ui| {
                                for (nombre, color) in theme::ACENTOS {
                                    let boton = egui::Button::new("   ")
                                        .fill(Color32::from_rgb(color[0], color[1], color[2]))
                                        .rounding(8.0);
                                    if ui.add(boton).on_hover_text(nombre).clicked() {
                                        self.theme_edit.icono_acento = color;
                                    }
                                }
                                ui.color_edit_button_srgb(&mut self.theme_edit.icono_acento);
                                if ui.button("Original").clicked() {
                                    self.theme_edit.icono_acento = theme::DEFAULT.icono_acento;
                                }
                            });
                            ui.small(idiomas::t("icono_original"));
                        });
                    });
                    if self.theme_edit != theme::current() {
                        theme::set(self.theme_edit);
                    }
                    ui.small("Los cambios se ven al momento; pulsa «Guardar colores» abajo para conservarlos.");
                });
                ui.add_space(14.0);
                self.caja_actualizacion_app(ui, ctx, busy);
                ui.add_space(14.0);
                box_frame().show(ui, |ui| {
                    ui.heading(idiomas::t("idioma"));
                    ui.horizontal_wrapped(|ui| {
                        for idioma in idiomas::Idioma::ALL {
                            if ui
                                .selectable_label(idiomas::actual() == idioma, idioma.nombre())
                                .clicked()
                            {
                                match idiomas::guardar(idioma) {
                                    Ok(()) => {
                                        self.notice = Some((true, format!("{}: {}", idiomas::t("idioma"), idioma.nombre())));
                                    }
                                    Err(e) => self.notice = Some((false, e)),
                                }
                            }
                        }
                    });
                    ui.small(idiomas::t("idioma_nota"));
                    if !self.fuente_cjk {
                        ui.colored_label(theme::peligro(), idiomas::t("fuente_cjk_falta"));
                    }
                });
                ui.add_space(14.0);
                box_frame().show(ui, |ui| {
                    ui.heading("Colores de la interfaz");
                    ui.label("Los cambios se ven al momento. Pulsa Guardar para conservarlos al reabrir KHOS.");
                    ui.add_space(8.0);
                    egui::Grid::new("colores_khos").num_columns(2).spacing([18.0, 8.0]).show(ui, |ui| {
                        for (texto, color) in [
                            ("Fondo", &mut self.theme_edit.bg),
                            ("Barra lateral", &mut self.theme_edit.nav),
                            ("Tarjetas", &mut self.theme_edit.card),
                            ("Acento Khaos (botones y resaltados)", &mut self.theme_edit.accent),
                            ("Segundo acento (degradados)", &mut self.theme_edit.accent2),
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
                        if ui.button(idiomas::t("guardar_colores")).clicked() {
                            match theme::save(self.theme_edit, &theme::presets()) {
                                Ok(()) => self.notice = Some((true, "Colores guardados.".into())),
                                Err(e) => self.notice = Some((false, e)),
                            }
                        }
                        if ui.button(idiomas::t("restaurar_fabrica")).clicked() {
                            self.theme_edit = theme::DEFAULT;
                        }
                    });
                });
                ui.add_space(14.0);
                box_frame().show(ui, |ui| {
                    ui.heading("Luces de los periféricos");
                    ui.label("Los efectos de colores de ratón, teclado, auriculares y placa están en la sección Iluminación, con perfiles y sincronización. Lo no probado en tu hardware va marcado «Sin verificar».");
                    if ui.button("Ir a Iluminación").clicked() {
                        self.page = Page::Iluminacion;
                    }
                });
            }
            Page::Updates => {
                self.vortex_actualizaciones(ui, ctx, busy);
                self.caja_actualizacion_app(ui, ctx, busy);
                ui.add_space(14.0);
                box_frame().show(ui, |ui| {
                    ui.heading("Herramientas del sistema");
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
            ui.label(RichText::new(msg).color(if *ok { theme::correcto() } else { theme::peligro() }));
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
        .rounding(16.0)
        .stroke(Stroke::new(1.0_f32, theme::borde()))
        .shadow(egui::Shadow {
            offset: egui::vec2(0.0, 8.0),
            blur: 20.0,
            spread: 0.0,
            color: theme::sombra(),
        })
        .inner_margin(18.0)
}
fn accent_button(label: &str) -> egui::Button<'_> {
    egui::Button::new(
        RichText::new(label)
            .strong()
            .size(15.0)
            .color(theme::texto_sobre(theme::accent())),
    )
    .fill(theme::accent())
    .stroke(Stroke::new(1.0_f32, theme::brillo()))
    .rounding(11.0)
}

/// Color con transparencia para resplandores de luz.
fn color_alpha(color: Color32, alfa: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alfa)
}

/// Degradado horizontal de luz entre los dos acentos del tema.
fn degradado_luz(p: &egui::Painter, rect: Rect, alfa: u8) {
    let pasos = 32;
    for i in 0..pasos {
        let t = i as f32 / (pasos - 1) as f32;
        let x0 = rect.min.x + rect.width() * (i as f32 / pasos as f32);
        let x1 = rect.min.x + rect.width() * ((i + 1) as f32 / pasos as f32);
        let color = theme::mezcla(theme::accent(), theme::accent2(), t);
        p.rect_filled(
            Rect::from_min_max(Pos2::new(x0, rect.min.y), Pos2::new(x1, rect.max.y)),
            2.0,
            color_alpha(color, alfa),
        );
    }
}

/// Fondo global de la especificación 0.6.4: color de fondo y halos
/// radiales de malla (vortex::fondo_global), recortado a la zona que
/// se pinta y calculado sobre la pantalla completa para que
/// cabecera, dock y contenido formen un solo fondo continuo.
fn fondo_gaming(p: &egui::Painter, recorte: Rect, pantalla: Rect, alfa_fondo: u8) {
    vortex::fondo_global(p, recorte, pantalla, alfa_fondo);
}

fn title(ui: &mut egui::Ui, text: &str, sub: &str) {
    ui.horizontal(|ui| {
        // Emblema de luz propio: placa grafito con pulso neón.
        let (emblema, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
        let p = ui.painter_at(emblema);
        p.rect_filled(
            emblema.translate(Vec2::new(0.0, 4.0)),
            15.0,
            color_alpha(Color32::BLACK, 70),
        );
        p.rect_filled(emblema, 15.0, theme::mezcla(theme::card(), theme::accent(), 0.14));
        p.rect_stroke(emblema, 15.0, Stroke::new(1.2_f32, theme::borde()));
        degradado_luz(
            &p,
            Rect::from_min_max(
                Pos2::new(emblema.min.x + 10.0, emblema.max.y - 7.0),
                Pos2::new(emblema.max.x - 10.0, emblema.max.y - 4.0),
            ),
            230,
        );
        let c = emblema.center() + Vec2::new(0.0, -3.0);
        let pulso = [
            Pos2::new(c.x - 17.0, c.y),
            Pos2::new(c.x - 7.0, c.y),
            Pos2::new(c.x - 2.0, c.y - 12.0),
            Pos2::new(c.x + 4.0, c.y + 11.0),
            Pos2::new(c.x + 9.0, c.y),
            Pos2::new(c.x + 17.0, c.y),
        ];
        p.add(egui::Shape::line(pulso.to_vec(), Stroke::new(5.0_f32, color_alpha(theme::accent(), 55))));
        p.add(egui::Shape::line(pulso.to_vec(), Stroke::new(2.4_f32, theme::brillo())));
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(text)
                    .size(40.0)
                    .strong()
                    .extra_letter_spacing(0.4)
                    .color(theme::texto()),
            );
            ui.label(
                RichText::new(sub)
                    .color(theme::accent())
                    .size(12.0)
                    .strong()
                    .extra_letter_spacing(1.6),
            );
        });
    });
    ui.add_space(18.0);
}

/// Tarjeta visual del selector de tema: miniatura del panel con la
/// paleta real del tema (en el modo oscuro/claro actual).
fn tarjeta_tema(ui: &mut egui::Ui, estilo: theme::EstiloTema, seleccionado: bool) -> bool {
    let preset = theme::Theme::preset(estilo, theme::current().es_claro());
    let (nombre, descripcion) = match estilo {
        theme::EstiloTema::Vortex => (idiomas::t("tema_vortex"), idiomas::t("tema_vortex_desc")),
        theme::EstiloTema::Forge => (idiomas::t("tema_forge"), idiomas::t("tema_forge_desc")),
        theme::EstiloTema::Neon => (idiomas::t("tema_neon"), idiomas::t("tema_neon_desc")),
        theme::EstiloTema::Pulso => (idiomas::t("tema_pulso"), idiomas::t("tema_pulso_desc")),
        theme::EstiloTema::Voltio => (idiomas::t("tema_voltio"), idiomas::t("tema_voltio_desc")),
    };
    // Miniatura de tema 0.6.4: alto 160, mitad del ancho, hueco 14.
    let ancho = ((ui.available_width() - 14.0) / 2.0).clamp(240.0, 380.0);
    let (rect, hit) = ui.allocate_exact_size(Vec2::new(ancho, 160.0), Sense::click());
    let p = ui.painter_at(rect);
    let hover = ui.ctx().animate_bool_with_time(
        egui::Id::new(("tarjeta_tema", estilo.id())),
        hit.hovered() || seleccionado,
        0.18,
    );
    let rgb = |c: [u8; 3]| Color32::from_rgb(c[0], c[1], c[2]);
    p.rect_filled(rect.translate(Vec2::new(0.0, 5.0)), 16.0, color_alpha(Color32::BLACK, 70));
    p.rect_filled(rect, 16.0, rgb(preset.bg));
    p.rect_stroke(
        rect,
        16.0,
        Stroke::new(
            1.0 + 1.2 * hover,
            if seleccionado || hit.hovered() {
                rgb(preset.accent)
            } else {
                theme::mezcla(rgb(preset.card), rgb(preset.accent), 0.25)
            },
        ),
    );
    // Miniatura como Gemini: cuatro tarjetas de dispositivo, con
    // las siluetas en los colores del tema de la miniatura.
    let tema_actual = theme::current();
    theme::set(preset);
    for (i, tipo) in ["raton", "teclado", "auriculares", "placa"].into_iter().enumerate() {
        let tarjeta = Rect::from_min_size(
            rect.min + Vec2::new(16.0 + i as f32 * ((rect.width() - 32.0) / 4.0), 62.0),
            Vec2::new((rect.width() - 44.0) / 4.0, 78.0),
        );
        p.rect_filled(tarjeta, 10.0, rgb(preset.card));
        p.rect_stroke(tarjeta, 10.0, Stroke::new(1.2_f32, if i == 0 { rgb(preset.accent) } else { theme::mezcla(rgb(preset.card), rgb(preset.accent2), 0.45) }));
        vortex::silueta(&p, tarjeta.shrink(7.0), tipo);
    }
    theme::set(tema_actual);
    let texto_color = if preset.es_claro() {
        Color32::from_rgb(22, 30, 44)
    } else {
        Color32::from_rgb(238, 245, 250)
    };
    let x_texto = rect.min.x + 16.0;
    p.text(
        Pos2::new(x_texto, rect.min.y + 12.0),
        egui::Align2::LEFT_TOP,
        nombre,
        FontId::proportional(19.0),
        texto_color,
    );
    let galley = p.layout(
        descripcion.to_string(),
        FontId::proportional(12.5),
        rgb(preset.muted),
        rect.width() - 60.0,
    );
    p.galley(Pos2::new(x_texto, rect.min.y + 36.0), galley, rgb(preset.muted));
    // Barra de luz inferior con los dos acentos del tema.
    for i in 0..24 {
        let t = i as f32 / 23.0;
        let x0 = rect.min.x + 14.0 + (rect.width() - 28.0) * (i as f32 / 24.0);
        let x1 = rect.min.x + 14.0 + (rect.width() - 28.0) * ((i + 1) as f32 / 24.0);
        p.rect_filled(
            Rect::from_min_max(Pos2::new(x0, rect.max.y - 9.0), Pos2::new(x1, rect.max.y - 6.0)),
            1.5,
            theme::mezcla(rgb(preset.accent), rgb(preset.accent2), t),
        );
    }
    if seleccionado {
        let centro = Pos2::new(rect.max.x - 22.0, rect.min.y + 22.0);
        p.circle_filled(centro, 11.0, rgb(preset.accent));
        p.text(
            centro,
            egui::Align2::CENTER_CENTER,
            "✓",
            FontId::proportional(13.0),
            theme::texto_sobre(rgb(preset.accent)),
        );
    }
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, nombre));
    hit.clicked()
}

/// Iconos vectoriales propios de navegación, sin marcas ni emoji.
fn icono_pagina(p: &egui::Painter, rect: Rect, page: Page, color: Color32) {
    let c = rect.center();
    let w = rect.width();
    let trazo = Stroke::new(2.0_f32, color);
    let trazo2 = Stroke::new(2.0_f32, theme::accent2());
    match page {
        Page::Home => {
            for (dx, dy) in [(-0.22, -0.22), (0.08, -0.22), (-0.22, 0.08), (0.08, 0.08)] {
                let celda = Rect::from_min_size(
                    Pos2::new(c.x + w * dx, c.y + w * dy),
                    Vec2::splat(w * 0.24),
                );
                p.rect_stroke(celda, 3.0, trazo);
            }
            p.circle_filled(Pos2::new(c.x + w * 0.2, c.y + w * 0.2), 2.4, theme::accent());
        }
        Page::Mouse => {
            let cuerpo = Rect::from_center_size(c, Vec2::new(w * 0.46, w * 0.72));
            p.rect_stroke(cuerpo, w * 0.23, trazo);
            p.line_segment(
                [Pos2::new(c.x, cuerpo.min.y + 3.0), Pos2::new(c.x, c.y - w * 0.08)],
                trazo2,
            );
        }
        Page::Headset => {
            let radio = w * 0.32;
            let puntos: Vec<Pos2> = (0..=20)
                .map(|i| {
                    let angulo = std::f32::consts::PI * (1.0 - i as f32 / 20.0);
                    Pos2::new(c.x + radio * angulo.cos(), c.y + w * 0.14 - radio * angulo.sin())
                })
                .collect();
            p.add(egui::Shape::line(puntos, trazo));
            for lado in [-1.0, 1.0] {
                let copa = Rect::from_center_size(
                    Pos2::new(c.x + lado * radio, c.y + w * 0.18),
                    Vec2::new(w * 0.17, w * 0.32),
                );
                p.rect_filled(copa, 4.0, theme::accent2());
            }
        }
        Page::Keyboard => {
            let cuerpo = Rect::from_center_size(c, Vec2::new(w * 0.82, w * 0.5));
            p.rect_stroke(cuerpo, 5.0, trazo);
            for fila in 0..2 {
                for col in 0..5 {
                    let punto = Pos2::new(
                        cuerpo.min.x + w * (0.15 + 0.14 * col as f32),
                        cuerpo.min.y + w * (0.15 + 0.18 * fila as f32),
                    );
                    p.circle_filled(punto, 2.0, theme::accent2());
                }
            }
        }
        Page::Iluminacion => {
            p.circle_stroke(c, w * 0.19, trazo);
            p.circle_filled(c, w * 0.08, theme::accent());
            for i in 0..8 {
                let angulo = i as f32 * std::f32::consts::PI / 4.0;
                let desde = Pos2::new(c.x + w * 0.28 * angulo.cos(), c.y + w * 0.28 * angulo.sin());
                let hasta = Pos2::new(c.x + w * 0.38 * angulo.cos(), c.y + w * 0.38 * angulo.sin());
                p.line_segment([desde, hasta], trazo2);
            }
        }
        Page::Macros => {
            let tecla = Rect::from_center_size(c, Vec2::splat(w * 0.68));
            p.rect_stroke(tecla, 7.0, trazo);
            let rayo = [
                Pos2::new(c.x + w * 0.08, c.y - w * 0.24),
                Pos2::new(c.x - w * 0.13, c.y + w * 0.03),
                Pos2::new(c.x - w * 0.01, c.y + w * 0.03),
                Pos2::new(c.x - w * 0.08, c.y + w * 0.24),
                Pos2::new(c.x + w * 0.14, c.y - w * 0.04),
                Pos2::new(c.x + w * 0.01, c.y - w * 0.04),
            ];
            p.add(egui::Shape::convex_polygon(rayo.to_vec(), theme::accent(), Stroke::NONE));
        }
        Page::Deteccion => {
            let centro = c + Vec2::new(-w * 0.07, -w * 0.07);
            p.circle_stroke(centro, w * 0.27, trazo);
            p.line_segment(
                [
                    Pos2::new(centro.x + w * 0.19, centro.y + w * 0.19),
                    Pos2::new(c.x + w * 0.34, c.y + w * 0.34),
                ],
                trazo2,
            );
            p.circle_filled(centro, 2.6, theme::accent());
        }
        Page::Updates => {
            let puntos: Vec<Pos2> = (0..=24)
                .map(|i| {
                    let angulo = -0.5 + i as f32 / 24.0 * std::f32::consts::TAU * 0.82;
                    Pos2::new(c.x + w * 0.3 * angulo.cos(), c.y + w * 0.3 * angulo.sin())
                })
                .collect();
            p.add(egui::Shape::line(puntos, trazo));
            let punta = Pos2::new(c.x + w * 0.3 * (-0.5f32).cos(), c.y + w * 0.3 * (-0.5f32).sin());
            p.add(egui::Shape::convex_polygon(
                vec![
                    punta + Vec2::new(w * 0.16, -w * 0.02),
                    punta + Vec2::new(-w * 0.03, -w * 0.16),
                    punta + Vec2::new(-w * 0.02, w * 0.1),
                ],
                theme::accent(),
                Stroke::NONE,
            ));
        }
        Page::Ajustes => {
            for (i, fraccion) in [0.3, 0.68, 0.45].into_iter().enumerate() {
                let y = c.y + (i as f32 - 1.0) * w * 0.24;
                p.line_segment(
                    [Pos2::new(c.x - w * 0.34, y), Pos2::new(c.x + w * 0.34, y)],
                    Stroke::new(2.0_f32, theme::muted()),
                );
                p.circle_filled(
                    Pos2::new(c.x - w * 0.34 + w * 0.68 * fraccion, y),
                    4.0,
                    if i == 1 { theme::accent2() } else { theme::accent() },
                );
            }
        }
    }
}

/// Botón de navegación lateral grande y limpio, con icono propio,
/// barra de luz en el seleccionado y transición al pasar el ratón.
fn boton_navegacion(ui: &mut egui::Ui, page: Page, label: &str, seleccionado: bool) -> bool {
    let (rect, hit) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::click());
    let p = ui.painter_at(rect);
    let hover = ui.ctx().animate_bool_with_time(
        egui::Id::new(("nav_khaos", label)),
        hit.hovered() || seleccionado,
        0.18,
    );
    if seleccionado || hover > 0.01 {
        let relleno = theme::mezcla(
            theme::card(),
            theme::accent(),
            if seleccionado { 0.26 } else { 0.10 * hover },
        );
        p.rect_filled(rect, 12.0, relleno);
        p.rect_stroke(
            rect,
            12.0,
            Stroke::new(1.0_f32, color_alpha(theme::accent(), if seleccionado { 190 } else { 90 })),
        );
    }
    if seleccionado {
        degradado_luz(
            &p,
            Rect::from_min_max(
                Pos2::new(rect.min.x + 2.0, rect.min.y + 9.0),
                Pos2::new(rect.min.x + 6.0, rect.max.y - 9.0),
            ),
            255,
        );
    }
    let icono_rect = Rect::from_center_size(
        Pos2::new(rect.min.x + 30.0, rect.center().y),
        Vec2::splat(30.0),
    );
    p.rect_filled(
        icono_rect.expand(3.0),
        10.0,
        theme::mezcla(theme::bg(), theme::accent(), if seleccionado { 0.30 } else { 0.12 }),
    );
    icono_pagina(
        &p,
        icono_rect,
        page,
        if seleccionado { theme::brillo() } else { theme::texto() },
    );
    p.text(
        Pos2::new(rect.min.x + 56.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(15.5),
        if seleccionado { theme::texto() } else { theme::mezcla(theme::texto(), theme::muted(), 0.25) },
    );
    if seleccionado || hit.hovered() {
        p.text(
            Pos2::new(rect.max.x - 16.0, rect.center().y),
            egui::Align2::CENTER_CENTER,
            "›",
            FontId::proportional(22.0),
            theme::accent(),
        );
    }
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    hit.clicked()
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
    tipo: universal::Tipo,
) -> bool {
    let (rect, hit) = ui.allocate_exact_size(Vec2::new(w, 278.0), Sense::click());
    let p = ui.painter_at(rect);
    let active = hit.hovered() || hit.has_focus();
    let hover = ui.ctx().animate_bool_with_time(
        egui::Id::new(("device_tile", name)),
        active,
        0.18,
    );
    // Sombra y resplandor de acento al pasar el ratón.
    p.rect_filled(
        rect.translate(Vec2::new(0.0, 7.0 + 3.0 * hover)),
        18.0,
        color_alpha(Color32::BLACK, 85),
    );
    if hover > 0.01 {
        p.rect_stroke(
            rect.expand(2.0 + 3.0 * hover),
            20.0,
            Stroke::new(2.0_f32, color_alpha(theme::accent(), (70.0 * hover) as u8)),
        );
    }
    // Tarjeta grafito con degradado sutil propio (acento -> violeta).
    p.rect_filled(rect, 18.0, theme::card());
    for i in 0..48 {
        let t = i as f32 / 47.0;
        let y0 = rect.min.y + rect.height() * t;
        let y1 = rect.min.y + rect.height() * ((i + 1) as f32 / 48.0);
        let color = theme::mezcla(
            theme::card(),
            theme::mezcla(theme::accent(), theme::accent2(), t),
            0.07 * (1.0 - t),
        );
        p.rect_filled(
            Rect::from_min_max(Pos2::new(rect.min.x + 2.0, y0), Pos2::new(rect.max.x - 2.0, y1)),
            16.0,
            color,
        );
    }
    p.rect_stroke(
        rect,
        18.0,
        Stroke::new(1.0 + hover, if active { theme::accent() } else { theme::borde() }),
    );
    // Barra superior de luz con el degradado de identidad Khaos.
    degradado_luz(
        &p,
        Rect::from_min_max(
            Pos2::new(rect.min.x + 16.0, rect.min.y + 4.0),
            Pos2::new(rect.max.x - 16.0, rect.min.y + 8.0),
        ),
        235,
    );
    // Escenario interior donde luce la imagen o silueta.
    let escenario = Rect::from_min_max(
        Pos2::new(rect.min.x + 16.0, rect.min.y + 52.0),
        Pos2::new(rect.max.x - 16.0, rect.min.y + 188.0),
    );
    p.rect_filled(escenario, 14.0, theme::mezcla(theme::bg(), theme::accent2(), 0.10));
    for i in 0..10 {
        let t = i as f32 / 9.0;
        p.circle_filled(
            escenario.center(),
            78.0 * (1.0 - t * 0.75),
            theme::mezcla(
                theme::mezcla(theme::bg(), theme::accent2(), 0.10),
                theme::accent(),
                if on { 0.03 + 0.10 * t } else { 0.02 + 0.05 * t },
            ),
        );
    }
    p.rect_stroke(escenario, 14.0, Stroke::new(1.0_f32, color_alpha(theme::accent(), 55)));
    let anchor = rect.left_top();
    let t = |x, y| anchor + Vec2::new(x, y);
    // Pastilla de estado de conexión.
    let estado_texto = if on { idiomas::t("conectado") } else { idiomas::t("sin_lectura") };
    let pastilla = Rect::from_min_size(t(16.0, 16.0), Vec2::new(126.0, 26.0));
    p.rect_filled(pastilla, 13.0, theme::bg());
    p.rect_stroke(
        pastilla,
        13.0,
        Stroke::new(1.0_f32, if on { theme::correcto() } else { theme::borde() }),
    );
    p.text(
        pastilla.center(),
        egui::Align2::CENTER_CENTER,
        estado_texto,
        FontId::proportional(12.5),
        if on { theme::correcto() } else { theme::muted() },
    );
    // Anillo de batería arriba a la derecha.
    let centro_anillo = Pos2::new(rect.max.x - 40.0, rect.min.y + 40.0);
    p.circle_stroke(centro_anillo, 24.0, Stroke::new(5.0_f32, theme::borde()));
    if let Some(nivel) = charge.filter(|_| on) {
        let fraccion = (nivel.min(100) as f32) / 100.0;
        let pasos = (fraccion * 40.0).ceil() as usize;
        let puntos: Vec<Pos2> = (0..=pasos)
            .map(|i| {
                let angulo = -std::f32::consts::FRAC_PI_2
                    + std::f32::consts::TAU * fraccion * (i as f32 / pasos.max(1) as f32);
                Pos2::new(
                    centro_anillo.x + 24.0 * angulo.cos(),
                    centro_anillo.y + 24.0 * angulo.sin(),
                )
            })
            .collect();
        let color_anillo = if nivel <= 20 {
            theme::peligro()
        } else if nivel <= 40 {
            theme::advertencia()
        } else {
            theme::correcto()
        };
        p.add(egui::Shape::line(puntos, Stroke::new(5.0_f32, color_anillo)));
        p.text(
            centro_anillo,
            egui::Align2::CENTER_CENTER,
            format!("{nivel}%"),
            FontId::proportional(12.0),
            theme::texto(),
        );
    } else {
        p.text(
            centro_anillo,
            egui::Align2::CENTER_CENTER,
            "—",
            FontId::proportional(14.0),
            theme::muted(),
        );
    }
    if let Some(photo) = photo {
        let scale = (w.min(252.0) / photo.size_vec2().x).min(130.0 / photo.size_vec2().y);
        let image_rect = Rect::from_center_size(
            rect.center_top() + Vec2::new(0.0, 120.0),
            photo.size_vec2() * scale,
        );
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        p.image(photo.id(), image_rect, uv, Color32::WHITE);
    } else {
        let icono = Rect::from_center_size(
            rect.center_top() + Vec2::new(0.0, 120.0),
            Vec2::new(150.0, 118.0),
        );
        silueta_dispositivo(&p, icono, tipo);
    }
    p.text(
        t(18.0, 202.0),
        egui::Align2::LEFT_TOP,
        kind,
        FontId::proportional(11.0),
        theme::accent(),
    );
    p.text(
        t(18.0, 217.0),
        egui::Align2::LEFT_TOP,
        name,
        FontId::proportional(28.0),
        theme::texto(),
    );
    p.text(
        t(18.0, 250.0),
        egui::Align2::LEFT_TOP,
        format!("{} {} · {}", idiomas::t("bateria"), battery(charge), state.label()),
        FontId::proportional(12.5),
        theme::muted(),
    );
    p.text(
        t(w - 20.0, 232.0),
        egui::Align2::RIGHT_TOP,
        "›",
        FontId::proportional(30.0),
        theme::accent(),
    );
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    hit.clicked()
}

impl Panel {
    /// Detección universal, herramientas, permisos, perfiles
    /// exportables y catálogo consultable de dispositivos.

    /// Editor universal: todo lo que la vía Linux del dispositivo
    /// permita, y lo demás como no disponible con su motivo.
    fn editor_dispositivo(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        busy: bool,
        d: &universal::Detectado,
    ) {
        egui::Frame::none()
            .fill(theme::bg())
            .rounding(12.0)
            .stroke(Stroke::new(1.0_f32, theme::accent()))
            .inner_margin(14.0)
            .show(ui, |ui| {
                let nombre_mostrado = nombres::para_detectado(d, &self.catalogo);
                ui.heading(format!("{}: {}", idiomas::t("editor_titulo"), nombre_mostrado.titulo));
                ui.small(&nombre_mostrado.subtitulo);
                // Imagen original del modelo o silueta honesta.
                let titulo_editor = nombre_mostrado.titulo.clone();
                match self.textura_modelo(ctx, &titulo_editor) {
                    Some(textura) => {
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(260.0, 200.0), Sense::hover());
                        vortex::imagen_dispositivo(ui.painter(), rect, &textura);
                    }
                    None => {
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(260.0, 200.0), Sense::hover());
                        let tipo = match d.tipo {
                            universal::Tipo::Raton => "raton",
                            universal::Tipo::Teclado => "teclado",
                            universal::Tipo::Auriculares => "auriculares",
                            _ => "placa",
                        };
                        vortex::silueta(ui.painter(), rect, tipo);
                        ui.small("Sin imagen del modelo");
                    }
                }
                ui.small(imagenes::seleccionar(&titulo_editor).etiqueta());
                self.controles_foto(ui, &titulo_editor);
                ui.separator();
                let entrada = base_datos::cruzar(&self.catalogo, &d.nombre, &d.detalle);
                for control in editor::controles_para(d, entrada) {
                    if control.disponible {
                        ui.label(format!("✓ {} — {}", control.titulo, control.motivo));
                    } else {
                        ui.label(
                            RichText::new(format!(
                                "○ {}: no disponible. {}",
                                control.titulo, control.motivo
                            ))
                            .color(theme::muted()),
                        );
                    }
                }
                ui.separator();
                // Colores por OpenRGB genérico
                if let Some(indice) = d.indice_openrgb {
                    ui.heading("Colores y efectos");
                    ui.horizontal_wrapped(|ui| {
                        for efecto in iluminacion::Efecto::ALL {
                            ui.selectable_value(&mut self.luz_ajuste.efecto, efecto, efecto.label());
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.color_edit_button_srgb(&mut self.luz_ajuste.color);
                        ui.add(egui::Slider::new(&mut self.luz_ajuste.brillo, 0..=100).text("Brillo %"));
                        if self.luz_ajuste.efecto.usa_velocidad() {
                            ui.add(egui::Slider::new(&mut self.luz_ajuste.velocidad, 0..=100).text("Velocidad %"));
                        }
                    });
                    if ui.add_enabled(!busy, accent_button("Aplicar colores a este dispositivo")).clicked() {
                        let ajuste = self.luz_ajuste;
                        let visto = iluminacion::VistoOpenRgb {
                            indice,
                            nombre: d.nombre.clone(),
                            modos: d.modos.clone(),
                            zonas: d.zonas.clone(),
                        };
                        self.run(ctx, move || {
                            ResultJob::Texto(iluminacion::aplicar_indice(&visto, &ajuste))
                        });
                    }
                }
                // Ratón libratbag: PPP y frecuencia
                if d.via == "libratbag" && !d.id.is_empty() {
                    ui.heading("Ratón: PPP y frecuencia");
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::Slider::new(&mut self.editor_dpi, 100..=25600).text("PPP"));
                        if ui.add_enabled(!busy, egui::Button::new("Enviar PPP (perfil 0, etapa 0)")).clicked() {
                            let (id, dpi) = (d.id.clone(), self.editor_dpi);
                            self.run(ctx, move || {
                                ResultJob::Texto(editor::enviar_dpi_ratbag(&id, 0, 0, dpi))
                            });
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        for hz in [125u16, 250, 500, 1000] {
                            ui.selectable_value(&mut self.editor_hz, hz, format!("{hz} Hz"));
                        }
                        if ui.add_enabled(!busy, egui::Button::new("Enviar frecuencia (perfil 0)")).clicked() {
                            let (id, hz) = (d.id.clone(), self.editor_hz);
                            self.run(ctx, move || {
                                ResultJob::Texto(editor::enviar_frecuencia_ratbag(&id, 0, hz))
                            });
                        }
                    });
                    ui.small("Macros en botones y memoria integrada: en la sección Ratón y en «Memoria integrada» de esta página, con doble confirmación.");
                }
                // Auriculares HeadsetControl genérico
                if d.via == "HeadsetControl" {
                    ui.heading("Auriculares");
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::Slider::new(&mut self.editor_sidetone, 0..=128).text("Retorno de micrófono"));
                        if ui.add_enabled(!busy, egui::Button::new("Aplicar retorno")).clicked() {
                            let (id, n) = (d.id.clone(), self.editor_sidetone);
                            self.run(ctx, move || {
                                ResultJob::Texto(editor::headset_ajuste(&id, Some(n), None))
                            });
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui.add_enabled(!busy, egui::Button::new("Luces encender")).clicked() {
                            let id = d.id.clone();
                            self.run(ctx, move || {
                                ResultJob::Texto(editor::headset_ajuste(&id, None, Some(true)))
                            });
                        }
                        if ui.add_enabled(!busy, egui::Button::new("Luces apagar")).clicked() {
                            let id = d.id.clone();
                            self.run(ctx, move || {
                                ResultJob::Texto(editor::headset_ajuste(&id, None, Some(false)))
                            });
                        }
                    });
                }
                if d.tipo == universal::Tipo::Teclado {
                    ui.small("Macros por combinación de teclas: en la sección Teclado, con la línea bind de Hyprland generada.");
                }
            });
    }

    /// BIOS de la placa: detectar, buscar en la web oficial y
    /// descargar con confirmación. Nunca flashear.
    fn caja_bios(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, busy: bool) {
        box_frame().show(ui, |ui| {
            ui.heading(idiomas::t("bios_titulo"));
            ui.label(
                "Khaos detecta tu placa y busca en la web oficial del fabricante si hay                  una BIOS más nueva para ese modelo exacto. Si la hay, puedes descargarla                  aquí con tu confirmación y queda preparada con instrucciones paso a paso.                  Khaos nunca flashea la BIOS ni toca Secure Boot: la actualización la                  haces tú desde la propia BIOS (Q-Flash o equivalente).",
            );
            if self.bios_placa.is_none() {
                self.bios_placa = Some(bios::leer_placa(std::path::Path::new(
                    "/sys/class/dmi/id",
                )));
            }
            match &self.bios_placa {
                Some(Ok(placa)) => {
                    ui.label(format!(
                        "Placa: {} {} · BIOS instalada: {}{}",
                        placa.fabricante,
                        placa.modelo,
                        placa.version_bios,
                        if placa.fecha_bios.is_empty() {
                            String::new()
                        } else {
                            format!(" ({})", placa.fecha_bios)
                        }
                    ));
                    let placa = placa.clone();
                    if ui
                        .add_enabled(!busy, accent_button("Buscar BIOS en la web oficial"))
                        .clicked()
                    {
                        let placa_busqueda = placa.clone();
                        self.run(ctx, move || {
                            ResultJob::BiosBusqueda(
                                bios::buscar_bios(&placa_busqueda)
                                    .map(|b| (placa_busqueda.clone(), b)),
                            )
                        });
                    }
                    if let Some(disponible) = self.bios_disponible.clone() {
                        ui.label(
                            RichText::new(format!(
                                "BIOS {} disponible en la web oficial.",
                                disponible.version
                            ))
                            .strong()
                            .color(theme::accent()),
                        );
                        ui.small(&disponible.url_pagina);
                        if !self.bios_confirmar_descarga {
                            if ui
                                .add_enabled(!busy, egui::Button::new("Descargar BIOS"))
                                .clicked()
                            {
                                self.bios_confirmar_descarga = true;
                            }
                        } else {
                            ui.label(
                                "Se descargará el fichero oficial y quedará en una carpeta                                  aparte con instrucciones. No se instala ni se flashea nada.",
                            );
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .add_enabled(
                                        !busy,
                                        accent_button("Confirmar descarga de la BIOS"),
                                    )
                                    .clicked()
                                {
                                    let (placa, disponible) =
                                        (placa.clone(), disponible.clone());
                                    self.run(ctx, move || {
                                        ResultJob::BiosDescarga(bios::descargar_bios(
                                            &placa, &disponible,
                                        ))
                                    });
                                }
                                if ui.button(idiomas::t("upd_ahora_no")).clicked() {
                                    self.bios_confirmar_descarga = false;
                                }
                            });
                        }
                    }
                }
                Some(Err(e)) => {
                    ui.label(RichText::new(e).color(theme::peligro()));
                }
                None => {}
            }
        });
    }

    fn pagina_deteccion(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, busy: bool) {
        self.vortex_catalogo(ui, ctx, busy);
        title(
            ui,
            idiomas::t("titulo_deteccion"),
            idiomas::t("sub_deteccion"),
        );
        box_frame().show(ui, |ui| {
            ui.heading(idiomas::t("buscar_dispositivos"));
            ui.label("Khaos cruza lo que ven OpenRGB, libratbag, HeadsetControl y el kernel con su base de datos. Solo se muestran capacidades que cada herramienta declara; lo demás queda «Sin verificar».");
            if ui.add_enabled(!busy, accent_button(idiomas::t("buscar_dispositivos"))).clicked() {
                self.run(ctx, || ResultJob::Inventario(universal::detectar_todo()));
            }
            match &self.inventario {
                None => {
                    ui.label("Todavía no se ha buscado en esta sesión.");
                }
                Some(inv) => {
                    for aviso in &inv.avisos {
                        ui.small(RichText::new(aviso).color(theme::muted()));
                    }
                    if inv.dispositivos.is_empty() {
                        ui.heading(idiomas::t("sin_dispositivos"));
                        for paso in inv.pasos_sin_hardware() {
                            ui.label(format!("• {paso}"));
                        }
                    }
                    let dispositivos = inv.dispositivos.clone();
                    for (indice, d) in dispositivos.iter().enumerate() {
                        ui.add_space(8.0);
                        egui::Frame::none()
                            .fill(theme::bg())
                            .rounding(10.0)
                            .stroke(Stroke::new(1.0_f32, theme::borde()))
                            .inner_margin(12.0)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (rect, _) =
                                        ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                                    icono_generico(ui.painter(), rect, d.tipo);
                                    ui.vertical(|ui| {
                                        let nombre_mostrado = nombres::para_detectado(d, &self.catalogo);
                                        ui.strong(&nombre_mostrado.titulo);
                                        ui.small(format!(
                                            "{}{}",
                                            nombre_mostrado.subtitulo,
                                            d.bateria
                                                .map(|b| format!(" · batería {b} %"))
                                                .unwrap_or_else(|| " · batería sin lectura".into())
                                        ));
                                    });
                                });
                                for capacidad in &d.capacidades {
                                    ui.label(format!("✓ {capacidad}"));
                                }
                                ui.small(RichText::new(&d.detalle).color(theme::muted()));
                                match base_datos::cruzar(&self.catalogo, &d.nombre, &d.detalle) {
                                    Some(entrada) => {
                                        ui.small(
                                            RichText::new(format!(
                                                "En el catálogo Khaos: {} · vías {} · {}",
                                                entrada.nombre_completo(),
                                                entrada.vias.join(", "),
                                                entrada.notas
                                            ))
                                            .color(theme::accent()),
                                        );
                                    }
                                    None => {
                                        ui.small(RichText::new(
                                            "No está en el catálogo Khaos todavía: tarjeta genérica honesta con lo detectado. Lo que falte (luces, macros, memoria) depende de que OpenRGB, libratbag o HeadsetControl lo soporten.",
                                        ).color(theme::muted()));
                                    }
                                }
                                let editando = self.editor_seleccion == Some(indice);
                                if ui.button(if editando { "Cerrar editor" } else { "Editar dispositivo" }).clicked() {
                                    self.editor_seleccion = if editando { None } else { Some(indice) };
                                }
                            });
                    }
                    if let Some(indice) = self.editor_seleccion {
                        if let Some(d) = dispositivos.get(indice).cloned() {
                            ui.add_space(12.0);
                            self.editor_dispositivo(ui, ctx, busy, &d);
                        }
                    }
                }
            }
        });
        ui.add_space(14.0);
        box_frame().show(ui, |ui| {
            ui.heading(idiomas::t("herramientas"));
            ui.label("Khaos no instala nada por su cuenta: copia el comando de tu distribución y ejecútalo tú.");
            let herramientas = self
                .inventario
                .as_ref()
                .map(|inv| inv.herramientas.clone())
                .unwrap_or_else(universal::herramientas);
            for h in &herramientas {
                ui.add_space(6.0);
                if h.instalada {
                    ui.label(format!("● {} instalado · {}", h.nombre, h.para_que));
                } else {
                    ui.label(format!("○ {} no está instalado", h.nombre));
                    ui.small(h.aviso_falta());
                    ui.horizontal_wrapped(|ui| {
                        for (distro, comando) in [
                            ("Arch/CachyOS", h.comando_arch),
                            ("Debian/Ubuntu", h.comando_debian),
                            ("Fedora", h.comando_fedora),
                        ] {
                            if ui.button(format!("Copiar ({distro})")).clicked() {
                                ui.ctx().copy_text(comando.to_string());
                                self.notice = Some((true, format!("Comando copiado: {comando}")));
                            }
                        }
                    });
                }
            }
        });
        ui.add_space(14.0);
        box_frame().show(ui, |ui| {
            ui.heading(idiomas::t("memoria_integrada"));
            ui.label(base_datos::NOTA_MEMORIA_INTEGRADA);
            ui.small("Ejemplo: el G502 HERO guarda sus perfiles en el propio ratón. Léelos aquí con libratbag; para escribir una macro en un botón onboard usa la sección Ratón, con doble confirmación. Nunca se simula una escritura.");
            if ui.add_enabled(!busy, egui::Button::new("Buscar ratones con libratbag")).clicked() {
                self.run(ctx, || ResultJob::Ratones(macros_dispositivos::listar_ratones()));
            }
            let ratones = self.ratones_ratbag.clone();
            for (id, modelo) in &ratones {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("{modelo} ({id})"));
                    if ui.add_enabled(!busy, egui::Button::new("Leer memoria integrada")).clicked() {
                        let id = id.clone();
                        self.run(ctx, move || {
                            ResultJob::Texto(
                                base_datos::leer_memoria_integrada(&id).map(|info| {
                                    format!(
                                        "{}: {} perfil(es) onboard [{}], {} botón(es) y {} resolución(es) declaradas por libratbag.",
                                        if info.modelo.is_empty() { "Ratón" } else { &info.modelo },
                                        info.perfiles.len(),
                                        info.perfiles.join(" · "),
                                        info.botones,
                                        info.resoluciones.len()
                                    )
                                }),
                            )
                        });
                    }
                });
            }
            if ratones.is_empty() {
                ui.small("Sin ratones de libratbag todavía: conecta el ratón por cable y busca. Hasta entonces, «Sin lectura».");
            }
        });
        ui.add_space(14.0);
        box_frame().show(ui, |ui| {
            ui.heading(idiomas::t("permisos_udev"));
            ui.label("Si una herramienta ve el dispositivo pero no puede leerlo, suelen faltar permisos. Estas reglas dan acceso a tu sesión; revísalas antes de instalarlas. Khaos no escribe en /etc sin tu doble confirmación y el diálogo del sistema pide la contraseña (Khaos nunca la pide ni la guarda).");
            ui.code(universal::REGLAS_UDEV);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Copiar reglas udev").clicked() {
                    ui.ctx().copy_text(universal::REGLAS_UDEV.to_string());
                    self.notice = Some((true, format!(
                        "Reglas copiadas. Guárdalas en {} y recarga udev.",
                        universal::RUTA_REGLAS_UDEV
                    )));
                }
            });
            ui.checkbox(&mut self.udev_confirmar_1, "He leído las reglas y quiero instalarlas");
            ui.checkbox(&mut self.udev_confirmar_2, "Confirmo escribir en /etc/udev/rules.d/60-khaos.rules");
            let puede = !busy && self.udev_confirmar_1 && self.udev_confirmar_2;
            if ui.add_enabled(puede, accent_button("Instalar reglas udev")).clicked() {
                self.udev_confirmar_1 = false;
                self.udev_confirmar_2 = false;
                self.run(ctx, || ResultJob::Texto(universal::instalar_reglas_udev(true)));
            }
        });
        ui.add_space(14.0);
        box_frame().show(ui, |ui| {
            ui.heading(idiomas::t("perfil_exportable"));
            ui.label("Exporta iluminación, macros y combinaciones de teclado a JSON para compartirlo o guardarlo. Al importar se valida todo antes de aplicar nada.");
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.perfil_nombre_exportar)
                    .hint_text("Nombre del perfil")
                    .char_limit(45));
                if ui.button(idiomas::t("exportar_perfil")).clicked() {
                    let nombre = if self.perfil_nombre_exportar.trim().is_empty() {
                        self.perfil_activo.clone()
                    } else {
                        self.perfil_nombre_exportar.trim().to_string()
                    };
                    match universal::exportar_perfil(
                        &nombre,
                        &self.luz_config,
                        &self.macros,
                        &self.asignaciones_teclado,
                    ) {
                        Ok(texto) => {
                            self.perfil_exportado = texto;
                            self.notice = Some((true, "Perfil exportado: cópialo de la caja de abajo.".into()));
                        }
                        Err(e) => self.notice = Some((false, e)),
                    }
                }
                if ui.add_enabled(!self.perfil_exportado.is_empty(), egui::Button::new("Copiar perfil exportado")).clicked() {
                    ui.ctx().copy_text(self.perfil_exportado.clone());
                    self.notice = Some((true, "Perfil copiado al portapapeles.".into()));
                }
            });
            if !self.perfil_exportado.is_empty() {
                ui.add(egui::TextEdit::multiline(&mut self.perfil_exportado)
                    .desired_rows(6)
                    .desired_width(f32::INFINITY));
            }
            ui.add_space(8.0);
            ui.label("Importar: pega aquí un perfil de Khaos y pulsa Importar. Sustituye iluminación, macros y combinaciones actuales tras validar.");
            ui.add(egui::TextEdit::multiline(&mut self.perfil_a_importar)
                .hint_text("Pega el JSON del perfil")
                .desired_rows(6)
                .desired_width(f32::INFINITY));
            if ui.add_enabled(!self.perfil_a_importar.trim().is_empty(), accent_button(idiomas::t("importar_perfil"))).clicked() {
                match universal::importar_perfil(&self.perfil_a_importar) {
                    Ok(perfil) => {
                        let resultado = iluminacion::guardar(&perfil.iluminacion)
                            .and_then(|()| macro_pad::save(&perfil.macros))
                            .and_then(|()| {
                                macros_dispositivos::guardar_asignaciones(&perfil.teclado)
                            });
                        match resultado {
                            Ok(()) => {
                                self.perfil_activo = perfil.nombre.clone();
                                self.luz_config = perfil.iluminacion;
                                self.macros = perfil.macros;
                                self.asignaciones_teclado = perfil.teclado;
                                self.perfil_a_importar.clear();
                                self.notice = Some((true, format!(
                                    "Perfil «{}» importado y activo.",
                                    self.perfil_activo
                                )));
                            }
                            Err(e) => self.notice = Some((false, e)),
                        }
                    }
                    Err(e) => self.notice = Some((false, e)),
                }
            }
        });
        ui.add_space(14.0);
        box_frame().show(ui, |ui| {
            ui.heading(idiomas::t("catalogo"));
            ui.label(format!(
                "{} dispositivos · base de datos {} · actualizable sin recompilar en ~/.config/khos-rust/dispositivos.json",
                self.catalogo.entradas.len(),
                self.catalogo.origen
            ));
            if let Some(aviso) = &self.catalogo_aviso {
                ui.colored_label(theme::peligro(), aviso);
            }
            ui.label("Consulta antes de comprar o conectar: qué vías lo controlan en Linux y qué capacidades constan. Lo marcado «Sin verificar» no está probado en hardware real por Khaos.");
            ui.add(egui::TextEdit::singleline(&mut self.busqueda_catalogo)
                .hint_text(idiomas::t("buscar_catalogo_hint"))
                .desired_width(f32::INFINITY)
                .char_limit(60));
            let resultados: Vec<base_datos::Entrada> =
                base_datos::buscar(&self.catalogo, &self.busqueda_catalogo)
                    .into_iter()
                    .cloned()
                    .collect();
            ui.small(format!("{} {}", resultados.len(), idiomas::t("resultados")));
            for entrada in &resultados {
                ui.add_space(8.0);
                egui::Frame::none()
                    .fill(theme::bg())
                    .rounding(10.0)
                    .stroke(Stroke::new(1.0_f32, theme::borde()))
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.strong(entrada.nombre_completo());
                        ui.small(format!(
                            "{} · USB {} · vías: {}",
                            entrada.tipo_label(),
                            entrada.vid_pid.as_deref().unwrap_or("Sin verificar"),
                            entrada.vias.join(", ")
                        ));
                        for c in &entrada.capacidades {
                            ui.label(format!(
                                "{} {}{}",
                                if c.conocido { "✓" } else { "?" },
                                c.capacidad.label(),
                                if c.conocido { "" } else { " · Sin verificar" }
                            ));
                        }
                        ui.small(RichText::new(&entrada.notas).color(theme::muted()));
                    });
            }
            if resultados.is_empty() {
                ui.label("Nada en el catálogo con esa búsqueda. Que no esté no significa que no funcione: búscalo en Detección conectado y Khaos mostrará lo que las herramientas declaren.");
            }
        });
    }
}

/// Icono propio de Khaos dibujado tal cual es khos.svg (archivo intacto):
/// cuadrado redondeado oscuro con la K en turquesa.
fn dibujar_icono_khaos(p: &egui::Painter, rect: Rect) {
    // K angular de Khaos como en la cabecera de Gemini, con degradado
    // turquesa→violeta. El fichero khos.svg se mantiene intacto.
    let x = |f: f32| rect.min.x + rect.width() * f;
    let y = |f: f32| rect.min.y + rect.height() * f;
    let ancho = (rect.width() * 0.11).max(2.4);
    let trazos = [
        (Pos2::new(x(0.30), y(0.08)), Pos2::new(x(0.30), y(0.92))),
        (Pos2::new(x(0.88), y(0.10)), Pos2::new(x(0.38), y(0.52))),
        (Pos2::new(x(0.44), y(0.46)), Pos2::new(x(0.92), y(0.92))),
    ];
    for (a, b) in trazos {
        for i in 0..12 {
            let t0 = i as f32 / 12.0; let t1 = (i + 1) as f32 / 12.0;
            let color = theme::mezcla(theme::accent2(), theme::accent(), t0);
            let pa = Pos2::new(a.x + (b.x - a.x) * t0, a.y + (b.y - a.y) * t0);
            let pb = Pos2::new(a.x + (b.x - a.x) * t1, a.y + (b.y - a.y) * t1);
            p.line_segment([pa, pb], Stroke::new(ancho + 4.0, vortex::alpha(color, 40)));
            p.line_segment([pa, pb], Stroke::new(ancho, color));
        }
    }
}

/// Icono de ventana: la misma K de khos.svg rasterizada, sin cambiar
/// el diseño del icono del proyecto.
fn icono_ventana_khaos() -> egui::IconData {
    const N: usize = 128;
    let mut rgba = vec![0u8; N * N * 4];
    let distancia_segmento = |px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32| {
        let (dx, dy) = (bx - ax, by - ay);
        let t = (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        let (cx, cy) = (ax + t * dx, ay + t * dy);
        ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
    };
    for py in 0..N {
        for px in 0..N {
            let (x, y) = (px as f32, py as f32);
            // Cuadrado redondeado x/y 3..125, radio 26 (khos.svg).
            let (cx, cy) = (x.clamp(29.0, 99.0), y.clamp(29.0, 99.0));
            let dentro = (x - cx).powi(2) + (y - cy).powi(2) <= 26.0f32.powi(2)
                && (3.0..=125.0).contains(&x)
                && (3.0..=125.0).contains(&y);
            if !dentro {
                continue;
            }
            let borde = (x - cx).powi(2) + (y - cy).powi(2) > 22.0f32.powi(2)
                || x < 7.0 || x > 121.0 || y < 7.0 || y > 121.0;
            let k = distancia_segmento(x, y, 43.0, 32.0, 43.0, 96.0) <= 5.5
                || distancia_segmento(x, y, 86.0, 34.0, 53.0, 64.0) <= 5.5
                || distancia_segmento(x, y, 53.0, 64.0, 89.0, 96.0) <= 5.5;
            let color: [u8; 4] = if borde || k {
                [112, 237, 216, 255]
            } else {
                [16, 29, 38, 255]
            };
            let i = (py * N + px) * 4;
            rgba[i..i + 4].copy_from_slice(&color);
        }
    }
    egui::IconData {
        rgba,
        width: N as u32,
        height: N as u32,
    }
}

/// Silueta grande y detallada de un dispositivo, dibujada por Khaos
/// (sin copiar el diseño de ningún fabricante): se usa cuando no hay
/// foto real incrustada.
fn silueta_dispositivo(p: &egui::Painter, rect: Rect, tipo: universal::Tipo) {
    let acento = theme::accent();
    let acento2 = theme::accent2();
    let cuerpo = theme::mezcla(theme::card(), Color32::BLACK, if theme::current().es_claro() { 0.55 } else { 0.45 });
    let c = rect.center();
    let w = rect.width();
    let h = rect.height();
    // Sombra de suelo.
    p.rect_filled(
        Rect::from_center_size(Pos2::new(c.x, rect.max.y - 8.0), Vec2::new(w * 0.62, 12.0)),
        6.0,
        color_alpha(Color32::BLACK, 80),
    );
    match tipo {
        universal::Tipo::Raton => {
            let raton = Rect::from_center_size(c + Vec2::new(0.0, -4.0), Vec2::new(w * 0.44, h * 0.92));
            p.rect_filled(raton, w * 0.22, cuerpo);
            p.rect_stroke(raton, w * 0.22, Stroke::new(2.0_f32, acento));
            // Separación de botones y rueda.
            p.line_segment(
                [Pos2::new(c.x, raton.min.y + 6.0), Pos2::new(c.x, c.y - h * 0.12)],
                Stroke::new(1.6_f32, theme::borde()),
            );
            let rueda = Rect::from_center_size(
                Pos2::new(c.x, raton.min.y + h * 0.2),
                Vec2::new(9.0, h * 0.2),
            );
            p.rect_filled(rueda, 4.5, acento2);
            // Tira de luz lateral con degradado.
            for i in 0..16 {
                let t = i as f32 / 15.0;
                let y0 = raton.min.y + raton.height() * 0.38 + raton.height() * 0.5 * (i as f32 / 16.0);
                let y1 = raton.min.y + raton.height() * 0.38 + raton.height() * 0.5 * ((i + 1) as f32 / 16.0);
                p.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(raton.min.x + 7.0, y0),
                        Pos2::new(raton.min.x + 11.0, y1),
                    ),
                    2.0,
                    theme::mezcla(acento, acento2, t),
                );
            }
            p.circle_filled(Pos2::new(c.x, c.y + h * 0.22), 5.0, acento);
        }
        universal::Tipo::Auriculares => {
            let radio = w * 0.34;
            let centro = Pos2::new(c.x, c.y + h * 0.18);
            let puntos: Vec<Pos2> = (0..=28)
                .map(|i| {
                    let angulo = std::f32::consts::PI * (1.0 - i as f32 / 28.0);
                    Pos2::new(centro.x + radio * angulo.cos(), centro.y - radio * 0.92 * angulo.sin())
                })
                .collect();
            p.add(egui::Shape::line(puntos.clone(), Stroke::new(13.0_f32, cuerpo)));
            p.add(egui::Shape::line(puntos, Stroke::new(2.0_f32, acento)));
            for lado in [-1.0, 1.0] {
                let copa = Rect::from_center_size(
                    Pos2::new(centro.x + lado * radio, centro.y + h * 0.08),
                    Vec2::new(w * 0.2, h * 0.52),
                );
                p.rect_filled(copa, 12.0, cuerpo);
                p.rect_stroke(copa, 12.0, Stroke::new(2.0_f32, acento));
                p.circle_stroke(copa.center(), w * 0.055, Stroke::new(2.4_f32, acento2));
            }
            // Micrófono.
            p.add(egui::Shape::line(
                vec![
                    Pos2::new(centro.x - radio, centro.y + h * 0.3),
                    Pos2::new(centro.x - radio * 0.72, centro.y + h * 0.42),
                    Pos2::new(centro.x - radio * 0.3, centro.y + h * 0.42),
                ],
                Stroke::new(4.0_f32, cuerpo),
            ));
            p.circle_filled(Pos2::new(centro.x - radio * 0.26, centro.y + h * 0.42), 5.0, acento);
        }
        universal::Tipo::Teclado => {
            let teclado = Rect::from_center_size(c, Vec2::new(w * 0.94, h * 0.62));
            p.rect_filled(teclado, 12.0, cuerpo);
            p.rect_stroke(teclado, 12.0, Stroke::new(2.0_f32, acento));
            for fila in 0..3 {
                for col in 0..9 {
                    let tecla = Rect::from_min_size(
                        Pos2::new(
                            teclado.min.x + 12.0 + col as f32 * (teclado.width() - 24.0) / 9.0,
                            teclado.min.y + 10.0 + fila as f32 * (teclado.height() - 20.0) / 3.0,
                        ),
                        Vec2::new((teclado.width() - 24.0) / 9.0 - 5.0, (teclado.height() - 20.0) / 3.0 - 5.0),
                    );
                    let color = theme::mezcla(acento, acento2, (col as f32) / 8.0);
                    p.rect_filled(tecla, 3.0, color_alpha(color, 150));
                }
            }
        }
        _ => icono_generico(p, rect, tipo),
    }
}

/// Iconos genéricos propios por tipo de dispositivo (sin marcas):
/// formas simples dibujadas por Khaos.
fn icono_generico(p: &egui::Painter, rect: Rect, tipo: universal::Tipo) {
    let acento = theme::accent();
    let acento2 = theme::accent2();
    p.rect_filled(rect, 10.0, theme::card());
    p.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, theme::borde()));
    let c = rect.center();
    let w = rect.width();
    match tipo {
        universal::Tipo::Raton => {
            let cuerpo = Rect::from_center_size(c, Vec2::new(w * 0.42, w * 0.68));
            p.rect_stroke(cuerpo, w * 0.21, Stroke::new(2.0_f32, acento));
            p.line_segment(
                [Pos2::new(c.x, cuerpo.min.y + 2.0), Pos2::new(c.x, c.y - w * 0.08)],
                Stroke::new(2.0_f32, acento2),
            );
        }
        universal::Tipo::Teclado => {
            let cuerpo = Rect::from_center_size(c, Vec2::new(w * 0.78, w * 0.44));
            p.rect_stroke(cuerpo, 5.0, Stroke::new(2.0_f32, acento));
            for fila in 0..2 {
                for col in 0..5 {
                    let punto = Pos2::new(
                        cuerpo.min.x + w * (0.14 + 0.13 * col as f32),
                        cuerpo.min.y + w * (0.13 + 0.16 * fila as f32),
                    );
                    p.circle_filled(punto, 2.0, acento2);
                }
            }
        }
        universal::Tipo::Auriculares => {
            let radio = w * 0.3;
            let puntos: Vec<Pos2> = (0..=20)
                .map(|i| {
                    let angulo = std::f32::consts::PI * (1.0 - i as f32 / 20.0);
                    Pos2::new(c.x + radio * angulo.cos(), c.y + w * 0.12 - radio * angulo.sin())
                })
                .collect();
            p.add(egui::Shape::line(puntos, Stroke::new(2.5_f32, acento)));
            for lado in [-1.0, 1.0] {
                let copa = Rect::from_center_size(
                    Pos2::new(c.x + lado * radio, c.y + w * 0.16),
                    Vec2::new(w * 0.16, w * 0.3),
                );
                p.rect_filled(copa, 4.0, acento2);
            }
        }
        universal::Tipo::Iluminacion => {
            p.circle_stroke(c, w * 0.2, Stroke::new(2.5_f32, acento));
            for i in 0..8 {
                let angulo = i as f32 * std::f32::consts::PI / 4.0;
                let desde = Pos2::new(c.x + w * 0.27 * angulo.cos(), c.y + w * 0.27 * angulo.sin());
                let hasta = Pos2::new(c.x + w * 0.36 * angulo.cos(), c.y + w * 0.36 * angulo.sin());
                p.line_segment([desde, hasta], Stroke::new(2.0_f32, acento2));
            }
        }
        universal::Tipo::Otro => {
            p.circle_stroke(c, w * 0.26, Stroke::new(2.0_f32, acento));
            p.circle_filled(c, 3.5, acento2);
        }
    }
}

impl Panel {
    fn dibujar(&mut self, ctx: &egui::Context) {
        self.collect(ctx);
        theme::aplicar_visuals(ctx);
        let now = std::time::Instant::now();
        if !self.sin_trabajos && self.result.is_none() && self.upd_comprobar_al_arrancar {
            self.upd_comprobar_al_arrancar = false;
            let config = self.upd_config.clone();
            self.run(ctx, move || {
                ResultJob::Actualizacion(actualizaciones::consultar(&config))
            });
        }
        if !self.sin_trabajos && self.result.is_none() && self.luz_arranque_pendiente {
            self.luz_arranque_pendiente = false;
            if let Some(nombre) = self.luz_config.perfil_arranque.clone() {
                if let Some(perfil) = self.luz_config.perfiles.iter()
                    .find(|p| p.nombre == nombre).cloned()
                {
                    let ajuste = perfil.ajuste;
                    self.run(ctx, move || {
                        ResultJob::SyncLuces(iluminacion::sincronizar_todos(&ajuste))
                    });
                }
            }
        }
        if !self.sin_trabajos && self.result.is_none() && now >= self.next_charge {
            self.next_charge = now + std::time::Duration::from_secs(30);
            let old = self.notice.take();
            self.run(ctx, || { let (h,m,p)=hardware::fast_charge(); ResultJob::Charge(h,m,p) });
            self.notice = old;
        }
        ctx.request_repaint_after(self.next_charge.saturating_duration_since(now).max(std::time::Duration::from_secs(1)));
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
        let densidad = f32::from(theme::current().densidad) / 100.0;
        let escala_texto = densidad.sqrt();
        ctx.style_mut(|estilo| {
            estilo.spacing.item_spacing = egui::vec2(9.0, 7.0) * densidad;
            estilo.spacing.button_padding = egui::vec2(14.0, 8.0) * densidad;
            estilo.spacing.slider_width = 280.0 * densidad;
            estilo.spacing.text_edit_width = 300.0 * densidad;
            estilo.spacing.interact_size = egui::vec2(44.0, 32.0) * densidad;
            estilo.text_styles.insert(egui::TextStyle::Heading, FontId::proportional(30.0 * escala_texto));
            estilo.text_styles.insert(egui::TextStyle::Body, FontId::proportional(16.5 * escala_texto));
            estilo.text_styles.insert(egui::TextStyle::Button, FontId::proportional(15.0 * escala_texto));
            estilo.text_styles.insert(egui::TextStyle::Small, FontId::proportional(13.5 * escala_texto));
            estilo.text_styles.insert(egui::TextStyle::Monospace, FontId::monospace(13.5 * escala_texto));
        });
        // Cabecera de la especificación 0.6.4: 64 px translúcida
        // (alfa 150) con línea inferior blanca alfa 18, arrastre para
        // mover la ventana y doble clic para maximizar; logo K con
        // degradado en x+22, KHAOS a 20 px y CENTRO DE CONTROL a
        // 9,5 px; píldora central de ancho min(350, 36 %) y alto 34
        // con borde degradado secundario→acento; ES y — ▢ ✕ a la
        // derecha.
        let pantalla = ctx.screen_rect();
        egui::TopBottomPanel::top("cabecera_vortex")
            .exact_height(64.0)
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT)
                .inner_margin(egui::Margin { left: 22.0, right: 16.0, top: 0.0, bottom: 0.0 }))
            .show(ctx, |ui| {
                let cabecera = Rect::from_min_max(
                    Pos2::new(pantalla.min.x, pantalla.min.y),
                    Pos2::new(pantalla.max.x, pantalla.min.y + 64.0));
                let p = ui.painter_at(cabecera);
                fondo_gaming(&p, cabecera, pantalla, 150);
                p.line_segment(
                    [Pos2::new(cabecera.min.x, cabecera.max.y - 0.5),
                     Pos2::new(cabecera.max.x, cabecera.max.y - 0.5)],
                    Stroke::new(1.0_f32, vortex::alpha(Color32::WHITE, 18)));
                let arrastre = ui.interact(cabecera, egui::Id::new("arrastre_cabecera"),
                    Sense::click_and_drag());
                if arrastre.double_clicked() {
                    let maximizada = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximizada));
                } else if arrastre.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                // Logo K con degradado en x+22 y textos en su sitio.
                let icono = Rect::from_min_size(cabecera.min + Vec2::new(22.0, 14.0), Vec2::splat(36.0));
                dibujar_icono_khaos(&p, icono);
                p.text(cabecera.min + Vec2::new(66.0, 13.0), egui::Align2::LEFT_TOP,
                    "KHAOS", FontId::proportional(20.0), theme::texto());
                p.text(cabecera.min + Vec2::new(66.0, 39.0), egui::Align2::LEFT_TOP,
                    idiomas::t("centro_control"), FontId::proportional(9.5), theme::muted());
                ui.horizontal_centered(|ui| {
                    if self.banner_rgb {
                        // Píldora central de sincronización RGB.
                        let ancho_pildora = (pantalla.width() * 0.36).min(350.0);
                        let centro_x = pantalla.center().x;
                        let pildora = Rect::from_center_size(
                            Pos2::new(centro_x, cabecera.center().y),
                            Vec2::new(ancho_pildora, 34.0));
                        let hit = ui.interact(pildora, egui::Id::new("pildora_sync"), Sense::click());
                        let p = ui.painter_at(pildora.expand(6.0));
                        vortex::pildora_sync(&p, pildora,
                            if self.luces_apagadas { idiomas::t("sync_rgb_inactiva") } else { idiomas::t("sync_rgb_activa") },
                            0.72);
                        if hit.clicked() { self.page = Page::Iluminacion; }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // Botones de ventana a la derecha: — ▢ ✕
                        for (simbolo, accion) in [("✕", 2), ("▢", 1), ("—", 0)] {
                            if ui.add(egui::Button::new(RichText::new(simbolo).size(15.0).color(theme::texto()))
                                .fill(Color32::TRANSPARENT).stroke(Stroke::NONE)).clicked() {
                                match accion {
                                    0 => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                                    1 => {
                                        let maximizada = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximizada));
                                    }
                                    _ => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                                }
                            }
                        }
                        ui.add_space(10.0);
                        let actual = idiomas::actual();
                        egui::ComboBox::from_id_salt("idioma_cabecera")
                            .selected_text(match actual {
                                idiomas::Idioma::Es => "ES",
                                idiomas::Idioma::En => "EN",
                                idiomas::Idioma::Zh => "中文",
                            })
                            .show_ui(ui, |ui| {
                                for idioma in idiomas::Idioma::ALL {
                                    if ui.selectable_label(actual == idioma, idioma.nombre()).clicked() {
                                        if let Err(e) = idiomas::guardar(idioma) {
                                            self.notice = Some((false, e));
                                        }
                                    }
                                }
                            });
                        if !self.upd_descartada_sesion {
                            if let Some(release) = self.upd_estado.as_ref().and_then(|e| e.release_nueva()) {
                                let texto = idiomas::t("upd_cabecera")
                                    .replace("{version}", &release.version.to_string());
                                if ui.add(egui::Button::new(RichText::new(texto).size(11.5).strong()
                                    .color(theme::texto_sobre(theme::accent())))
                                    .fill(theme::accent()).rounding(10.0)).clicked() {
                                    self.page = Page::Updates;
                                }
                            }
                        }
                    });
                });
            });
        // Dock flotante de la especificación 0.6.4: relleno de 16,
        // ancho 156, contenido separado 18 y márgenes de 16. Iconos
        // finos con etiqueta, seleccionado con barra de luz y
        // avatar+versión abajo.
        let margen = if self.barra_flotante { 16.0 } else { 0.0 };
        let separacion = if self.barra_flotante { 18.0 } else { 6.0 };
        egui::SidePanel::left("sidebar")
            .exact_width(margen + 156.0 + separacion)
            .resizable(false)
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT)
                .inner_margin(egui::Margin { left: margen, right: separacion, top: margen, bottom: margen }))
            .show(ctx, |ui| {
                let fondo = ui.max_rect();
                let zona = Rect::from_min_max(
                    Pos2::new(pantalla.min.x, pantalla.min.y + 64.0),
                    Pos2::new(fondo.max.x + separacion, pantalla.max.y));
                let p = ui.painter_at(zona);
                fondo_gaming(&p, zona, pantalla, 255);
                p.rect_filled(fondo.translate(Vec2::new(0.0, 6.0)), 16.0, vortex::alpha(Color32::BLACK, 80));
                vortex::fondo_tarjeta(&p, fondo, 16.0);
                ui.add_space(14.0);
                let alto_item = ((ui.available_height() - 120.0) / 6.0).clamp(64.0, 102.0);
                for (page, clave, label) in [
                    (Page::Home, "dispositivos", idiomas::t("nav_dispositivos")),
                    (Page::Iluminacion, "iluminacion", idiomas::t("nav_iluminacion")),
                    (Page::Macros, "macros", idiomas::t("nav_macros")),
                    (Page::Deteccion, "catalogo", idiomas::t("nav_catalogo")),
                    (Page::Updates, "actualizaciones", idiomas::t("nav_actualizaciones")),
                    (Page::Ajustes, "ajustes", idiomas::t("nav_ajustes")),
                ] {
                    let seleccionado = self.page == page
                        || (page == Page::Home && matches!(self.page, Page::Mouse | Page::Headset | Page::Keyboard));
                    let (rect, hit) = ui.allocate_exact_size(Vec2::new(ui.available_width(), alto_item), Sense::click());
                    let p = ui.painter_at(rect);
                    if seleccionado {
                        p.rect_filled(rect, 14.0, vortex::alpha(theme::texto(), 22));
                        // Barra de luz turquesa→violeta a la izquierda.
                        for i in 0..16 {
                            let t = i as f32 / 15.0;
                            let y0 = rect.min.y + 8.0 + (rect.height() - 16.0) * i as f32 / 16.0;
                            let y1 = rect.min.y + 8.0 + (rect.height() - 16.0) * (i + 1) as f32 / 16.0;
                            p.line_segment([Pos2::new(rect.min.x + 2.0, y0), Pos2::new(rect.min.x + 2.0, y1)],
                                Stroke::new(3.4_f32, theme::mezcla(theme::accent2(), theme::accent(), t)));
                        }
                    } else if hit.hovered() {
                        p.rect_filled(rect, 14.0, vortex::alpha(theme::texto(), 9));
                    }
                    let icono_rect = Rect::from_center_size(
                        Pos2::new(rect.center().x, rect.min.y + alto_item * 0.36), Vec2::splat(32.0));
                    vortex::icono_nav(&p, icono_rect, clave,
                        if seleccionado { theme::accent() } else { theme::muted() });
                    p.text(Pos2::new(rect.center().x, rect.min.y + alto_item * 0.74), egui::Align2::CENTER_CENTER,
                        label, FontId::proportional(14.0),
                        if seleccionado { theme::texto() } else { theme::muted() });
                    if hit.clicked() {
                        self.page = page;
                        self.notice = None;
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                    ui.label(RichText::new(format!("v{}", actualizaciones::VERSION_ACTUAL))
                        .size(12.0).color(theme::muted()));
                    ui.add_space(6.0);
                    let (avatar, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
                    let p = ui.painter_at(avatar);
                    p.circle_filled(avatar.center(), 20.0, vortex::alpha(theme::texto(), 26));
                    p.circle_filled(avatar.center() + Vec2::new(0.0, -6.0), 7.0, theme::muted());
                    p.circle_filled(avatar.center() + Vec2::new(0.0, 13.0), 10.0, theme::muted());
                    ui.add_space(14.0);
                    ui.separator();
                });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT)
                .inner_margin(egui::Margin { left: 0.0, right: 16.0, top: 16.0, bottom: 16.0 }))
            .show(ctx, |ui| {
                let zona = Rect::from_min_max(
                    Pos2::new(ui.max_rect().min.x, pantalla.min.y + 64.0),
                    pantalla.max);
                let p = ui.painter_at(zona);
                fondo_gaming(&p, zona, pantalla, 255);
                egui::ScrollArea::vertical().show(ui, |ui| self.display(ui, ctx));
            });
    }
}

impl eframe::App for Panel {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.dibujar(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Solo si el usuario activó «apagar al cerrar» en Iluminación.
        if self.luz_config.apagar_al_cerrar {
            iluminacion::apagar(&self.seleccion_luz());
        }
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let arg = args.get(1).map(String::as_str);
    if arg == Some("--diagnostico") {
        println!("{:?}", hardware::devices());
        println!("{:?}", hardware::packages());
        println!("{:?}", extras::read());
        match iluminacion::detectar_openrgb() {
            Ok(vistos) => println!("OpenRGB ve: {vistos:?}"),
            Err(e) => println!("OpenRGB: {e}"),
        }
        match macros_dispositivos::listar_ratones() {
            Ok(ratones) => println!("libratbag ve: {ratones:?}"),
            Err(e) => println!("libratbag: {e}"),
        }
        let inventario = universal::detectar_todo();
        for d in &inventario.dispositivos {
            println!("Detectado: {} · {} · vía {}", d.nombre, d.tipo.label(), d.via);
        }
        for aviso in &inventario.avisos {
            println!("Aviso: {aviso}");
        }
        for h in inventario.faltantes() {
            println!("{}", h.aviso_falta());
        }
        let (catalogo, aviso) = base_datos::cargar();
        println!(
            "Base de datos: {} dispositivos ({})",
            catalogo.entradas.len(),
            catalogo.origen
        );
        if let Some(aviso) = aviso {
            println!("Aviso: {aviso}");
        }
        return Ok(());
    }
    if arg == Some("--buscar-actualizacion") {
        // Solo consulta; nunca descarga ni instala nada.
        let config = actualizaciones::cargar_config();
        match actualizaciones::consultar(&config) {
            Ok(actualizaciones::Estado::SinReleases) => {
                println!("Todavía no hay versiones publicadas de Khaos en GitHub.");
            }
            Ok(actualizaciones::Estado::Actualizado { ultima }) => {
                println!(
                    "Khaos {} está actualizado (última publicada: {}).",
                    actualizaciones::VERSION_ACTUAL,
                    ultima.as_deref().unwrap_or("ninguna")
                );
            }
            Ok(actualizaciones::Estado::Disponible(r)) => {
                println!("Hay una versión nueva: Khaos {} ({})", r.version, r.fecha);
                println!("{}", actualizaciones::resumir_notas(&r.notas));
                println!("Descárgala desde Ajustes, con tu confirmación.");
            }
            Ok(actualizaciones::Estado::Saltada(r)) => {
                println!("Khaos {} está disponible, pero pediste saltarla.", r.version);
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    if arg == Some("--buscar-bios") {
        // Solo busca en la web oficial; nunca descarga ni flashea.
        match bios::leer_placa(std::path::Path::new("/sys/class/dmi/id")) {
            Ok(placa) => {
                println!(
                    "Placa: {} {} · BIOS instalada: {}",
                    placa.fabricante, placa.modelo, placa.version_bios
                );
                match bios::buscar_bios(&placa) {
                    Ok(b) => println!(
                        "BIOS {} disponible en la web oficial: {}",
                        b.version, b.url_pagina
                    ),
                    Err(e) => println!("{e}"),
                }
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    if arg == Some("--macro") {
        // Lo llama el bind de Hyprland de una combinación del teclado.
        let Some(nombre) = args.get(2) else {
            eprintln!("Uso: khos-rust --macro <nombre>");
            std::process::exit(2);
        };
        match macro_pad::load() {
            Ok(macros) => match macros.into_iter().find(|m| &m.name == nombre) {
                Some(m) => match macro_pad::run(m) {
                    Ok(msg) => println!("{msg}"),
                    Err(e) => {
                        eprintln!("{e}");
                        std::process::exit(1);
                    }
                },
                None => {
                    eprintln!("No hay una macro llamada «{nombre}».");
                    std::process::exit(1);
                }
            },
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    if arg == Some("--vistas") || arg == Some("--vistas-propuestas") {
        // Vistas offscreen del panel real (sin simular hardware) en PPM.
        // --vistas-propuestas genera las 3 propuestas de diseño
        // numeradas (Dispositivos, Iluminación y Ajustes de cada una)
        // para elegir antes de publicar.
        let propuestas = arg == Some("--vistas-propuestas");
        let dir = args.get(2).map(String::as_str).unwrap_or("vistas");
        let dir = std::path::Path::new(dir);
        if let Err(e) = std::fs::create_dir_all(dir) {
            eprintln!("No se pudo crear la carpeta de vistas: {e}");
            std::process::exit(1);
        }
        let ctx = egui::Context::default();
        let mut rasterizador = vistas::Rasterizador::default();
        let mut panel = Panel::con_contexto(&ctx, false);
        // Las vistas enseñan el acabado de fábrica 0.6.4, no el tema
        // que pueda tener guardado este equipo.
        theme::set(theme::DEFAULT);
        panel.theme_edit = theme::DEFAULT;
        panel.sin_trabajos = true;
        panel.mostrar_bienvenida = false;
        panel.upd_descartada_sesion = true;
        // Ejemplos solo para las vistas (etiquetados en pantalla):
        // editor de un ratón detectado, resultado de sincronización y
        // placa de ejemplo para la sección BIOS.
        // Nombres de ejemplo solo para las vistas, etiquetados como
        // vista previa: enseñan cómo se ven los nombres reales de lo
        // conectado sin fingir una lectura de este equipo.
        let ejemplo = |nombre: &str, tipo, via: &str, bateria| universal::Detectado {
            nombre: nombre.into(),
            tipo,
            via: via.into(),
            capacidades: vec!["Ejemplo de vista previa".into()],
            bateria,
            detalle: "Ejemplo para la vista previa; no es una lectura real.".into(),
            id: "event3".into(),
            indice_openrgb: Some(0),
            modos: vec!["Direct".into(), "Static".into(), "Breathing".into()],
            zonas: vec!["Logo".into()],
        };
        panel.inventario = Some(universal::Inventario {
            dispositivos: vec![
                ejemplo("Logitech G502 X PLUS", universal::Tipo::Raton, "libratbag", Some(87)),
                ejemplo("Newskill Serike V2", universal::Tipo::Teclado, "OpenRGB", None),
                ejemplo("Logitech G733", universal::Tipo::Auriculares, "HeadsetControl", Some(78)),
                ejemplo("Gigabyte B760 GAMING X DDR4", universal::Tipo::Iluminacion, "OpenRGB", None),
            ],
            herramientas: Vec::new(),
            avisos: vec!["Vista previa con nombres de ejemplo; no es una lectura real.".into()],
        });
        panel.editor_seleccion = Some(0);
        // Macros de ejemplo solo para la vista previa.
        if panel.macros.is_empty() {
            panel.macros = plantillas::PLANTILLAS.iter()
                .filter(|p| p.tematica == "Gaming FPS")
                .map(|p| p.a_macro()).collect();
            panel.macro_seleccion = Some(0);
        }
        panel.luz_resultados_sync = vec![
            (
                "Logitech G502 X PLUS (ejemplo)".into(),
                Ok("efecto «Fijo» enviado (ejemplo de vista previa)".into()),
            ),
            (
                "Newskill Serike V2 (ejemplo)".into(),
                Err("no declara un modo para ese efecto (ejemplo)".into()),
            ),
        ];
        panel.bios_placa = Some(Ok(bios::PlacaInfo {
            fabricante: "Gigabyte (ejemplo de vista previa)".into(),
            modelo: "B760 GAMING X DDR4".into(),
            version_bios: "F10".into(),
            fecha_bios: "01/15/2026".into(),
        }));
        // Datos de ejemplo solo para la vista previa del actualizador.
        // En las propuestas de diseño no se finge una actualización.
        if !propuestas {
            panel.upd_estado = Some(actualizaciones::Estado::Disponible(Box::new(
            actualizaciones::Release {
                etiqueta: "v0.7.0".into(),
                version: actualizaciones::Version::parsear("0.7.0").unwrap(),
                nombre: "Ejemplo de vista previa".into(),
                fecha: "2026-12-18".into(),
                notas: "Ejemplo de vista previa: así se verá una versión nueva con sus notas,                         botones de descargar, ahora no y saltar esta versión."
                    .into(),
                prerelease: false,
                url_web: String::new(),
                assets: Vec::new(),
            },
            )));
        }
        if propuestas {
            for (numero, estilo, slug) in [
                (1, theme::EstiloTema::Neon, "neon-turquesa"),
                (2, theme::EstiloTema::Pulso, "pulso-violeta"),
                (3, theme::EstiloTema::Voltio, "voltio-lima"),
            ] {
                let tema = theme::Theme::preset(estilo, false);
                theme::set(tema);
                panel.theme_edit = tema;
                for (pagina, pantalla) in [
                    (Page::Home, "dispositivos"),
                    (Page::Iluminacion, "iluminacion"),
                    (Page::Ajustes, "ajustes"),
                ] {
                    panel.page = pagina;
                    let nombre = format!("propuesta-{numero}-{slug}-{pantalla}.ppm");
                    if let Err(e) = rasterizador.guardar_vista(&ctx, &dir.join(&nombre), |ctx| {
                        panel.dibujar(ctx);
                    }) {
                        eprintln!("{e}");
                        std::process::exit(1);
                    }
                    println!("Vista guardada: {}", dir.join(&nombre).display());
                }
            }
            return Ok(());
        }
        for (pagina, nombre) in [
            (Page::Home, "1-dispositivos.ppm"),
            (Page::Iluminacion, "2-iluminacion.ppm"),
            (Page::Mouse, "3-raton-macros.ppm"),
            (Page::Headset, "4-auriculares-bateria.ppm"),
            (Page::Keyboard, "5-teclado-macros.ppm"),
            (Page::Macros, "6-macros.ppm"),
            (Page::Deteccion, "7-deteccion-catalogo.ppm"),
            (Page::Updates, "8-actualizaciones.ppm"),
            (Page::Ajustes, "9-ajustes.ppm"),
        ] {
            panel.page = pagina;
            if let Err(e) = rasterizador.guardar_vista(&ctx, &dir.join(nombre), |ctx| {
                panel.dibujar(ctx);
            }) {
                eprintln!("{e}");
                std::process::exit(1);
            }
            println!("Vista guardada: {}", dir.join(nombre).display());
        }
        return Ok(());
    }
    let smoke = arg == Some("--prueba-gui");
    eframe::run_native(
        "KHAOS · Panel universal de dispositivos",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_app_id("org.khaos.Panel")
                .with_icon(icono_ventana_khaos())
                // Ventana de la especificación 0.6.4: 1366x800,
                // mínimo 1024x640, sin decoraciones (cabecera propia
                // con arrastre y botones — ▢ ✕).
                .with_inner_size([1366.0, 800.0])
                .with_min_inner_size([1024.0, 640.0])
                .with_decorations(false),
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
            // En el repositorio público son marcadores neutros (320x240);
            // en la instalación de David, fotos oficiales. En ambos casos
            // deben tener tamaño real y píxeles opacos.
            assert!(rgba.width() >= 100 && rgba.height() >= 100);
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
                        universal::Tipo::Raton,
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
                        universal::Tipo::Auriculares,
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
