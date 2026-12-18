//! Nombre mostrado de cada dispositivo conectado (0.6.1).
//!
//! Regla pedida por David: en las tarjetas manda el nombre real del
//! dispositivo que se conecta, tal como lo reporta su vía
//! (libratbag, HeadsetControl, OpenRGB, Solaar, kernel o sysfs USB),
//! cruzado con la biblioteca cuando el modelo coincide. Marca y tipo
//! van como subtítulo. Nunca nombres inventados para hardware real:
//! si la vía no da nombre, «Dispositivo sin nombre (vía X)».

use crate::base_datos::{self, Catalogo};
use crate::universal::{Detectado, Tipo};

#[derive(Clone, Debug, PartialEq)]
pub struct NombreMostrado {
    /// Título principal: el nombre real del dispositivo conectado.
    pub titulo: String,
    /// Subtítulo: marca (si consta) · tipo · vía de detección.
    pub subtitulo: String,
}

/// Nombres que una vía da cuando no sabe qué es: no son un modelo.
fn es_generico(nombre: &str) -> bool {
    let n = nombre.trim().to_ascii_lowercase();
    n.is_empty()
        || matches!(
            n.as_str(),
            "unknown" | "desconocido" | "dispositivo usb" | "usb device"
                | "hid device" | "dispositivo hid" | "generic" | "genérico"
                | "generico" | "n/a" | "none" | "sin nombre"
        )
}

/// Nombre mostrado de un dispositivo detectado, cruzado con la
/// biblioteca: si el nombre real no trae la marca y el modelo consta
/// en la biblioteca, el título la completa («G502 X PLUS» →
/// «Logitech G502 X PLUS»). El nombre real nunca se sustituye por uno
/// inventado ni se recorta el que la vía reporta.
pub fn para_detectado(d: &Detectado, catalogo: &Catalogo) -> NombreMostrado {
    let entrada = base_datos::cruzar(catalogo, &d.nombre, &d.detalle);
    if es_generico(&d.nombre) {
        return NombreMostrado {
            titulo: format!("Dispositivo sin nombre (vía {})", d.via),
            subtitulo: format!("{} · vía {} · Sin lectura de nombre", d.tipo.label(), d.via),
        };
    }
    let real = d.nombre.trim().to_string();
    let titulo = match entrada {
        Some(e) if !real.to_ascii_lowercase().contains(&e.marca.to_ascii_lowercase()) => {
            format!("{} {}", e.marca, real)
        }
        _ => real,
    };
    let subtitulo = match entrada {
        Some(e) => format!("{} · {} · vía {}", e.marca, d.tipo.label(), d.via),
        None => format!("{} · vía {}", d.tipo.label(), d.via),
    };
    NombreMostrado { titulo, subtitulo }
}

/// Prioridad de vía al elegir qué nombre representa a un tipo: primero
/// las herramientas que controlan el dispositivo, luego el inventario.
fn prioridad_via(via: &str) -> u8 {
    match via {
        "libratbag" | "HeadsetControl" | "OpenRGB" | "Solaar" => 0,
        "Kernel (solo inventario)" => 1,
        _ => 2,
    }
}

/// El dispositivo conectado que representa a un tipo (ratón, teclado,
/// auriculares, placa/iluminación), con su nombre real. None si no
/// hay ninguno conectado de ese tipo: la tarjeta dirá «Sin lectura».
pub fn para_tipo<'a>(
    dispositivos: &'a [Detectado],
    catalogo: &Catalogo,
    tipo: Tipo,
) -> Option<(&'a Detectado, NombreMostrado)> {
    dispositivos
        .iter()
        .filter(|d| d.tipo == tipo)
        .min_by_key(|d| (prioridad_via(&d.via), es_generico(&d.nombre)))
        .map(|d| (d, para_detectado(d, catalogo)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detectado(nombre: &str, tipo: Tipo, via: &str) -> Detectado {
        Detectado {
            nombre: nombre.into(),
            tipo,
            via: via.into(),
            capacidades: Vec::new(),
            bateria: None,
            detalle: String::new(),
            id: String::new(),
            indice_openrgb: None,
            modos: Vec::new(),
            zonas: Vec::new(),
        }
    }

    #[test]
    fn nombre_real_manda_y_se_completa_con_la_marca() {
        let (catalogo, _) = base_datos::cargar();
        // La vía da el modelo sin marca: la biblioteca completa el título.
        let n = para_detectado(&detectado("G502 X PLUS", Tipo::Raton, "libratbag"), &catalogo);
        assert_eq!(n.titulo, "Logitech G502 X PLUS");
        assert!(n.subtitulo.contains("Logitech"));
        assert!(n.subtitulo.contains("Ratón"));
        // La vía ya da el nombre completo: se respeta tal cual.
        let n = para_detectado(
            &detectado("Logitech G733 LIGHTSPEED", Tipo::Auriculares, "HeadsetControl"),
            &catalogo,
        );
        assert_eq!(n.titulo, "Logitech G733 LIGHTSPEED");
        // Teclado y placa de David, con su nombre real.
        let n = para_detectado(
            &detectado("BY Tech Newskill Serike V2", Tipo::Teclado, "Kernel (solo inventario)"),
            &catalogo,
        );
        assert_eq!(n.titulo, "BY Tech Newskill Serike V2");
        let n = para_detectado(
            &detectado("Gigabyte B760 GAMING X DDR4", Tipo::Iluminacion, "OpenRGB"),
            &catalogo,
        );
        assert!(n.titulo.contains("B760 GAMING X DDR4"));
    }

    #[test]
    fn sin_nombre_no_se_inventa() {
        let (catalogo, _) = base_datos::cargar();
        for nombre in ["", "Unknown", "Dispositivo USB"] {
            let n = para_detectado(&detectado(nombre, Tipo::Otro, "USB (solo inventario)"), &catalogo);
            assert_eq!(n.titulo, "Dispositivo sin nombre (vía USB (solo inventario))");
            assert!(n.subtitulo.contains("Sin lectura"));
        }
        // Un modelo fuera de la biblioteca conserva su nombre real.
        let n = para_detectado(&detectado("Ratón Misterioso 9000", Tipo::Raton, "libratbag"), &catalogo);
        assert_eq!(n.titulo, "Ratón Misterioso 9000");
        assert_eq!(n.subtitulo, "Ratón · vía libratbag");
    }

    #[test]
    fn para_tipo_elige_la_via_que_controla() {
        let (catalogo, _) = base_datos::cargar();
        let dispositivos = vec![
            detectado("Logitech G502 X PLUS", Tipo::Raton, "Kernel (solo inventario)"),
            detectado("G502 X PLUS", Tipo::Raton, "libratbag"),
            detectado("Logitech G733", Tipo::Auriculares, "HeadsetControl"),
        ];
        let (d, n) = para_tipo(&dispositivos, &catalogo, Tipo::Raton).unwrap();
        assert_eq!(d.via, "libratbag");
        assert_eq!(n.titulo, "Logitech G502 X PLUS");
        assert!(para_tipo(&dispositivos, &catalogo, Tipo::Teclado).is_none());
    }
}
