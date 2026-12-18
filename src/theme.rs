//! Identidad visual propia de Khaos y paletas guardadas para la torre.
//!
//! Interfaz gaming premium oscura, con identidad propia: grafito y
//! azul acero, acento neón personalizable, tarjetas con brillo sutil
//! y controles grandes y limpios. En calidad busca estar al nivel de
//! las aplicaciones gaming conocidas, sin copiar sus diseños, logos
//! ni marcas: los nombres comerciales solo aparecen cuando son el
//! nombre de un dispositivo detectado.
//!
//! Temas: «Neón de acero» (predeterminado, turquesa + violeta),
//! «Pulso violeta» (violeta + azul eléctrico) y «Voltio lima»
//! (negro + verde lima + azul eléctrico). Todos tienen modo oscuro
//! y claro y admiten acento libre.
//! Se guardan en ~/.config/khos-rust/tema.json (carpeta privada, 0700).
use eframe::egui::{self, Color32};
use serde_json::{json, Value};
use std::{fs, io::{self, Write}, os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt}, path::{Path, PathBuf}, sync::RwLock};

/// Estilo visual completo de la interfaz: paleta, brillos y
/// degradados propios de cada tema gaming de Khaos.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EstiloTema {
    Vortex,
    Forge,
    Neon,
    Pulso,
    Voltio,
}

impl EstiloTema {
    pub const ALL: [Self; 5] = [Self::Vortex, Self::Forge, Self::Neon, Self::Pulso, Self::Voltio];

    pub fn id(self) -> &'static str {
        match self {
            Self::Vortex => "vortex",
            Self::Forge => "forge",
            Self::Neon => "neon",
            Self::Pulso => "pulso",
            Self::Voltio => "voltio",
        }
    }

    pub fn desde_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.id() == id)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    pub estilo: EstiloTema,
    pub bg: [u8; 3],
    pub nav: [u8; 3],
    pub card: [u8; 3],
    /// Interior de tarjeta (superficie secundaria) de la
    /// especificación 0.6.4: Vortex #1C2233, Forge #221C25.
    pub card_inner: [u8; 3],
    /// Borde de tarjeta: Vortex #2A344D, Forge #362B3A.
    pub borde: [u8; 3],
    /// Texto principal: Vortex #F4F7FF, Forge #F8F4F6.
    pub texto: [u8; 3],
    /// Estados semánticos de la especificación 0.6.4.
    pub correcto: [u8; 3],
    pub aviso: [u8; 3],
    pub peligro: [u8; 3],
    pub accent: [u8; 3],
    pub accent2: [u8; 3],
    pub muted: [u8; 3],
    /// Densidad/escala de la interfaz en % (75..=175).
    pub densidad: u8,
    /// Color del icono en la cabecera. El predeterminado es el del
    /// icono original de Khaos (khos.svg, intacto); las variantes de
    /// personalización solo cambian este color.
    pub icono_acento: [u8; 3],
    /// Variante de color de Vortex Glass (0 = turquesa-violeta de
    /// Gemini). Ver VARIANTES_VORTEX.
    pub variante: u8,
    /// true: los iconos y siluetas siguen el acento (como en el
    /// diseño de Gemini). false: usan icono_acento elegido aparte.
    pub iconos_siguen_acento: bool,
}


/// «Vortex Glass» según la especificación 0.6.4 (PDF de Gemini):
/// fondo #090B10, tarjetas #141926, interior #1C2233, bordes
/// #2A344D, acento #A855F7, secundario #2DD4BF, texto #F4F7FF,
/// secundario #8E9BB8, correcto #34D399, aviso #FBBF24,
/// peligro #FB7185.
pub const VORTEX: Theme = Theme {
    estilo: EstiloTema::Vortex,
    bg: [9, 11, 16],
    nav: [20, 25, 38],
    card: [20, 25, 38],
    card_inner: [28, 34, 51],
    borde: [42, 52, 77],
    texto: [244, 247, 255],
    correcto: [52, 211, 153],
    aviso: [251, 191, 36],
    peligro: [251, 113, 133],
    accent: [168, 85, 247],
    accent2: [45, 212, 191],
    muted: [142, 155, 184],
    densidad: 100,
    icono_acento: [112, 237, 216],
    variante: 0,
    iconos_siguen_acento: true,
};
pub const VORTEX_CLARO: Theme = Theme {
    estilo: EstiloTema::Vortex,
    bg: [238, 240, 250],
    nav: [226, 230, 246],
    card: [255, 255, 255],
    card_inner: [226, 230, 246],
    borde: [196, 204, 228],
    texto: [22, 30, 44],
    correcto: [22, 128, 70],
    aviso: [180, 110, 0],
    peligro: [190, 35, 45],
    accent: [147, 51, 234],
    accent2: [13, 148, 136],
    muted: [92, 100, 128],
    densidad: 100,
    icono_acento: [112, 237, 216],
    variante: 0,
    iconos_siguen_acento: true,
};
/// «Khaos Forge» según la especificación 0.6.4: fondo #0D0B0E,
/// tarjetas #18141A, interior #221C25, bordes #362B3A, acento
/// #FF2A5F, secundario #FF8A00, texto #F8F4F6, secundario
/// #9E8F98, correcto #10B981, aviso #FBBF24, peligro #FF3B30.
/// Su geometría (bisel 45° de 12 px y barra de acento superior
/// centrada del 24 % del ancho) vive en vortex.rs.
pub const FORGE: Theme = Theme {
    estilo: EstiloTema::Forge,
    bg: [13, 11, 14],
    nav: [24, 20, 26],
    card: [24, 20, 26],
    card_inner: [34, 28, 37],
    borde: [54, 43, 58],
    texto: [248, 244, 246],
    correcto: [16, 185, 129],
    aviso: [251, 191, 36],
    peligro: [255, 59, 48],
    accent: [255, 42, 95],
    accent2: [255, 138, 0],
    muted: [158, 143, 152],
    densidad: 100,
    icono_acento: [112, 237, 216],
    variante: 0,
    iconos_siguen_acento: true,
};
pub const FORGE_CLARO: Theme = Theme {
    estilo: EstiloTema::Forge,
    bg: [246, 242, 240],
    nav: [236, 230, 228],
    card: [255, 255, 255],
    card_inner: [236, 230, 228],
    borde: [214, 202, 204],
    texto: [34, 26, 30],
    correcto: [16, 120, 80],
    aviso: [180, 110, 0],
    peligro: [200, 30, 30],
    accent: [185, 28, 28],
    accent2: [194, 65, 12],
    muted: [110, 100, 100],
    densidad: 100,
    icono_acento: [112, 237, 216],
    variante: 0,
    iconos_siguen_acento: true,
};

