//! Imagen original por dispositivo (0.6.5), pedido por David: al
//! conectar un teclado o dispositivo debe salir su imagen original
//! (foto del modelo real), no solo una silueta genérica.
//!
//! Orden de elección, siempre honesto:
//! 1. Foto propia del usuario (`~/.config/khos-rust/imagenes/`).
//! 2. Imagen de la biblioteca de Khaos para ese modelo EXACTO, solo
//!    con licencia que permite redistribuir (Wikimedia Commons CC0 /
//!    CC BY / CC BY-SA), citada con autor, URL y licencia en
//!    `assets/dispositivos/manifiesto.json`, CREDITOS.md y la app.
//! 3. Sin imagen: silueta neón de Gemini y «Sin imagen del modelo».
//!    Nunca la foto de otro modelo fingiendo ser el suyo.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImagenBiblioteca {
    /// Marca + modelo exactos, como en la biblioteca de dispositivos.
    pub modelo: &'static str,
    pub fichero: &'static str,
    pub autor: &'static str,
    pub fuente: &'static str,
    pub licencia: &'static str,
    pub licencia_url: &'static str,
    pub bytes: &'static [u8],
}

/// Biblioteca de imágenes incrustada. Cada entrada es el modelo
/// exacto de la foto; ver manifiesto.json para el detalle.
pub const BIBLIOTECA: &[ImagenBiblioteca] = &[
    ImagenBiblioteca { modelo: "Logitech G502 X PLUS", fichero: "logitech-g502-x-plus.jpg", autor: "Stan Lee",
        fuente: "https://commons.wikimedia.org/wiki/File:2026_G502_X_PLUS_(side_view).jpg", licencia: "CC BY-SA 4.0", licencia_url: "https://creativecommons.org/licenses/by-sa/4.0",
        bytes: include_bytes!("../assets/dispositivos/logitech-g502-x-plus.jpg") },
    ImagenBiblioteca { modelo: "Logitech G733", fichero: "logitech-g733.jpg", autor: "Solomon203",
        fuente: "https://commons.wikimedia.org/wiki/File:Logitech_G733_and_Twitch_Headphone_Stand_at_K7_Entertainment_live_studio_20251004.jpg", licencia: "CC BY-SA 4.0", licencia_url: "https://creativecommons.org/licenses/by-sa/4.0",
        bytes: include_bytes!("../assets/dispositivos/logitech-g733.jpg") },
    ImagenBiblioteca { modelo: "Logitech G502 HERO", fichero: "logitech-g502-hero.jpg", autor: "Spiileer",
        fuente: "https://commons.wikimedia.org/wiki/File:G502_Hero.jpg", licencia: "CC0 1.0", licencia_url: "https://creativecommons.org/publicdomain/zero/1.0/",
        bytes: include_bytes!("../assets/dispositivos/logitech-g502-hero.jpg") },
    ImagenBiblioteca { modelo: "Keychron K8", fichero: "keychron-k8.jpg", autor: "Triple-green",
        fuente: "https://commons.wikimedia.org/wiki/File:Keychron_K8_Non-Backlight_Wireless_Mechanical_Keyboard_-_52766711146_(cropped).jpg", licencia: "CC BY 2.0", licencia_url: "https://creativecommons.org/licenses/by/2.0",
        bytes: include_bytes!("../assets/dispositivos/keychron-k8.jpg") },
    ImagenBiblioteca { modelo: "Logitech MX Master 3S", fichero: "logitech-mx-master-3s.jpg", autor: "Hayden Schiff",
        fuente: "https://commons.wikimedia.org/wiki/File:Logitech_MX_Master_3S_HS01.jpg", licencia: "CC BY 4.0", licencia_url: "https://creativecommons.org/licenses/by/4.0",
        bytes: include_bytes!("../assets/dispositivos/logitech-mx-master-3s.jpg") },
    ImagenBiblioteca { modelo: "Logitech G305", fichero: "logitech-g305.jpg", autor: "Julien Sinan",
        fuente: "https://commons.wikimedia.org/wiki/File:Une_souris_Logitech_G305..jpg", licencia: "CC BY-SA 4.0", licencia_url: "https://creativecommons.org/licenses/by-sa/4.0",
        bytes: include_bytes!("../assets/dispositivos/logitech-g305.jpg") },
    ImagenBiblioteca { modelo: "Logitech G903 LIGHTSPEED", fichero: "logitech-g903.jpg", autor: "Jacek Halicki",
        fuente: "https://commons.wikimedia.org/wiki/File:2023_Mysz_komputerowa_Logitech_G903_Lightspeed.jpg", licencia: "CC BY-SA 4.0", licencia_url: "https://creativecommons.org/licenses/by-sa/4.0",
        bytes: include_bytes!("../assets/dispositivos/logitech-g903.jpg") },
    ImagenBiblioteca { modelo: "Razer BlackWidow Ultimate 2014", fichero: "razer-blackwidow-ultimate-2014.jpg", autor: "osman.gucel",
        fuente: "https://commons.wikimedia.org/wiki/File:Razer_BlackWidow_Ultimate_2014_Elite_Mechanical_Gaming_Keyboard.jpg", licencia: "CC BY 2.0", licencia_url: "https://creativecommons.org/licenses/by/2.0",
        bytes: include_bytes!("../assets/dispositivos/razer-blackwidow-ultimate-2014.jpg") },
    ImagenBiblioteca { modelo: "Microsoft Xbox Wireless Controller Series X|S", fichero: "microsoft-xbox-wireless-controller-series-xs.jpg", autor: "uKER",
        fuente: "https://commons.wikimedia.org/wiki/File:Xbox_Series_Controller_Carbon_Black.jpg", licencia: "CC BY-SA 4.0", licencia_url: "https://creativecommons.org/licenses/by-sa/4.0",
        bytes: include_bytes!("../assets/dispositivos/microsoft-xbox-wireless-controller-series-xs.jpg") },
];

