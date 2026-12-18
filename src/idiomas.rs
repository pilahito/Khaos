//! Internacionalización de Khaos: español (es-ES, predeterminado),
//! inglés (en) y chino simplificado (zh-CN).
//!
//! Cada idioma es una tabla clave→texto en este módulo; añadir un
//! idioma nuevo es añadir una tabla y una variante de `Idioma`. Un
//! test comprueba que las tres tablas tienen exactamente las mismas
//! claves. La elección se guarda en `~/.config/khos-rust/idioma.json`
//! y se aplica al momento, sin reiniciar.
//!
//! Caracteres chinos: egui no trae fuente CJK, así que Khaos busca una
//! fuente CJK abierta del sistema (Noto Sans CJK, licencia SIL OFL
//! 1.1; ver CREDITOS.md) y la añade a las fuentes de egui. Si no hay
//! ninguna, la interfaz avisa en Ajustes en vez de mostrar cuadritos
//! en silencio.
//!
//! Voz de batería: el mensaje se genera en el idioma elegido y
//! espeak-ng lo lee con la voz de ese idioma (es/en/cmn) si está
//! instalado; los WAV de respaldo son sonidos sin palabras.

use eframe::egui;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::RwLock,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Idioma {
    Es,
    En,
    Zh,
}

impl Idioma {
    pub const ALL: [Self; 3] = [Self::Es, Self::En, Self::Zh];

    pub fn id(self) -> &'static str {
        match self {
            Self::Es => "es-ES",
            Self::En => "en",
            Self::Zh => "zh-CN",
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Es => "Español (es-ES)",
            Self::En => "English (en)",
            Self::Zh => "简体中文 (zh-CN)",
        }
    }

    /// Voz de espeak-ng para los avisos de batería.
    pub fn voz_espeak(self) -> &'static str {
        match self {
            Self::Es => "es",
            Self::En => "en",
            Self::Zh => "cmn",
        }
    }

    pub fn desde_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|i| i.id() == id)
    }
}

static ACTUAL: RwLock<Idioma> = RwLock::new(Idioma::Es);

pub fn actual() -> Idioma {
    ACTUAL.read().map(|g| *g).unwrap_or(Idioma::Es)
}

pub fn fijar(idioma: Idioma) {
    if let Ok(mut g) = ACTUAL.write() {
        *g = idioma;
    }
}

/// Texto de la interfaz en el idioma actual. Si una clave faltara en
/// una tabla (el test lo impide), se cae al español y, en último caso,
/// se muestra la propia clave: nunca un hueco silencioso.
pub fn t(clave: &str) -> &'static str {
    let tabla = match actual() {
        Idioma::Es => ES,
        Idioma::En => EN,
        Idioma::Zh => ZH,
    };
    tabla
        .iter()
        .find(|(c, _)| *c == clave)
        .map(|(_, v)| *v)
        .or_else(|| ES.iter().find(|(c, _)| *c == clave).map(|(_, v)| *v))
        .unwrap_or("—")
}

fn ruta() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|p| Path::new(p).is_absolute())
                .map(|p| Path::new(&p).join(".config"))
        })?;
    Some(base.join("khos-rust/idioma.json"))
}

pub fn cargar() {
    if let Some(ruta) = ruta() {
        if let Ok(texto) = fs::read_to_string(&ruta) {
            if texto.len() <= 4096 {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&texto) {
                    if let Some(idioma) = v
                        .get("idioma")
                        .and_then(serde_json::Value::as_str)
                        .and_then(Idioma::desde_id)
                    {
                        fijar(idioma);
                    }
                }
            }
        }
    }
}

pub fn guardar(idioma: Idioma) -> Result<(), String> {
    fijar(idioma);
    let ruta = ruta().ok_or("No se encontró la carpeta de configuración")?;
    if let Some(padre) = ruta.parent() {
        fs::create_dir_all(padre).map_err(|e| e.to_string())?;
    }
    fs::write(
        &ruta,
        serde_json::json!({ "idioma": idioma.id() }).to_string(),
    )
    .map_err(|e| e.to_string())
}