/// «Neón de acero» 0.5.0: grafito azulado más profundo, tarjetas con
/// más contraste y turquesa neón propio con violeta de segundo
/// acento. El icono conserva su turquesa original (khos.svg intacto).
pub const NEON: Theme = Theme {
    estilo: EstiloTema::Neon,
    bg: [7, 11, 18],
    nav: [10, 16, 27],
    card: [18, 27, 42],
    card_inner: [24, 36, 54],
    borde: [36, 52, 74],
    texto: [238, 245, 250],
    correcto: [74, 222, 128],
    aviso: [251, 191, 36],
    peligro: [255, 107, 107],
    accent: [0, 229, 199],
    accent2: [139, 92, 246],
    muted: [156, 172, 194],
    densidad: 100,
    icono_acento: [112, 237, 216],
    variante: 0,
    iconos_siguen_acento: true,
};

/// «Neón de acero» en claro.
pub const NEON_CLARO: Theme = Theme {
    estilo: EstiloTema::Neon,
    bg: [237, 242, 247],
    nav: [226, 234, 242],
    card: [255, 255, 255],
    card_inner: [226, 234, 242],
    borde: [198, 210, 222],
    texto: [22, 30, 44],
    correcto: [22, 128, 70],
    aviso: [180, 110, 0],
    peligro: [190, 35, 45],
    accent: [0, 150, 134],
    accent2: [116, 66, 214],
    muted: [88, 102, 120],
    densidad: 100,
    icono_acento: [112, 237, 216],
    variante: 0,
    iconos_siguen_acento: true,
};

/// «Pulso violeta»: grafito violáceo, violeta neón y azul eléctrico.
pub const PULSO: Theme = Theme {
    estilo: EstiloTema::Pulso,
    bg: [10, 8, 20],
    nav: [16, 12, 32],
    card: [27, 21, 48],
    card_inner: [36, 28, 60],
    borde: [52, 42, 84],
    texto: [240, 238, 252],
    correcto: [74, 222, 128],
    aviso: [251, 191, 36],
    peligro: [255, 107, 107],
    accent: [167, 139, 250],
    accent2: [56, 189, 248],
    muted: [178, 170, 205],
    densidad: 100,
    icono_acento: [112, 237, 216],
    variante: 0,
    iconos_siguen_acento: true,
};

/// «Pulso violeta» en claro.
pub const PULSO_CLARO: Theme = Theme {
    estilo: EstiloTema::Pulso,
    bg: [243, 241, 250],
    nav: [232, 228, 246],
    card: [255, 255, 255],
    card_inner: [232, 228, 246],
    borde: [208, 200, 230],
    texto: [30, 26, 48],
    correcto: [22, 128, 70],
    aviso: [180, 110, 0],
    peligro: [190, 35, 45],
    accent: [109, 64, 214],
    accent2: [2, 132, 199],
    muted: [99, 94, 122],
    densidad: 100,
    icono_acento: [112, 237, 216],
    variante: 0,
    iconos_siguen_acento: true,
};

/// «Voltio lima»: negro casi puro, verde lima neón y azul eléctrico.
pub const VOLTIO: Theme = Theme {
    estilo: EstiloTema::Voltio,
    bg: [5, 7, 6],
    nav: [8, 11, 9],
    card: [15, 20, 17],
    card_inner: [21, 27, 23],
    borde: [34, 46, 38],
    texto: [238, 248, 240],
    correcto: [74, 222, 128],
    aviso: [251, 191, 36],
    peligro: [255, 107, 107],
    accent: [163, 230, 53],
    accent2: [56, 189, 248],
    muted: [174, 190, 178],
    densidad: 100,
    icono_acento: [112, 237, 216],
    variante: 0,
    iconos_siguen_acento: true,
};

/// «Voltio lima» en claro.
pub const VOLTIO_CLARO: Theme = Theme {
    estilo: EstiloTema::Voltio,
    bg: [244, 248, 240],
    nav: [232, 240, 226],
    card: [255, 255, 255],
    card_inner: [232, 240, 226],
    borde: [204, 218, 196],
    texto: [24, 36, 26],
    correcto: [22, 128, 70],
    aviso: [180, 110, 0],
    peligro: [190, 35, 45],
    accent: [77, 124, 15],
    accent2: [2, 132, 199],
    muted: [92, 108, 96],
    densidad: 100,
    icono_acento: [112, 237, 216],
    variante: 0,
    iconos_siguen_acento: true,
};