#[derive(Clone, Debug, PartialEq)]
pub enum Fuente {
    /// Foto puesta por el usuario en su configuración.
    Propia(PathBuf),
    /// Imagen libre de la biblioteca para ese modelo exacto.
    Biblioteca(&'static ImagenBiblioteca),
    /// No hay imagen de ese modelo: silueta + aviso.
    SinImagen,
}

impl Fuente {
    pub fn etiqueta(&self) -> String {
        match self {
            Fuente::Propia(_) => "Tu foto".to_string(),
            Fuente::Biblioteca(img) => {
                format!("Foto: {} · {} · {}", img.autor, img.licencia, img.fuente)
            }
            Fuente::SinImagen => "Sin imagen del modelo".to_string(),
        }
    }
}

/// Clave estable por modelo para ficheros y caché: minúsculas,
/// sin acentos básicos y guiones.
pub fn slug(modelo: &str) -> String {
    let mut salida = String::new();
    for c in modelo.chars() {
        let c = match c {
            'á' | 'à' | 'ä' | 'Á' => 'a',
            'é' | 'è' | 'ë' | 'É' => 'e',
            'í' | 'ì' | 'ï' | 'Í' => 'i',
            'ó' | 'ò' | 'ö' | 'Ó' => 'o',
            'ú' | 'ù' | 'ü' | 'Ú' => 'u',
            'ñ' | 'Ñ' => 'n',
            otro => otro,
        };
        if c.is_ascii_alphanumeric() {
            salida.push(c.to_ascii_lowercase());
        } else if !salida.ends_with('-') && !salida.is_empty() {
            salida.push('-');
        }
    }
    salida.trim_matches('-').to_string()
}

/// ¿El nombre conectado corresponde a este modelo exacto? El modelo
/// completo de la biblioteca debe aparecer en el nombre real (o al
/// revés si la vía da el nombre más largo con coletillas tipo
/// LIGHTSPEED), sin cruzar modelos parecidos: «G502 HERO» no casa
/// con «Logitech G502 X PLUS» ni «G733» con «G735».
pub fn modelo_casa(nombre_real: &str, modelo_biblioteca: &str) -> bool {
    let real = slug(nombre_real);
    let modelo = slug(modelo_biblioteca);
    if modelo.is_empty() || real.is_empty() {
        return false;
    }
    // Coincidencia por palabras completas y solo con coletillas
    // genéricas tras el modelo («G733 LIGHTSPEED» sí; «Keychron K8
    // Pro» no casa con la foto del K8 a secas).
    const COLETILLAS: &[&str] = &["lightspeed", "wireless", "gaming", "mouse", "headset", "keyboard", "rgb"];
    let casa_con_coletillas = |real: &str, modelo: &str| -> bool {
        if real == modelo { return true; }
        match real.strip_prefix(&format!("{modelo}-")) {
            Some(resto) => resto.split('-').all(|w| COLETILLAS.contains(&w)),
            None => false,
        }
    };
    casa_con_coletillas(&real, &modelo)
        // La vía a veces da solo el modelo sin marca («G502 HERO»).
        || casa_con_coletillas(&real, &modelo.split('-').skip(1).collect::<Vec<_>>().join("-"))
}

pub fn de_biblioteca(nombre_real: &str) -> Option<&'static ImagenBiblioteca> {
    BIBLIOTECA
        .iter()
        .find(|img| modelo_casa(nombre_real, img.modelo))
}