/// Rutas habituales de fuentes CJK abiertas del sistema (Noto Sans
/// CJK, SIL OFL 1.1; WenQuanYi, GPL con excepción de fuente).
const FUENTES_CJK: [&str; 6] = [
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
    "/usr/share/fonts/wenquanyi/wqy-microhei/wqy-microhei.ttc",
    "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
];

pub fn fuente_cjk_disponible() -> Option<&'static str> {
    FUENTES_CJK.into_iter().find(|r| Path::new(r).is_file())
}

/// Añade la fuente CJK del sistema a egui para que el chino se vea.
/// Devuelve true si se cargó; si no hay fuente, la interfaz avisa.
pub fn aplicar_fuente_cjk(ctx: &egui::Context) -> bool {
    let Some(ruta) = fuente_cjk_disponible() else {
        return false;
    };
    let Ok(bytes) = fs::read(ruta) else {
        return false;
    };
    if bytes.len() > 64 * 1024 * 1024 {
        return false;
    }
    let mut fuentes = egui::FontDefinitions::default();
    fuentes.font_data.insert(
        "khaos-cjk".to_owned(),
        egui::FontData::from_owned(bytes),
    );
    for familia in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fuentes
            .families
            .entry(familia)
            .or_default()
            .push("khaos-cjk".to_owned());
    }
    ctx.set_fonts(fuentes);
    true
}

type Tabla = &'static [(&'static str, &'static str)];