/// Paletas exactas de fábrica de la 0.4.0, solo para reconocer un
/// tema guardado antiguo y subirlo al acabado 0.5.0 del mismo estilo.
const NEON_0_4: Theme = Theme {
    estilo: EstiloTema::Neon,
    bg: [10, 13, 18],
    nav: [14, 18, 25],
    card: [22, 28, 38],
    card_inner: [24, 36, 54],
    borde: [36, 52, 74],
    texto: [238, 245, 250],
    correcto: [74, 222, 128],
    aviso: [251, 191, 36],
    peligro: [255, 107, 107],
    accent: [0, 229, 199],
    accent2: [139, 92, 246],
    muted: [148, 163, 184],
    densidad: 100,
    icono_acento: [112, 237, 216],
    variante: 0,
    iconos_siguen_acento: true,
};
const NEON_CLARO_0_4: Theme = Theme {
    estilo: EstiloTema::Neon,
    bg: [238, 242, 246],
    nav: [228, 234, 240],
    card: [255, 255, 255],
    card_inner: [226, 234, 242],
    borde: [198, 210, 222],
    texto: [22, 30, 44],
    correcto: [22, 128, 70],
    aviso: [180, 110, 0],
    peligro: [190, 35, 45],
    accent: [0, 168, 150],
    accent2: [124, 77, 220],
    muted: [90, 104, 120],
    densidad: 100,
    icono_acento: [112, 237, 216],
    variante: 0,
    iconos_siguen_acento: true,
};

/// Tema de fábrica: «Neón de acero» con el acabado 0.5.0.
pub const DEFAULT: Theme = VORTEX;

/// Variantes de color de «Vortex Glass» (0.6.1): el diseño y los
/// iconos de Gemini no cambian; solo cambia la pareja de colores del
/// degradado y los acentos. La 0 es la de Gemini, turquesa-violeta.
pub const VARIANTES_VORTEX: [(&str, [u8; 3], [u8; 3]); 6] = [
    ("Turquesa-violeta ★", [168, 85, 247], [45, 212, 191]),
    ("Violeta", [139, 92, 246], [217, 70, 239]),
    ("Lima", [163, 230, 53], [45, 212, 191]),
    ("Azul eléctrico", [56, 189, 248], [59, 130, 246]),
    ("Rosa", [236, 72, 153], [168, 85, 247]),
    ("Naranja", [249, 115, 22], [236, 72, 153]),
];

impl Theme {
    /// Aplica una variante de color de Vortex Glass conservando
    /// densidad, icono y modo oscuro/claro.
    pub fn con_variante(self, variante: u8) -> Self {
        let indice = (variante as usize).min(VARIANTES_VORTEX.len() - 1);
        let (_, accent, accent2) = VARIANTES_VORTEX[indice];
        Self {
            densidad: self.densidad,
            icono_acento: self.icono_acento,
            iconos_siguen_acento: self.iconos_siguen_acento,
            variante: indice as u8,
            accent,
            accent2,
            ..Self::preset(EstiloTema::Vortex, self.es_claro())
        }
    }

    /// Paleta canónica de un estilo en oscuro o claro.
    pub fn preset(estilo: EstiloTema, claro: bool) -> Self {
        match (estilo, claro) {
            (EstiloTema::Vortex, false) => VORTEX,
            (EstiloTema::Vortex, true) => VORTEX_CLARO,
            (EstiloTema::Forge, false) => FORGE,
            (EstiloTema::Forge, true) => FORGE_CLARO,
            (EstiloTema::Neon, false) => NEON,
            (EstiloTema::Neon, true) => NEON_CLARO,
            (EstiloTema::Pulso, false) => PULSO,
            (EstiloTema::Pulso, true) => PULSO_CLARO,
            (EstiloTema::Voltio, false) => VOLTIO,
            (EstiloTema::Voltio, true) => VOLTIO_CLARO,
        }
    }

    /// True si el fondo es claro (modo claro), sea cual sea el estilo.
    pub fn es_claro(self) -> bool {
        luminosidad(self.bg) > 140.0
    }

    /// Cambia de estilo conservando densidad y color del icono. La
    /// paleta pasa a la canónica del estilo elegido (en el mismo modo
    /// oscuro/claro) para que el cambio se vea de verdad; el acento
    /// libre se puede volver a ajustar después en Ajustes.
    pub fn con_estilo(self, estilo: EstiloTema) -> Self {
        Self {
            densidad: self.densidad,
            icono_acento: self.icono_acento,
            variante: self.variante,
            iconos_siguen_acento: self.iconos_siguen_acento,
            ..Self::preset(estilo, self.es_claro())
        }
    }

    /// Cambia oscuro/claro dentro del mismo estilo, conservando
    /// densidad, icono y un acento personalizado. Si el acento es el
    /// canónico del modo anterior, se usa el canónico del nuevo modo
    /// para mantener el contraste sobre fondos claros.
    pub fn con_modo(self, claro: bool) -> Self {
        let anterior = Self::preset(self.estilo, self.es_claro());
        let nuevo = Self::preset(self.estilo, claro);
        Self {
            densidad: self.densidad,
            icono_acento: self.icono_acento,
            variante: self.variante,
            iconos_siguen_acento: self.iconos_siguen_acento,
            accent: if self.accent == anterior.accent {
                nuevo.accent
            } else {
                self.accent
            },
            ..nuevo
        }
    }