pub fn carpeta_fotos() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|p| Path::new(p).is_absolute())
                .map(|p| Path::new(&p).join(".config"))
        })?;
    Some(base.join("khos-rust/imagenes"))
}

pub fn foto_propia_en(carpeta: &Path, modelo: &str) -> Option<PathBuf> {
    let clave = slug(modelo);
    if clave.is_empty() {
        return None;
    }
    for extension in ["png", "jpg", "jpeg"] {
        let ruta = carpeta.join(format!("{clave}.{extension}"));
        if ruta.is_file() {
            return Some(ruta);
        }
    }
    None
}

pub fn foto_propia(modelo: &str) -> Option<PathBuf> {
    foto_propia_en(&carpeta_fotos()?, modelo)
}

/// Selección completa para un nombre real conectado.
pub fn seleccionar(nombre_real: &str) -> Fuente {
    if let Some(ruta) = foto_propia(nombre_real) {
        return Fuente::Propia(ruta);
    }
    // La foto propia también puede guardarse con el nombre completo
    // de la biblioteca cuando la vía da el modelo sin marca.
    if let Some(img) = de_biblioteca(nombre_real) {
        if let Some(ruta) = foto_propia(img.modelo) {
            return Fuente::Propia(ruta);
        }
        return Fuente::Biblioteca(img);
    }
    Fuente::SinImagen
}

fn extension_valida(ruta: &Path) -> Option<&'static str> {
    match ruta
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => Some("png"),
        Some("jpg") | Some("jpeg") => Some("jpg"),
        _ => None,
    }
}

/// Guarda la foto del usuario para ese modelo en su configuración.
/// Valida que el fichero sea de verdad una imagen PNG/JPEG legible y
/// de tamaño razonable antes de copiar nada.
pub fn guardar_foto_propia(modelo: &str, origen: &Path) -> Result<PathBuf, String> {
    guardar_foto_propia_en(&carpeta_fotos().ok_or("Sin carpeta de configuración")?, modelo, origen)
}

pub fn guardar_foto_propia_en(carpeta: &Path, modelo: &str, origen: &Path) -> Result<PathBuf, String> {
    let clave = slug(modelo);
    if clave.is_empty() {
        return Err("Escribe primero el nombre del dispositivo.".into());
    }
    let extension = extension_valida(origen)
        .ok_or("La foto debe ser PNG o JPG.")?;
    let meta = std::fs::metadata(origen)
        .map_err(|_| format!("No se encuentra la foto en {}", origen.display()))?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > 12 * 1024 * 1024 {
        return Err("La foto no es válida o pesa más de 12 MB.".into());
    }
    let bytes = std::fs::read(origen).map_err(|e| format!("No se pudo leer la foto: {e}"))?;
    image::load_from_memory(&bytes)
        .map_err(|_| "Ese fichero no es una imagen PNG/JPG legible.".to_string())?;
    std::fs::create_dir_all(carpeta)
        .map_err(|e| format!("No se pudo crear {}: {e}", carpeta.display()))?;
    // Una sola foto por modelo: fuera la anterior de otra extensión.
    for ext in ["png", "jpg", "jpeg"] {
        let _ = std::fs::remove_file(carpeta.join(format!("{clave}.{ext}")));
    }
    let destino = carpeta.join(format!("{clave}.{extension}"));
    std::fs::write(&destino, &bytes)
        .map_err(|e| format!("No se pudo guardar tu foto: {e}"))?;
    Ok(destino)
}

/// Quita la foto propia: vuelve la imagen de biblioteca o la silueta.
pub fn quitar_foto_propia(modelo: &str) -> Result<bool, String> {
    let Some(carpeta) = carpeta_fotos() else {
        return Ok(false);
    };
    quitar_foto_propia_en(&carpeta, modelo)
}

pub fn quitar_foto_propia_en(carpeta: &Path, modelo: &str) -> Result<bool, String> {
    let clave = slug(modelo);
    let mut quitada = false;
    for ext in ["png", "jpg", "jpeg"] {
        match std::fs::remove_file(carpeta.join(format!("{clave}.{ext}"))) {
            Ok(()) => quitada = true,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("No se pudo quitar tu foto: {e}")),
        }
    }
    Ok(quitada)
}