const ES: Tabla = &[
    ("centro_control", "CENTRO DE CONTROL"),
    ("nav_catalogo", "Catálogo"),
    ("tema_vortex", "Vortex Glass"),
    ("tema_vortex_desc", "Azul noche con cristal, turquesa y violeta neón. Diseño elegido por David."),
    ("tema_forge", "Khaos Forge"),
    ("tema_forge_desc", "Grafito industrial con rojo forja y ámbar."),
    ("sync_rgb_activa", "Sincronización RGB activa"),
    ("sync_rgb_inactiva", "Sincronización RGB en pausa"),
    ("efecto_global", "EFECTO GLOBAL"),
    ("onda_espectral", "ONDA ESPECTRAL"),
    ("aplicar_a_todos", "Aplicar a todos"),
    ("paleta_color", "PALETA Y COLOR"),
    ("efectos", "EFECTOS"),
    ("apariencia_tema", "APARIENCIA Y TEMA"),
    ("idioma_escala", "IDIOMA Y ESCALA"),
    ("sistema_linux", "SISTEMA LINUX"),
    ("biblioteca", "BIBLIOTECA"),
    ("secuencia", "SECUENCIA"),
    ("propiedades_grabacion", "PROPIEDADES Y GRABACIÓN"),
    ("grabar_macro", "Grabar macro"),
    ("nueva_macro", "Nueva macro"),
    ("asignar_dispositivo", "Asignar a dispositivo"),
    ("firmware_perifericos", "FIRMWARE DE PERIFÉRICOS"),
    ("bios_placa", "ACTUALIZACIÓN DE BIOS · PLACA BASE"),
    ("precaucion_no_apagar", "Precaución: no apagar el equipo"),
    ("iniciar_asistente_bios", "Iniciar asistente BIOS"),
    ("buscar_usb_bt", "Buscar dispositivos USB / BT"),
    ("seleccionado", "SELECCIONADO"),
    ("panel_universal", "PANEL UNIVERSAL"),
    ("nav_dispositivos", "Dispositivos"),
    ("nav_raton", "Ratón"),
    ("nav_auriculares", "Auriculares"),
    ("nav_teclado", "Teclado"),
    ("nav_iluminacion", "Iluminación"),
    ("nav_macros", "Macros"),
    ("nav_deteccion", "Detección y catálogo"),
    ("nav_actualizaciones", "Actualizaciones"),
    ("nav_ajustes", "Ajustes"),
    ("perfil_activo", "Perfil activo"),
    ("actualizar_estado", "Actualizar estado"),
    ("local_sin_cuentas", "Local · Sin cuentas · Sin telemetría"),
    ("titulo_dispositivos", "Mis dispositivos"),
    ("sub_dispositivos", "Cualquier ratón, teclado, auriculares y luces RGB, en un solo panel."),
    ("bienvenido", "Bienvenido a Khaos"),
    ("bienvenida_texto", "Khaos busca tus dispositivos con herramientas abiertas (OpenRGB, libratbag, HeadsetControl, Solaar) y solo muestra lo que cada una declara de verdad. Sin cuentas y sin telemetría."),
    ("bienvenida_pasos", "1. Pulsa «Buscar dispositivos» para ver qué se detecta.  2. Si falta una herramienta, en Detección tienes el comando para instalarla.  3. Lo no probado en tu hardware va marcado «Sin verificar»."),
    ("buscar_dispositivos", "Buscar dispositivos"),
    ("ir_deteccion", "Ir a Detección"),
    ("entendido", "Entendido, no mostrar más"),
    ("deteccion_universal", "Detección universal"),
    ("ver_deteccion", "Ver detección y herramientas"),
    ("titulo_iluminacion", "Iluminación"),
    ("sub_iluminacion", "EFECTOS DE COLORES POR DISPOSITIVO O SINCRONIZADOS"),
    ("titulo_macros", "Macros"),
    ("sub_macros", "PERSONALIZAR EN KHAOS"),
    ("titulo_deteccion", "Detección y catálogo"),
    ("sub_deteccion", "CUALQUIER DISPOSITIVO, SEA DE LA MARCA QUE SEA"),
    ("titulo_actualizaciones", "Actualizaciones"),
    ("sub_actualizaciones", "HERRAMIENTAS DEL SISTEMA"),
    ("titulo_ajustes", "Ajustes"),
    ("sub_ajustes", "PERSONALIZACIÓN DE KHAOS"),
    ("herramientas", "Herramientas"),
    ("memoria_integrada", "Memoria integrada (perfiles onboard)"),
    ("permisos_udev", "Permisos (udev)"),
    ("perfil_exportable", "Perfil global exportable"),
    ("catalogo", "Catálogo de dispositivos"),
    ("idioma", "Idioma"),
    ("idioma_nota", "Se aplica al momento y se guarda. Los avisos de voz de batería usan este idioma con espeak-ng; los sonidos WAV de respaldo no llevan palabras."),
    ("fuente_cjk_falta", "No se encontró una fuente CJK en el sistema: el chino puede verse con cuadritos. Instala Noto Sans CJK (paquete noto-fonts-cjk en Arch/CachyOS, fonts-noto-cjk en Debian/Ubuntu)."),
    ("personalizacion", "Personalización de la interfaz"),
    ("tema_interfaz", "Tema de la interfaz"),
    ("tema_neon", "Neón de acero"),
    ("tema_neon_desc", "Grafito y azul acero con turquesa neón y violeta."),
    ("tema_pulso", "Pulso violeta"),
    ("tema_pulso_desc", "Grafito violáceo con violeta neón y azul eléctrico."),
    ("tema_voltio", "Voltio lima"),
    ("tema_voltio_desc", "Negro con verde lima neón y azul eléctrico."),
    ("tema_guardado", "Tema aplicado y guardado."),
    ("panel_gaming", "PANEL GAMING"),
    ("acento", "Color de acento"),
    ("modo_oscuro", "Modo oscuro"),
    ("modo_claro", "Modo claro"),
    ("densidad", "Densidad de la interfaz %"),
    ("icono", "Icono de Khaos"),
    ("icono_original", "El icono original de Khaos es el predeterminado y no se cambia; estas variantes solo cambian su color en la cabecera."),
    ("guardar_colores", "Guardar colores"),
    ("restaurar_fabrica", "Restaurar colores de fábrica"),
    ("conectado", "● Conectado"),
    ("sin_lectura", "○ Sin lectura"),
    ("bateria", "Batería"),
    ("escuchar_bateria", "Escuchar batería"),
    ("aplicar", "Aplicar"),
    ("guardar", "Guardar"),
    ("copiar", "Copiar"),
    ("buscar_catalogo_hint", "Buscar por nombre, marca o tipo (p. ej. G502, Razer, auriculares)"),
    ("resultados", "resultado(s)"),
    ("sin_dispositivos", "Sin dispositivos detectados"),
    ("exportar_perfil", "Exportar perfil"),
    ("importar_perfil", "Importar perfil"),
    ("bat_sin_lectura", "Sin lectura: no se pudo leer la batería de {nombre}."),
    ("bat_critica", "Batería crítica de {nombre}: {n} %. Conéctalo cuanto antes."),
    ("bat_baja", "Batería baja de {nombre}: {n} %."),
    ("bat_cargando", "{nombre} cargando: {n} %."),
    ("bat_cargando_eta", "{nombre} cargando: {n} %. Faltan unos {min} minutos."),
    ("bat_completa", "Carga completa de {nombre}: {n} %."),
    ("bat_normal", "Batería de {nombre}: {n} %."),
    ("bat_conflicto", "Ojo: las lecturas de carga no coinciden."),
    ("upd_titulo", "Actualización de Khaos"),
    ("upd_version_actual", "Versión instalada"),
    ("upd_buscar", "Buscar actualizaciones"),
    ("upd_buscando", "Consultando GitHub…"),
    ("upd_sin_releases", "Todavía no hay versiones publicadas de Khaos en GitHub."),
    ("upd_al_dia", "Khaos está actualizado."),
    ("upd_disponible", "Hay una versión nueva"),
    ("upd_publicada", "Publicada el"),
    ("upd_descargar", "Descargar actualización"),
    ("upd_ahora_no", "Ahora no"),
    ("upd_saltar", "Saltar esta versión"),
    ("upd_saltada", "Versión saltada; no se te avisará de ella."),
    ("upd_prereleases", "Incluir versiones preliminares (pre-releases)"),
    ("upd_automatico", "Comprobar automáticamente al abrir Khaos"),
    ("upd_frecuencia", "Cada cuántas horas"),
    ("upd_guardar_ajustes", "Guardar ajustes de actualización"),
    ("upd_sustituir", "Sustituir el binario actual"),
    ("upd_sustituir_confirmar", "Confirmar sustitución con copia de seguridad"),
    ("upd_cabecera", "⬆ Khaos {version} disponible"),
    ("upd_nota_red", "Solo se consulta GitHub cuando tú lo pides o activas la comprobación automática. Sin cuentas y sin telemetría."),
    ("editor_titulo", "Editor del dispositivo"),
    ("sincronizar_todos", "Sincronizar todos los colores a la vez"),
    ("bios_titulo", "BIOS de la placa base"),
];