    /// Compara solo la paleta (sin densidad ni icono), para detectar
    /// temas guardados por versiones anteriores.
    fn misma_paleta(self, otro: Self) -> bool {
        self.bg == otro.bg
            && self.nav == otro.nav
            && self.card == otro.card
            && self.accent == otro.accent
            && self.accent2 == otro.accent2
            && self.muted == otro.muted
            && self.card_inner == otro.card_inner
            && self.borde == otro.borde
            && self.texto == otro.texto
            && self.correcto == otro.correcto
            && self.aviso == otro.aviso
            && self.peligro == otro.peligro
    }
}

fn luminosidad(c: [u8; 3]) -> f32 {
    0.2126 * f32::from(c[0]) + 0.7152 * f32::from(c[1]) + 0.0722 * f32::from(c[2])
}

/// Paleta de acentos neón para personalizar. Los tonos pastel
/// proceden de la paleta abierta Catppuccin (MIT, ver CREDITOS.md);
/// el turquesa y el violeta son los propios de Khaos.
pub const ACENTOS: [(&str, [u8; 3]); 11] = [
    ("Turquesa Khaos", [0, 229, 199]),
    ("Violeta Khaos", [167, 139, 250]),
    ("Azul eléctrico", [56, 189, 248]),
    ("Magenta neón", [232, 121, 249]),
    ("Verde lima", [163, 230, 53]),
    ("Verde Catppuccin", [166, 227, 161]),
    ("Azul Catppuccin", [137, 180, 250]),
    ("Malva Catppuccin", [203, 166, 247]),
    ("Rosa Catppuccin", [245, 194, 231]),
    ("Melocotón Catppuccin", [250, 179, 135]),
    ("Amarillo Catppuccin", [249, 226, 175]),
];

/// Acentos neón de Ajustes según la especificación 0.6.4:
/// [#A855F7, #2DD4BF, #FF2A5F, #39FF14, #FF8A00].
pub const ACENTOS_NEON: [[u8; 3]; 5] = [
    [168, 85, 247],
    [45, 212, 191],
    [255, 42, 95],
    [57, 255, 20],
    [255, 138, 0],
];

pub const MAX_PRESETS: usize = 8;

static CURRENT: RwLock<Theme> = RwLock::new(DEFAULT);
static PRESETS: RwLock<Vec<[u8; 3]>> = RwLock::new(Vec::new());

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

pub fn current() -> Theme {
    CURRENT.read().map(|g| *g).unwrap_or(DEFAULT)
}

pub fn set(t: Theme) {
    if let Ok(mut g) = CURRENT.write() {
        *g = t;
    }
}

pub fn presets() -> Vec<[u8; 3]> {
    PRESETS.read().map(|g| g.clone()).unwrap_or_default()
}

pub fn set_presets(p: Vec<[u8; 3]>) {
    if let Ok(mut g) = PRESETS.write() {
        *g = p;
    }
}

pub fn bg() -> Color32 { rgb(current().bg) }
pub fn nav() -> Color32 { rgb(current().nav) }
pub fn card() -> Color32 { rgb(current().card) }
pub fn card_inner() -> Color32 { rgb(current().card_inner) }
pub fn accent() -> Color32 { rgb(current().accent) }
pub fn accent2() -> Color32 { rgb(current().accent2) }
pub fn icono_acento() -> Color32 { rgb(current().icono_acento) }
/// Color principal de iconos y siluetas: sigue el acento (diseño de
/// Gemini) o el color elegido aparte en Ajustes.
pub fn icono() -> Color32 {
    let t = current();
    if t.iconos_siguen_acento { rgb(t.accent) } else { rgb(t.icono_acento) }
}
/// Segundo color de iconos/siluetas (el otro extremo del degradado).
pub fn icono2() -> Color32 {
    let t = current();
    if t.iconos_siguen_acento { rgb(t.accent2) } else { mezcla(rgb(t.icono_acento), rgb(t.accent2), 0.45) }
}
/// Brillo del acento para filetes, halos y degradados de luz.
pub fn brillo() -> Color32 {
    mezcla(accent(), Color32::WHITE, if current().es_claro() { 0.08 } else { 0.32 })
}
/// Texto principal legible según la luminosidad del fondo.
pub fn texto() -> Color32 { rgb(current().texto) }
/// Borde de tarjetas con un toque del acento: el filete de luz que
/// separa cada tarjeta del fondo sin recargar.
pub fn borde() -> Color32 { rgb(current().borde) }
/// Sombra suave de tarjetas, más profunda sobre el grafito.
pub fn sombra() -> Color32 {
    if current().es_claro() {
        Color32::from_black_alpha(42)
    } else {
        Color32::from_black_alpha(120)
    }
}
/// Color de texto legible sobre un fondo dado (botones de acento).
pub fn texto_sobre(fondo: Color32) -> Color32 {
    if luminosidad([fondo.r(), fondo.g(), fondo.b()]) > 140.0 {
        Color32::from_rgb(20, 24, 40)
    } else {
        Color32::from_rgb(238, 245, 250)
    }
}
/// Estados semánticos exactos de cada paleta (especificación 0.6.4).
pub fn correcto() -> Color32 { rgb(current().correcto) }
pub fn advertencia() -> Color32 { rgb(current().aviso) }
pub fn peligro() -> Color32 { rgb(current().peligro) }
/// Mezcla dos colores (0 = a, 1 = b) para degradados propios.
pub fn mezcla(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let canal = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t) as u8;
    Color32::from_rgb(
        canal(a.r(), b.r()),
        canal(a.g(), b.g()),
        canal(a.b(), b.b()),
    )
}
pub fn muted() -> Color32 { rgb(current().muted) }