/// Búsqueda en línea SOLO cuando el usuario la pide: abre Wikimedia
/// Commons (imágenes con licencia libre) buscando ese modelo. Khaos
/// no descarga ni guarda nada de la web por su cuenta; si el usuario
/// encuentra una foto, la pone con «Poner mi foto» y debe revisar la
/// licencia en la página de la imagen.
pub fn url_busqueda(modelo: &str) -> String {
    let consulta: String = modelo
        .chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' => c.to_string(),
            ' ' => "+".to_string(),
            otro => format!("%{:02X}", otro as u32),
        })
        .collect();
    format!(
        "https://commons.wikimedia.org/w/index.php?search={consulta}&title=Special:MediaSearch&type=image"
    )
}

pub fn abrir_busqueda(modelo: &str) -> Result<(), String> {
    let url = url_busqueda(modelo);
    std::process::Command::new("xdg-open")
        .arg(&url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("No se pudo abrir el navegador: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_y_casa_solo_modelo_exacto() {
        assert_eq!(slug("Logitech G502 X PLUS"), "logitech-g502-x-plus");
        assert_eq!(slug("Gigabyte B760 GAMING X DDR4"), "gigabyte-b760-gaming-x-ddr4");
        assert!(modelo_casa("Logitech G502 HERO", "Logitech G502 HERO"));
        assert!(modelo_casa("G502 HERO", "Logitech G502 HERO"));
        assert!(modelo_casa("Logitech G733 LIGHTSPEED", "Logitech G733"));
        // Modelos parecidos NO casan: nunca foto de otro modelo.
        assert!(!modelo_casa("Logitech G502 X PLUS", "Logitech G502 HERO"));
        assert!(!modelo_casa("Logitech G502 HERO", "Logitech G502 X PLUS"));
        assert!(!modelo_casa("Logitech G735", "Logitech G733"));
        assert!(!modelo_casa("Ratón sin conectar", "Logitech G502 HERO"));
        assert!(!modelo_casa("Keychron K8 Pro", "Keychron K8"));
        assert!(!modelo_casa("Logitech G502 X LIGHTSPEED", "Logitech G502 X PLUS"));
    }

    #[test]
    fn seleccion_biblioteca_y_sin_imagen() {
        // Un modelo sin imagen libre en la biblioteca: SinImagen,
        // jamás la foto de otro.
        assert_eq!(seleccionar("Teclado Inventado 9000"), Fuente::SinImagen);
        assert_eq!(
            seleccionar("Teclado Inventado 9000").etiqueta(),
            "Sin imagen del modelo"
        );
        // Cada imagen de biblioteca casa consigo misma y cita licencia.
        for img in BIBLIOTECA {
            assert!(modelo_casa(img.modelo, img.modelo), "{}", img.modelo);
            assert!(!img.autor.is_empty() && img.fuente.starts_with("https://"));
            assert!(img.licencia.contains("CC"), "{}", img.modelo);
            assert!(image::load_from_memory(img.bytes).is_ok(), "{}", img.modelo);
        }
    }

    #[test]
    fn foto_propia_guardar_y_quitar() {
        let carpeta = std::env::temp_dir().join(format!("khaos-fotos-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&carpeta);
        std::fs::create_dir_all(&carpeta).unwrap();
        // PNG mínimo válido generado con la crate image.
        let origen = carpeta.join("origen.png");
        let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([10, 20, 30, 255]));
        img.save(&origen).unwrap();
        let destino = guardar_foto_propia_en(&carpeta, "Newskill Serike V2", &origen).unwrap();
        assert!(destino.is_file());
        assert_eq!(
            foto_propia_en(&carpeta, "Newskill Serike V2"),
            Some(destino.clone())
        );
        // Fichero que no es imagen: rechazado sin copiar.
        let malo = carpeta.join("malo.png");
        std::fs::write(&malo, b"no soy una imagen").unwrap();
        assert!(guardar_foto_propia_en(&carpeta, "Otro", &malo).is_err());
        assert!(foto_propia_en(&carpeta, "Otro").is_none());
        // Quitar devuelve a biblioteca/silueta.
        assert!(quitar_foto_propia_en(&carpeta, "Newskill Serike V2").unwrap());
        assert!(foto_propia_en(&carpeta, "Newskill Serike V2").is_none());
        assert!(!quitar_foto_propia_en(&carpeta, "Newskill Serike V2").unwrap());
        let _ = std::fs::remove_dir_all(&carpeta);
    }

    #[test]
    fn busqueda_en_linea_solo_commons() {
        let url = url_busqueda("Logitech G502 X PLUS");
        assert!(url.starts_with("https://commons.wikimedia.org/"));
        assert!(url.contains("Logitech+G502+X+PLUS"));
    }
}