const EN: Tabla = &[
    ("centro_control", "CONTROL CENTRE"),
    ("nav_catalogo", "Catalogue"),
    ("tema_vortex", "Vortex Glass"),
    ("tema_vortex_desc", "Night blue glass with turquoise and neon violet. David's chosen design."),
    ("tema_forge", "Khaos Forge"),
    ("tema_forge_desc", "Industrial graphite with forge red and amber."),
    ("sync_rgb_activa", "RGB sync active"),
    ("sync_rgb_inactiva", "RGB sync paused"),
    ("efecto_global", "GLOBAL EFFECT"),
    ("onda_espectral", "SPECTRAL WAVE"),
    ("aplicar_a_todos", "Apply to all"),
    ("paleta_color", "PALETTE & COLOUR"),
    ("efectos", "EFFECTS"),
    ("apariencia_tema", "APPEARANCE & THEME"),
    ("idioma_escala", "LANGUAGE & SCALE"),
    ("sistema_linux", "LINUX SYSTEM"),
    ("biblioteca", "LIBRARY"),
    ("secuencia", "SEQUENCE"),
    ("propiedades_grabacion", "PROPERTIES & RECORDING"),
    ("grabar_macro", "Record macro"),
    ("nueva_macro", "New macro"),
    ("asignar_dispositivo", "Assign to device"),
    ("firmware_perifericos", "PERIPHERAL FIRMWARE"),
    ("bios_placa", "BIOS UPDATE · MOTHERBOARD"),
    ("precaucion_no_apagar", "Caution: do not power off"),
    ("iniciar_asistente_bios", "Start BIOS assistant"),
    ("buscar_usb_bt", "Find USB / BT devices"),
    ("seleccionado", "SELECTED"),
    ("panel_universal", "UNIVERSAL PANEL"),
    ("nav_dispositivos", "Devices"),
    ("nav_raton", "Mouse"),
    ("nav_auriculares", "Headset"),
    ("nav_teclado", "Keyboard"),
    ("nav_iluminacion", "Lighting"),
    ("nav_macros", "Macros"),
    ("nav_deteccion", "Detection & catalogue"),
    ("nav_actualizaciones", "Updates"),
    ("nav_ajustes", "Settings"),
    ("perfil_activo", "Active profile"),
    ("actualizar_estado", "Refresh status"),
    ("local_sin_cuentas", "Local · No accounts · No telemetry"),
    ("titulo_dispositivos", "My devices"),
    ("sub_dispositivos", "Any mouse, keyboard, headset and RGB lights, in one panel."),
    ("bienvenido", "Welcome to Khaos"),
    ("bienvenida_texto", "Khaos finds your devices with open tools (OpenRGB, libratbag, HeadsetControl, Solaar) and only shows what each one truly declares. No accounts, no telemetry."),
    ("bienvenida_pasos", "1. Press “Find devices” to see what is detected.  2. If a tool is missing, Detection has the install command.  3. Anything untested on your hardware is marked “Unverified”."),
    ("buscar_dispositivos", "Find devices"),
    ("ir_deteccion", "Go to Detection"),
    ("entendido", "Got it, don't show again"),
    ("deteccion_universal", "Universal detection"),
    ("ver_deteccion", "View detection & tools"),
    ("titulo_iluminacion", "Lighting"),
    ("sub_iluminacion", "COLOUR EFFECTS PER DEVICE OR SYNCHRONISED"),
    ("titulo_macros", "Macros"),
    ("sub_macros", "CUSTOMISE IN KHAOS"),
    ("titulo_deteccion", "Detection & catalogue"),
    ("sub_deteccion", "ANY DEVICE, WHATEVER THE BRAND"),
    ("titulo_actualizaciones", "Updates"),
    ("sub_actualizaciones", "SYSTEM TOOLS"),
    ("titulo_ajustes", "Settings"),
    ("sub_ajustes", "KHAOS PERSONALISATION"),
    ("herramientas", "Tools"),
    ("memoria_integrada", "Onboard memory (onboard profiles)"),
    ("permisos_udev", "Permissions (udev)"),
    ("perfil_exportable", "Exportable global profile"),
    ("catalogo", "Device catalogue"),
    ("idioma", "Language"),
    ("idioma_nota", "Applies immediately and is saved. Battery voice alerts use this language via espeak-ng; the fallback WAV sounds have no words."),
    ("fuente_cjk_falta", "No CJK font found on this system: Chinese may show as boxes. Install Noto Sans CJK (noto-fonts-cjk on Arch/CachyOS, fonts-noto-cjk on Debian/Ubuntu)."),
    ("personalizacion", "Interface personalisation"),
    ("tema_interfaz", "Interface theme"),
    ("tema_neon", "Steel Neon"),
    ("tema_neon_desc", "Graphite and steel blue with neon turquoise and violet."),
    ("tema_pulso", "Violet Pulse"),
    ("tema_pulso_desc", "Violet graphite with neon violet and electric blue."),
    ("tema_voltio", "Lime Volt"),
    ("tema_voltio_desc", "Black with neon lime green and electric blue."),
    ("tema_guardado", "Theme applied and saved."),
    ("panel_gaming", "GAMING PANEL"),
    ("acento", "Accent colour"),
    ("modo_oscuro", "Dark mode"),
    ("modo_claro", "Light mode"),
    ("densidad", "Interface density %"),
    ("icono", "Khaos icon"),
    ("icono_original", "The original Khaos icon is the default and stays unchanged; these variants only change its header colour."),
    ("guardar_colores", "Save colours"),
    ("restaurar_fabrica", "Restore factory colours"),
    ("conectado", "● Connected"),
    ("sin_lectura", "○ No reading"),
    ("bateria", "Battery"),
    ("escuchar_bateria", "Hear battery"),
    ("aplicar", "Apply"),
    ("guardar", "Save"),
    ("copiar", "Copy"),
    ("buscar_catalogo_hint", "Search by name, brand or type (e.g. G502, Razer, headset)"),
    ("resultados", "result(s)"),
    ("sin_dispositivos", "No devices detected"),
    ("exportar_perfil", "Export profile"),
    ("importar_perfil", "Import profile"),
    ("bat_sin_lectura", "No reading: could not read the battery of {nombre}."),
    ("bat_critica", "Critical battery on {nombre}: {n}%. Plug it in as soon as possible."),
    ("bat_baja", "Low battery on {nombre}: {n}%."),
    ("bat_cargando", "{nombre} charging: {n}%."),
    ("bat_cargando_eta", "{nombre} charging: {n}%. About {min} minutes left."),
    ("bat_completa", "{nombre} fully charged: {n}%."),
    ("bat_normal", "{nombre} battery: {n}%."),
    ("bat_conflicto", "Note: charge readings do not agree."),
    ("upd_titulo", "Khaos updates"),
    ("upd_version_actual", "Installed version"),
    ("upd_buscar", "Check for updates"),
    ("upd_buscando", "Asking GitHub…"),
    ("upd_sin_releases", "There are no published Khaos versions on GitHub yet."),
    ("upd_al_dia", "Khaos is up to date."),
    ("upd_disponible", "A new version is available"),
    ("upd_publicada", "Published on"),
    ("upd_descargar", "Download update"),
    ("upd_ahora_no", "Not now"),
    ("upd_saltar", "Skip this version"),
    ("upd_saltada", "Version skipped; you will not be told about it again."),
    ("upd_prereleases", "Include pre-releases"),
    ("upd_automatico", "Check automatically when Khaos opens"),
    ("upd_frecuencia", "Every how many hours"),
    ("upd_guardar_ajustes", "Save update settings"),
    ("upd_sustituir", "Replace the current binary"),
    ("upd_sustituir_confirmar", "Confirm replacement with a backup copy"),
    ("upd_cabecera", "⬆ Khaos {version} available"),
    ("upd_nota_red", "GitHub is only asked when you request it or enable automatic checks. No accounts, no telemetry."),
    ("editor_titulo", "Device editor"),
    ("sincronizar_todos", "Sync all colours at once"),
    ("bios_titulo", "Motherboard BIOS"),
];