/// Aplica el tema actual a los controles estándar de egui (botones,
/// campos, deslizadores, selección) para que convivan con las
/// tarjetas propias en ambos estilos y modos.
pub fn aplicar_visuals(ctx: &egui::Context) {
    let t = current();
    let mut visuals = if t.es_claro() {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.panel_fill = bg();
    visuals.window_fill = card();
    visuals.faint_bg_color = mezcla(bg(), card(), 0.55);
    visuals.extreme_bg_color = mezcla(bg(), Color32::BLACK, if t.es_claro() { 0.05 } else { 0.35 });
    visuals.code_bg_color = visuals.extreme_bg_color;
    visuals.override_text_color = Some(texto());
    visuals.hyperlink_color = accent();
    visuals.warn_fg_color = advertencia();
    visuals.error_fg_color = peligro();
    visuals.selection.bg_fill = mezcla(accent(), bg(), if t.es_claro() { 0.72 } else { 0.62 });
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, accent());
    visuals.window_stroke = egui::Stroke::new(1.0_f32, borde());
    visuals.window_rounding = egui::Rounding::same(14.0);
    visuals.menu_rounding = egui::Rounding::same(10.0);
    visuals.button_frame = true;
    visuals.striped = true;
    visuals.slider_trailing_fill = true;

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = card();
    widgets.noninteractive.weak_bg_fill = mezcla(card(), bg(), 0.35);
    widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, borde());
    widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, texto());
    widgets.noninteractive.rounding = egui::Rounding::same(10.0);

    widgets.inactive.bg_fill = mezcla(card(), bg(), 0.25);
    widgets.inactive.weak_bg_fill = mezcla(card(), bg(), 0.45);
    widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, borde());
    widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, texto());
    widgets.inactive.rounding = egui::Rounding::same(10.0);

    widgets.hovered.bg_fill = mezcla(card(), accent(), if t.es_claro() { 0.16 } else { 0.22 });
    widgets.hovered.weak_bg_fill = mezcla(card(), accent(), 0.12);
    widgets.hovered.bg_stroke = egui::Stroke::new(1.2_f32, accent());
    widgets.hovered.fg_stroke = egui::Stroke::new(1.2_f32, texto());
    widgets.hovered.rounding = egui::Rounding::same(10.0);
    widgets.hovered.expansion = 1.0;

    widgets.active.bg_fill = mezcla(card(), accent(), if t.es_claro() { 0.28 } else { 0.34 });
    widgets.active.weak_bg_fill = mezcla(card(), accent(), 0.2);
    widgets.active.bg_stroke = egui::Stroke::new(1.4_f32, accent());
    widgets.active.fg_stroke = egui::Stroke::new(1.4_f32, texto());
    widgets.active.rounding = egui::Rounding::same(10.0);
    widgets.active.expansion = 1.0;

    widgets.open.bg_fill = mezcla(card(), accent(), 0.18);
    widgets.open.weak_bg_fill = mezcla(card(), accent(), 0.12);
    widgets.open.bg_stroke = egui::Stroke::new(1.2_f32, accent());
    widgets.open.fg_stroke = egui::Stroke::new(1.2_f32, texto());
    widgets.open.rounding = egui::Rounding::same(10.0);

    ctx.set_visuals(visuals);
}

fn dir() -> io::Result<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").filter(|p| Path::new(p).is_absolute()).map(|p| Path::new(&p).join(".config")))
        .ok_or_else(|| io::Error::other("No se encontró la carpeta de configuración"))?;
    Ok(base.join("khos-rust"))
}

fn file() -> io::Result<PathBuf> {
    Ok(dir()?.join("tema.json"))
}

fn parse_rgb(v: &Value) -> Option<[u8; 3]> {
    let a = v.as_array()?;
    if a.len() != 3 {
        return None;
    }
    let mut out = [0u8; 3];
    for (i, n) in a.iter().enumerate() {
        out[i] = u8::try_from(n.as_u64()?).ok()?;
    }
    Some(out)
}

fn parse(s: &str) -> Result<(Theme, Vec<[u8; 3]>), String> {
    if s.len() > 8192 {
        return Err("El archivo de colores es demasiado grande".into());
    }
    let v: Value = serde_json::from_str(s).map_err(|_| "El archivo de colores no es un JSON válido".to_string())?;
    let mut t = DEFAULT;
    if let Some(tema) = v.get("tema") {
        // Sin «estilo» es un tema guardado por 0.4.0 o anterior: se
        // parte de «Neón de acero» para respetar sus colores. Si la
        // paleta guardada era exactamente la de fábrica antigua, se
        // sube al acabado 0.5.0 del mismo estilo; si era
        // personalizada, se conserva tal cual.
        let estilo_guardado = match tema.get("estilo") {
            None => None,
            Some(x) => Some(
                x.as_str()
                    .and_then(EstiloTema::desde_id)
                    .ok_or("Estilo de tema no válido")?,
            ),
        };
        t = match estilo_guardado {
            Some(estilo) => Theme::preset(estilo, false),
            None => NEON,
        };
        let campo = |nombre: &str, actual: [u8; 3]| -> Result<[u8; 3], String> {
            match tema.get(nombre) {
                None => Ok(actual),
                Some(x) => parse_rgb(x).ok_or_else(|| format!("Color no válido: {nombre}")),
            }
        };
        t.bg = campo("fondo", t.bg)?;
        t.nav = campo("navegacion", t.nav)?;
        t.card = campo("tarjeta", t.card)?;
        t.accent = campo("acento", t.accent)?;
        t.accent2 = campo("acento2", t.accent2)?;
        t.muted = campo("texto_suave", t.muted)?;
        // Campos de la especificación 0.6.4: opcionales para que un
        // tema.json anterior siga cargando (toman los del preset).
        t.card_inner = campo("tarjeta_interior", t.card_inner)?;
        t.borde = campo("borde", t.borde)?;
        t.texto = campo("texto", t.texto)?;
        t.correcto = campo("correcto", t.correcto)?;
        t.aviso = campo("aviso", t.aviso)?;
        t.peligro = campo("peligro", t.peligro)?;
        t.icono_acento = campo("icono_acento", t.icono_acento)?;
        if let Some(v) = tema.get("variante") {
            let v = v.as_u64().ok_or("Variante no válida")?;
            t.variante = u8::try_from(v)
                .ok()
                .filter(|v| (*v as usize) < VARIANTES_VORTEX.len())
                .ok_or("Variante no válida")?;
        }
        if let Some(v) = tema.get("iconos_siguen_acento") {
            t.iconos_siguen_acento = v.as_bool().ok_or("Opción de iconos no válida")?;
        }
        if let Some(d) = tema.get("densidad") {
            let d = d.as_u64().ok_or("Densidad no válida")?;
            t.densidad = u8::try_from(d)
                .ok()
                .filter(|d| (75..=175).contains(d))
                .ok_or("Densidad no válida")?;
        }
        // Un tema de fábrica de versiones anteriores sube al nuevo
        // principal «Vortex Glass»; uno personalizado se conserva.
        if t.misma_paleta(NEON_0_4) || t.misma_paleta(NEON) {
            t = Theme { densidad: t.densidad, icono_acento: t.icono_acento, variante: t.variante, iconos_siguen_acento: t.iconos_siguen_acento, ..VORTEX };
        } else if t.misma_paleta(NEON_CLARO_0_4) || t.misma_paleta(NEON_CLARO) {
            t = Theme { densidad: t.densidad, icono_acento: t.icono_acento, variante: t.variante, iconos_siguen_acento: t.iconos_siguen_acento, ..VORTEX_CLARO };
        }
        // Paletas de fábrica 0.6.3 de Vortex/Forge: suben a las
        // exactas de la especificación 0.6.4 conservando densidad,
        // icono, variante y un acento personalizado si lo había.
        if t.estilo == EstiloTema::Vortex && !t.es_claro()
            && t.bg == [7, 10, 19] && t.card == [18, 23, 40] && t.muted == [168, 178, 205] {
            let (accent, accent2) = (t.accent, t.accent2);
            t = Theme { densidad: t.densidad, icono_acento: t.icono_acento, variante: t.variante,
                iconos_siguen_acento: t.iconos_siguen_acento, accent, accent2, ..VORTEX };
        }
        if t.estilo == EstiloTema::Forge && !t.es_claro()
            && t.bg == [12, 12, 15] && t.card == [30, 29, 34] && t.muted == [180, 174, 178] {
            let acento_de_fabrica = t.accent == [248, 113, 113] && t.accent2 == [251, 146, 60];
            let (accent, accent2) = if acento_de_fabrica { (FORGE.accent, FORGE.accent2) } else { (t.accent, t.accent2) };
            t = Theme { densidad: t.densidad, icono_acento: t.icono_acento, variante: t.variante,
                iconos_siguen_acento: t.iconos_siguen_acento, accent, accent2, ..FORGE };
        }
    }
    let paletas = match v.get("paletas").and_then(Value::as_array) {
        None => Vec::new(),
        Some(lista) if lista.len() <= MAX_PRESETS => lista
            .iter()
            .map(|x| parse_rgb(x).ok_or_else(|| "Paleta no válida".to_string()))
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err("Hay demasiadas paletas guardadas".into()),
    };
    Ok((t, paletas))
}

/// Carga el tema guardado (o el de fábrica si no existe) y lo aplica.
pub fn load() -> Result<(), String> {
    let path = file().map_err(|e| e.to_string())?;
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() && meta.len() <= 8192 => (),
        Ok(_) => return Err("KHOS no abre enlaces ni archivos de colores demasiado grandes".into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.to_string()),
    }
    let (t, p) = parse(&fs::read_to_string(path).map_err(|e| e.to_string())?)?;
    set(t);
    set_presets(p);
    Ok(())
}