const ZH: Tabla = &[
    ("centro_control", "控制中心"),
    ("nav_catalogo", "目录"),
    ("tema_vortex", "Vortex Glass"),
    ("tema_vortex_desc", "夜蓝玻璃，配青绿与霓虹紫。David 选择的设计。"),
    ("tema_forge", "Khaos Forge"),
    ("tema_forge_desc", "工业石墨，配锻造红与琥珀色。"),
    ("sync_rgb_activa", "RGB 同步已启用"),
    ("sync_rgb_inactiva", "RGB 同步已暂停"),
    ("efecto_global", "全局效果"),
    ("onda_espectral", "光谱波浪"),
    ("aplicar_a_todos", "应用到全部"),
    ("paleta_color", "调色板与颜色"),
    ("efectos", "效果"),
    ("apariencia_tema", "外观与主题"),
    ("idioma_escala", "语言与缩放"),
    ("sistema_linux", "LINUX 系统"),
    ("biblioteca", "库"),
    ("secuencia", "序列"),
    ("propiedades_grabacion", "属性与录制"),
    ("grabar_macro", "录制宏"),
    ("nueva_macro", "新建宏"),
    ("asignar_dispositivo", "分配到设备"),
    ("firmware_perifericos", "外设固件"),
    ("bios_placa", "BIOS 更新 · 主板"),
    ("precaucion_no_apagar", "注意：请勿关机"),
    ("iniciar_asistente_bios", "启动 BIOS 助手"),
    ("buscar_usb_bt", "查找 USB / 蓝牙设备"),
    ("seleccionado", "已选择"),
    ("panel_universal", "通用面板"),
    ("nav_dispositivos", "设备"),
    ("nav_raton", "鼠标"),
    ("nav_auriculares", "耳机"),
    ("nav_teclado", "键盘"),
    ("nav_iluminacion", "灯光"),
    ("nav_macros", "宏"),
    ("nav_deteccion", "检测与目录"),
    ("nav_actualizaciones", "更新"),
    ("nav_ajustes", "设置"),
    ("perfil_activo", "当前配置文件"),
    ("actualizar_estado", "刷新状态"),
    ("local_sin_cuentas", "本地 · 无账户 · 无遥测"),
    ("titulo_dispositivos", "我的设备"),
    ("sub_dispositivos", "任何鼠标、键盘、耳机和 RGB 灯光，尽在一个面板。"),
    ("bienvenido", "欢迎使用 Khaos"),
    ("bienvenida_texto", "Khaos 使用开源工具（OpenRGB、libratbag、HeadsetControl、Solaar）查找您的设备，只显示每个工具真正声明的内容。无账户，无遥测。"),
    ("bienvenida_pasos", "1. 点击「查找设备」查看检测结果。 2. 如果缺少工具，检测页面有安装命令。 3. 未在您的硬件上验证的内容会标记为「未验证」。"),
    ("buscar_dispositivos", "查找设备"),
    ("ir_deteccion", "前往检测"),
    ("entendido", "知道了，不再显示"),
    ("deteccion_universal", "通用检测"),
    ("ver_deteccion", "查看检测与工具"),
    ("titulo_iluminacion", "灯光"),
    ("sub_iluminacion", "按设备或同步的颜色效果"),
    ("titulo_macros", "宏"),
    ("sub_macros", "在 KHAOS 中自定义"),
    ("titulo_deteccion", "检测与目录"),
    ("sub_deteccion", "任何设备，不限品牌"),
    ("titulo_actualizaciones", "更新"),
    ("sub_actualizaciones", "系统工具"),
    ("titulo_ajustes", "设置"),
    ("sub_ajustes", "KHAOS 个性化"),
    ("herramientas", "工具"),
    ("memoria_integrada", "板载内存（板载配置文件）"),
    ("permisos_udev", "权限 (udev)"),
    ("perfil_exportable", "可导出的全局配置文件"),
    ("catalogo", "设备目录"),
    ("idioma", "语言"),
    ("idioma_nota", "立即生效并保存。电池语音提醒通过 espeak-ng 使用此语言；备用 WAV 声音没有语音内容。"),
    ("fuente_cjk_falta", "系统上未找到 CJK 字体：中文可能显示为方框。请安装 Noto Sans CJK（Arch/CachyOS 上为 noto-fonts-cjk，Debian/Ubuntu 上为 fonts-noto-cjk）。"),
    ("personalizacion", "界面个性化"),
    ("tema_interfaz", "界面主题"),
    ("tema_neon", "钢铁霓虹"),
    ("tema_neon_desc", "石墨与钢蓝，配霓虹青绿与紫色。"),
    ("tema_pulso", "紫色脉冲"),
    ("tema_pulso_desc", "紫色石墨，配霓虹紫与电光蓝。"),
    ("tema_voltio", "青柠电光"),
    ("tema_voltio_desc", "黑色配霓虹青柠绿与电光蓝。"),
    ("tema_guardado", "主题已应用并保存。"),
    ("panel_gaming", "游戏面板"),
    ("acento", "强调色"),
    ("modo_oscuro", "深色模式"),
    ("modo_claro", "浅色模式"),
    ("densidad", "界面密度 %"),
    ("icono", "Khaos 图标"),
    ("icono_original", "Khaos 原始图标为默认图标，保持不变；这些变体只改变其在标题栏的颜色。"),
    ("guardar_colores", "保存颜色"),
    ("restaurar_fabrica", "恢复出厂颜色"),
    ("conectado", "● 已连接"),
    ("sin_lectura", "○ 无读数"),
    ("bateria", "电池"),
    ("escuchar_bateria", "听电池电量"),
    ("aplicar", "应用"),
    ("guardar", "保存"),
    ("copiar", "复制"),
    ("buscar_catalogo_hint", "按名称、品牌或类型搜索（例如 G502、Razer、耳机）"),
    ("resultados", "个结果"),
    ("sin_dispositivos", "未检测到设备"),
    ("exportar_perfil", "导出配置文件"),
    ("importar_perfil", "导入配置文件"),
    ("bat_sin_lectura", "无读数：无法读取 {nombre} 的电池。"),
    ("bat_critica", "{nombre} 电池电量严重不足：{n}%。请尽快充电。"),
    ("bat_baja", "{nombre} 电池电量低：{n}%。"),
    ("bat_cargando", "{nombre} 正在充电：{n}%。"),
    ("bat_cargando_eta", "{nombre} 正在充电：{n}%。大约还需 {min} 分钟。"),
    ("bat_completa", "{nombre} 已充满电：{n}%。"),
    ("bat_normal", "{nombre} 电池：{n}%。"),
    ("bat_conflicto", "注意：充电读数不一致。"),
    ("upd_titulo", "Khaos 更新"),
    ("upd_version_actual", "已安装版本"),
    ("upd_buscar", "检查更新"),
    ("upd_buscando", "正在查询 GitHub…"),
    ("upd_sin_releases", "GitHub 上还没有发布 Khaos 版本。"),
    ("upd_al_dia", "Khaos 已是最新版本。"),
    ("upd_disponible", "有新版本可用"),
    ("upd_publicada", "发布于"),
    ("upd_descargar", "下载更新"),
    ("upd_ahora_no", "暂不"),
    ("upd_saltar", "跳过此版本"),
    ("upd_saltada", "已跳过此版本，不再提醒。"),
    ("upd_prereleases", "包含预发布版本"),
    ("upd_automatico", "打开 Khaos 时自动检查"),
    ("upd_frecuencia", "每隔多少小时"),
    ("upd_guardar_ajustes", "保存更新设置"),
    ("upd_sustituir", "替换当前程序"),
    ("upd_sustituir_confirmar", "确认替换并保留备份"),
    ("upd_cabecera", "⬆ Khaos {version} 可用"),
    ("upd_nota_red", "仅在你要求或启用自动检查时查询 GitHub。无账户，无遥测。"),
    ("editor_titulo", "设备编辑器"),
    ("sincronizar_todos", "同步所有颜色"),
    ("bios_titulo", "主板 BIOS"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn tres_tablas_mismas_claves() {
        let claves = |tabla: Tabla| {
            tabla
                .iter()
                .map(|(c, _)| *c)
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(claves(ES), claves(EN));
        assert_eq!(claves(ES), claves(ZH));
        for tabla in [ES, EN, ZH] {
            assert!(tabla.iter().all(|(_, v)| !v.trim().is_empty()));
        }
    }

    #[test]
    fn idioma_round_trip_y_voz() {
        for idioma in Idioma::ALL {
            assert_eq!(Idioma::desde_id(idioma.id()), Some(idioma));
        }
        assert_eq!(Idioma::Es.voz_espeak(), "es");
        assert_eq!(Idioma::Zh.voz_espeak(), "cmn");
        fijar(Idioma::En);
        assert_eq!(t("nav_dispositivos"), "Devices");
        fijar(Idioma::Zh);
        assert_eq!(t("nav_dispositivos"), "设备");
        fijar(Idioma::Es);
        assert_eq!(t("clave-que-no-existe"), "—");
    }
}