/// Guarda el tema y las paletas de la torre.
pub fn save(t: Theme, paletas: &[[u8; 3]]) -> Result<(), String> {
    if paletas.len() > MAX_PRESETS {
        return Err("Hay demasiadas paletas guardadas".into());
    }
    let encoded = json!({
        "tema": {
            "estilo": t.estilo.id(),
            "fondo": t.bg, "navegacion": t.nav, "tarjeta": t.card,
            "acento": t.accent, "acento2": t.accent2, "texto_suave": t.muted,
            "tarjeta_interior": t.card_inner, "borde": t.borde, "texto": t.texto,
            "correcto": t.correcto, "aviso": t.aviso, "peligro": t.peligro,
            "densidad": t.densidad, "icono_acento": t.icono_acento, "variante": t.variante, "iconos_siguen_acento": t.iconos_siguen_acento
        },
        "paletas": paletas,
    })
    .to_string();
    parse(&encoded)?;
    let path = file().map_err(|e| e.to_string())?;
    let parent = path.parent().ok_or("No hay carpeta de configuración")?;
    fs::DirBuilder::new().recursive(true).mode(0o700).create(parent).map_err(|e| e.to_string())?;
    let meta = fs::symlink_metadata(parent).map_err(|e| e.to_string())?;
    if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 {
        return Err("La carpeta de KHOS no es privada".into());
    }
    let stage = parent.join(format!(".tema-{}.tmp", std::process::id()));
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&stage)
        .map_err(|e| e.to_string())?;
    let result = f
        .write_all(encoded.as_bytes())
        .and_then(|_| f.sync_all())
        .and_then(|_| fs::rename(&stage, &path));
    if result.is_err() {
        let _ = fs::remove_file(stage);
    }
    result.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn theme_file_accepts_custom_colors_and_rejects_bad_ones() {
        // Tema antiguo (sin estilo) con acento personalizado: se
        // conserva su paleta «Neón de acero» y el acento elegido.
        let (t, p) = parse(r#"{"tema":{"acento":[255,0,128]},"paletas":[[1,2,3]]}"#).unwrap();
        assert_eq!(t.accent, [255, 0, 128]);
        assert_eq!(t.estilo, EstiloTema::Neon);
        assert_eq!(t.bg, NEON.bg);
        assert_eq!(p, vec![[1, 2, 3]]);
        assert!(parse(r#"{"tema":{"acento":[256,0,0]}}"#).is_err());
        assert!(parse(r#"{"tema":{"fondo":"negro"}}"#).is_err());
        assert!(parse(r#"{"tema":{"estilo":"rey"}}"#).is_err());
    }

    #[test]
    fn neon_es_el_predeterminado_y_pulso_es_la_alternativa() {
        assert_eq!(DEFAULT, VORTEX);
        assert_eq!(DEFAULT.estilo, EstiloTema::Vortex);
        assert_eq!(Theme::preset(EstiloTema::Vortex, false), VORTEX);
        assert_eq!(Theme::preset(EstiloTema::Forge, false), FORGE);
        assert_eq!(Theme::preset(EstiloTema::Pulso, false), PULSO);
        assert_eq!(Theme::preset(EstiloTema::Pulso, true), PULSO_CLARO);
        assert_eq!(Theme::preset(EstiloTema::Neon, true), NEON_CLARO);
        assert_eq!(Theme::preset(EstiloTema::Voltio, false), VOLTIO);
        assert_eq!(Theme::preset(EstiloTema::Voltio, true), VOLTIO_CLARO);
        for estilo in EstiloTema::ALL {
            assert_eq!(EstiloTema::desde_id(estilo.id()), Some(estilo));
        }
    }

    #[test]
    fn paletas_exactas_especificacion_0_6_4() {
        // Vortex Glass del PDF de Gemini.
        assert_eq!(VORTEX.bg, [9, 11, 16]); // #090B10
        assert_eq!(VORTEX.card, [20, 25, 38]); // #141926
        assert_eq!(VORTEX.card_inner, [28, 34, 51]); // #1C2233
        assert_eq!(VORTEX.borde, [42, 52, 77]); // #2A344D
        assert_eq!(VORTEX.accent, [168, 85, 247]); // #A855F7
        assert_eq!(VORTEX.accent2, [45, 212, 191]); // #2DD4BF
        assert_eq!(VORTEX.texto, [244, 247, 255]); // #F4F7FF
        assert_eq!(VORTEX.muted, [142, 155, 184]); // #8E9BB8
        assert_eq!(VORTEX.correcto, [52, 211, 153]); // #34D399
        assert_eq!(VORTEX.aviso, [251, 191, 36]); // #FBBF24
        assert_eq!(VORTEX.peligro, [251, 113, 133]); // #FB7185
        // Khaos Forge del PDF de Gemini.
        assert_eq!(FORGE.bg, [13, 11, 14]); // #0D0B0E
        assert_eq!(FORGE.card, [24, 20, 26]); // #18141A
        assert_eq!(FORGE.card_inner, [34, 28, 37]); // #221C25
        assert_eq!(FORGE.borde, [54, 43, 58]); // #362B3A
        assert_eq!(FORGE.accent, [255, 42, 95]); // #FF2A5F
        assert_eq!(FORGE.accent2, [255, 138, 0]); // #FF8A00
        assert_eq!(FORGE.texto, [248, 244, 246]); // #F8F4F6
        assert_eq!(FORGE.muted, [158, 143, 152]); // #9E8F98
        assert_eq!(FORGE.correcto, [16, 185, 129]); // #10B981
        assert_eq!(FORGE.aviso, [251, 191, 36]); // #FBBF24
        assert_eq!(FORGE.peligro, [255, 59, 48]); // #FF3B30
        assert_eq!(ACENTOS_NEON, [[168, 85, 247], [45, 212, 191], [255, 42, 95], [57, 255, 20], [255, 138, 0]]);
        // Un tema.json 0.6.3 de fábrica sube a la paleta exacta…
        let (t, _) = parse(r#"{"tema":{"estilo":"vortex","fondo":[7,10,19],"navegacion":[15,19,34],"tarjeta":[18,23,40],"acento":[168,85,247],"acento2":[45,212,191],"texto_suave":[168,178,205],"densidad":110}}"#).unwrap();
        assert_eq!(t.bg, VORTEX.bg);
        assert_eq!(t.card_inner, VORTEX.card_inner);
        assert_eq!(t.densidad, 110);
        let (f, _) = parse(r#"{"tema":{"estilo":"forge","fondo":[12,12,15],"navegacion":[20,20,24],"tarjeta":[30,29,34],"acento":[248,113,113],"acento2":[251,146,60],"texto_suave":[180,174,178]}}"#).unwrap();
        assert_eq!(f.accent, FORGE.accent);
        assert_eq!(f.borde, FORGE.borde);
        // …y uno personalizado sin los campos nuevos sigue cargando.
        let (c, _) = parse(r#"{"tema":{"estilo":"vortex","fondo":[1,2,3]}}"#).unwrap();
        assert_eq!(c.bg, [1, 2, 3]);
        assert_eq!(c.card_inner, VORTEX.card_inner);
    }

    #[test]
    fn selector_cambia_estilo_y_modo_conservando_densidad_e_icono() {
        let personalizado = Theme { densidad: 115, icono_acento: [1, 2, 3], ..NEON };
        let pulso = personalizado.con_estilo(EstiloTema::Pulso);
        assert_eq!(pulso.estilo, EstiloTema::Pulso);
        assert_eq!(pulso.bg, PULSO.bg);
        assert_eq!(pulso.densidad, 115);
        assert_eq!(pulso.icono_acento, [1, 2, 3]);

        // Acento canónico oscuro -> acento legible en claro.
        let claro = NEON.con_modo(true);
        assert_eq!(claro.estilo, EstiloTema::Neon);
        assert_eq!(claro.accent, NEON_CLARO.accent);
        assert!(claro.es_claro());
        // Un acento libre se conserva al cambiar de modo.
        let libre = Theme { accent: [255, 0, 128], ..NEON }.con_modo(true);
        assert_eq!(libre.accent, [255, 0, 128]);
        // Cambiar de estilo en claro conserva el modo claro.
        assert_eq!(claro.con_estilo(EstiloTema::Pulso).bg, PULSO_CLARO.bg);
    }

    #[test]
    fn variantes_vortex_y_color_de_iconos() {
        // La variante 0 es la de Gemini, turquesa-violeta.
        let gemini = VORTEX.con_variante(0);
        assert_eq!(gemini.accent, VORTEX.accent);
        assert_eq!(gemini.accent2, VORTEX.accent2);
        for (i, (_, accent, accent2)) in VARIANTES_VORTEX.iter().enumerate() {
            let t = VORTEX.con_variante(i as u8);
            assert_eq!(t.estilo, EstiloTema::Vortex);
            assert_eq!(t.variante, i as u8);
            assert_eq!(&t.accent, accent);
            assert_eq!(&t.accent2, accent2);
            assert_eq!(t.bg, VORTEX.bg, "la base de Gemini no cambia");
        }
        // Densidad e icono se conservan; índice fuera de rango se acota.
        let t = Theme { densidad: 120, icono_acento: [1, 2, 3], iconos_siguen_acento: false, ..VORTEX }
            .con_variante(99);
        assert_eq!(t.variante, 5);
        assert_eq!(t.densidad, 120);
        assert!(!t.iconos_siguen_acento);
        // Guardado y carga de variante e iconos.
        let (vuelta, _) = parse(r#"{"tema":{"estilo":"vortex","variante":3,"iconos_siguen_acento":false}}"#).unwrap();
        assert_eq!(vuelta.variante, 3);
        assert!(!vuelta.iconos_siguen_acento);
        assert!(parse(r#"{"tema":{"estilo":"vortex","variante":9}}"#).is_err());
    }

    #[test]
    fn tema_antiguo_de_fabrica_sube_al_acabado_0_5() {
        // Exactamente la paleta guardada por la 0.4.0 de fábrica.
        let antiguo = r#"{"tema":{"fondo":[10,13,18],"navegacion":[14,18,25],
            "tarjeta":[22,28,38],"acento":[0,229,199],"acento2":[139,92,246],
            "texto_suave":[148,163,184],"densidad":110,"icono_acento":[9,9,9]}}"#;
        let (t, _) = parse(antiguo).unwrap();
        assert_eq!(t.estilo, EstiloTema::Vortex);
        assert_eq!(t.bg, VORTEX.bg);
        assert_eq!(t.densidad, 110);
        assert_eq!(t.icono_acento, [9, 9, 9]);

        // Con estilo guardado se respeta, también «Pulso violeta».
        let (n, _) = parse(r#"{"tema":{"estilo":"vortex"}}"#).unwrap();
        assert_eq!(n, VORTEX);
        let (r, _) = parse(r#"{"tema":{"estilo":"pulso","acento":[1,2,3]}}"#).unwrap();
        assert_eq!(r.estilo, EstiloTema::Pulso);
        assert_eq!(r.accent, [1, 2, 3]);
        assert_eq!(r.bg, PULSO.bg);
    }
}
