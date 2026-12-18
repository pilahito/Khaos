//! Editor universal de dispositivos (0.4.0): cualquier dispositivo
//! detectado —auriculares, teclado, ratón, placa base o lo que sea—
//! abre su editor con todo lo que su vía Linux permita de verdad.
//!
//! Vías reales, sin codificar modelos:
//! - Colores y efectos: OpenRGB, por índice, solo modos que el propio
//!   dispositivo declara (`iluminacion::aplicar_indice`).
//! - Ratones libratbag: PPP y frecuencia por perfil
//!   (`ratbagctl profile N resolution M dpi set X <id>`,
//!   `ratbagctl profile N rate set <ms> <id>`), macros en botones con
//!   doble confirmación y lectura de memoria integrada (vías ya
//!   existentes en `macros_dispositivos` y `base_datos`).
//! - Auriculares HeadsetControl: retorno de micrófono y luces con
//!   `-d <vid:pid>` cuando el JSON lo da; batería si la informa.
//! - Teclados: macros por combinación de teclas desde Khaos; colores
//!   si OpenRGB los detecta. La memoria interna del teclado depende de
//!   su protocolo y se muestra como no disponible con el motivo.
//!
//! Lo que un dispositivo no soporte no se finge: cada control lleva
//! su estado y, si no está disponible, el motivo en claro.

use crate::base_datos::{Capacidad, Entrada};
use crate::universal::{Detectado, Tipo};
use std::{path::Path, process::{Command, Stdio}};

#[derive(Clone, Debug, PartialEq)]
pub struct ControlInfo {
    pub titulo: &'static str,
    pub disponible: bool,
    /// Por qué está o no está disponible, en claro.
    pub motivo: String,
}

fn control(titulo: &'static str, disponible: bool, motivo: impl Into<String>) -> ControlInfo {
    ControlInfo {
        titulo,
        disponible,
        motivo: motivo.into(),
    }
}

/// Lista de controles del editor para un dispositivo detectado,
/// cruzado con su entrada del catálogo si la hay.
pub fn controles_para(d: &Detectado, entrada: Option<&Entrada>) -> Vec<ControlInfo> {
    let mut controles = Vec::new();
    let es_openrgb = d.indice_openrgb.is_some();
    let es_ratbag = d.via == "libratbag" && !d.id.is_empty();
    let es_headset = d.via == "HeadsetControl";
    let en_catalogo = |c: Capacidad| entrada.and_then(|e| e.tiene(c));

    // Colores y efectos
    controles.push(if es_openrgb {
        control(
            "Colores y efectos RGB",
            true,
            format!(
                "Por OpenRGB, modos que declara: {}.",
                if d.modos.is_empty() {
                    "ninguno legible".into()
                } else {
                    d.modos.join(", ")
                }
            ),
        )
    } else if en_catalogo(Capacidad::Rgb) == Some(true) {
        control(
            "Colores y efectos RGB",
            false,
            "El catálogo dice que tiene RGB, pero OpenRGB no lo detecta en este equipo: «Sin verificar».",
        )
    } else {
        control(
            "Colores y efectos RGB",
            false,
            "OpenRGB no lo detecta; sin esa vía no hay control de luces en Linux para este dispositivo.",
        )
    });

    match d.tipo {
        Tipo::Raton => {
            controles.push(if es_ratbag {
                control("PPP (DPI) por perfil", true, "Por libratbag/ratbagctl, en la memoria del ratón.")
            } else {
                control("PPP (DPI) por perfil", false, "libratbag no lo detecta; sin esa vía Khaos no escribe PPP en este ratón.")
            });
            controles.push(if es_ratbag {
                control("Frecuencia de sondeo", true, "125/250/500/1000 Hz por libratbag, si el modelo la expone.")
            } else {
                control("Frecuencia de sondeo", false, "libratbag no lo detecta; «Sin verificar».")
            });
            controles.push(if es_ratbag {
                control("Macros en botones", true, "Teclas y pausas en botones onboard, con doble confirmación.")
            } else {
                control("Macros en botones", false, "Sin libratbag no se pueden grabar macros en los botones.")
            });
            controles.push(if es_ratbag {
                control("Memoria integrada (perfiles onboard)", true, "Lectura de perfiles con libratbag; el perfil viaja en el ratón.")
            } else if en_catalogo(Capacidad::MemoriaIntegrada) == Some(true) {
                control("Memoria integrada (perfiles onboard)", false, "El catálogo dice que la tiene, pero libratbag no lo detecta: «Sin verificar».")
            } else {
                control("Memoria integrada (perfiles onboard)", false, "No consta que este ratón tenga perfiles onboard accesibles en Linux.")
            });
        }
        Tipo::Teclado => {
            controles.push(control(
                "Macros por combinación de teclas",
                true,
                "Desde Khaos, con la línea bind de Hyprland generada.",
            ));
            controles.push(control(
                "Memoria interna del teclado",
                false,
                "Depende del protocolo de cada modelo y no hay vía abierta verificada: «Sin verificar».",
            ));
        }
        Tipo::Auriculares => {
            controles.push(if es_headset {
                control("Retorno de micrófono", true, "Por HeadsetControl, si el modelo lo acepta.")
            } else {
                control("Retorno de micrófono", false, "HeadsetControl no lo detecta.")
            });
            controles.push(if es_headset {
                control("Luces encender/apagar", true, "Por HeadsetControl; los efectos irían por OpenRGB si lo detecta.")
            } else {
                control("Luces encender/apagar", false, "HeadsetControl no lo detecta.")
            });
            controles.push(control(
                "Ecualizador (EQ)",
                false,
                "Sin vía abierta verificada en HeadsetControl para este modelo: no se finge.",
            ));
            controles.push(control(
                "Macros",
                false,
                "Los auriculares no tienen botones para macros; acciones rápidas desde Khaos.",
            ));
        }
        Tipo::Iluminacion => {
            controles.push(if d.zonas.is_empty() {
                control("Zonas RGB", false, "OpenRGB no declara zonas legibles para este controlador.")
            } else {
                control(
                    "Zonas RGB",
                    true,
                    format!("Zonas que declara: {}.", d.zonas.join(", ")),
                )
            });
        }
        Tipo::Otro => {
            controles.push(control(
                "Control directo",
                false,
                "Solo inventario: ninguna herramienta abierta lo controla todavía. Si OpenRGB, libratbag o HeadsetControl lo soportan en el futuro, aparecerá aquí.",
            ));
        }
    }

    // Batería
    controles.push(match d.bateria {
        Some(n) => control("Batería", true, format!("Lectura real: {n} %.")),
        None => control("Batería", false, "Sin lectura en este momento."),
    });
    controles
}

// ---------------------------------------------------------------------
// Acciones genéricas por vía
// ---------------------------------------------------------------------

fn ejecutar(programa: &str, args: &[&str], segundos: &str) -> Result<String, String> {
    if !Path::new(programa).is_file() {
        return Err(format!("Sin lectura: {programa} no está instalado."));
    }
    let salida = Command::new("/usr/bin/timeout")
        .args([segundos, programa])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|_| format!("No se pudo ejecutar {programa}."))?;
    if salida.status.code() == Some(124) {
        return Err(format!("{programa} no respondió a tiempo."));
    }
    if salida.stdout.len() > 256 * 1024 {
        return Err(format!("{programa} devolvió demasiada salida."));
    }
    if salida.status.success() {
        Ok(String::from_utf8_lossy(&salida.stdout).into_owned())
    } else {
        let detalle = String::from_utf8_lossy(&salida.stderr)
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("la herramienta no aceptó el ajuste")
            .chars()
            .filter(|c| !c.is_control())
            .take(180)
            .collect::<String>();
        Err(format!("No se aplicó: {detalle}"))
    }
}

fn id_ratbag_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// PPP de una etapa en un perfil, vía libratbag. Sintaxis de
/// ratbagctl: `profile N resolution M dpi set X <id>`.
pub fn enviar_dpi_ratbag(id: &str, perfil: u8, etapa: u8, dpi: u16) -> Result<String, String> {
    if !id_ratbag_valido(id) {
        return Err("Identificador de ratón no válido.".into());
    }
    if perfil > 15 || etapa > 15 {
        return Err("Perfil o etapa fuera de rango.".into());
    }
    if !(100..=25600).contains(&dpi) {
        return Err("PPP entre 100 y 25 600.".into());
    }
    let (p, e, v) = (perfil.to_string(), etapa.to_string(), dpi.to_string());
    ejecutar(
        "/usr/bin/ratbagctl",
        &["profile", &p, "resolution", &e, "dpi", "set", &v, id],
        "10s",
    )?;
    Ok(format!(
        "{dpi} PPP enviados al perfil {perfil}, etapa {etapa}, con libratbag. «Sin verificar» hasta comprobarlo en el ratón."
    ))
}

/// Frecuencia de sondeo de un perfil. ratbagctl espera milisegundos:
/// 1000 Hz = 1 ms, 500 = 2, 250 = 4, 125 = 8.
pub fn enviar_frecuencia_ratbag(id: &str, perfil: u8, hz: u16) -> Result<String, String> {
    if !id_ratbag_valido(id) {
        return Err("Identificador de ratón no válido.".into());
    }
    if perfil > 15 {
        return Err("Perfil fuera de rango.".into());
    }
    let ms = match hz {
        1000 => "1",
        500 => "2",
        250 => "4",
        125 => "8",
        _ => return Err("Frecuencia válida: 125, 250, 500 o 1000 Hz.".into()),
    };
    let p = perfil.to_string();
    ejecutar(
        "/usr/bin/ratbagctl",
        &["profile", &p, "rate", "set", ms, id],
        "10s",
    )?;
    Ok(format!(
        "{hz} Hz enviados al perfil {perfil} con libratbag. «Sin verificar» hasta comprobarlo en el ratón."
    ))
}

fn id_headset_valido(id: &str) -> bool {
    // «vid:pid» hexadecimal, o vacío (primer dispositivo).
    if id.is_empty() {
        return true;
    }
    match id.split_once(':') {
        Some((v, p)) => {
            v.len() == 4
                && p.len() == 4
                && v.bytes().all(|b| b.is_ascii_hexdigit())
                && p.bytes().all(|b| b.is_ascii_hexdigit())
        }
        None => false,
    }
}

/// Retorno de micrófono (0..=128) o luces, vía HeadsetControl genérico.
pub fn headset_ajuste(id: &str, sidetone: Option<u8>, luces: Option<bool>) -> Result<String, String> {
    if !id_headset_valido(id) {
        return Err("Identificador de auriculares no válido.".into());
    }
    let (flag, valor) = match (sidetone, luces) {
        (Some(n), None) if n <= 128 => ("-s", n.to_string()),
        (None, Some(b)) => ("-l", u8::from(b).to_string()),
        _ => return Err("Ajuste no válido.".into()),
    };
    let mut args: Vec<&str> = Vec::new();
    if !id.is_empty() {
        args.push("-d");
        args.push(id);
    }
    args.push(flag);
    args.push(&valor);
    args.push("-o");
    args.push("json");
    let salida = ejecutar("/usr/bin/headsetcontrol", &args, "8s")?;
    if salida.contains("\"success\"") {
        Ok("HeadsetControl confirmó el ajuste en los auriculares.".into())
    } else {
        Err("Los auriculares no aceptaron el ajuste o no están conectados.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detectado(tipo: Tipo, via: &str) -> Detectado {
        Detectado {
            nombre: "Prueba".into(),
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
    fn controles_segun_via_sin_fingir() {
        // Ratón libratbag + OpenRGB: casi todo disponible.
        let mut raton = detectado(Tipo::Raton, "libratbag");
        raton.id = "event3".into();
        raton.indice_openrgb = Some(0);
        raton.modos = vec!["Direct".into(), "Static".into()];
        let controles = controles_para(&raton, None);
        assert!(controles.iter().all(|c| c.disponible || c.titulo == "Batería"));
        assert!(controles.iter().any(|c| c.titulo.contains("Memoria integrada") && c.disponible));

        // Ratón solo inventario: nada de control fingido.
        let generico = detectado(Tipo::Raton, "Kernel (solo inventario)");
        let controles = controles_para(&generico, None);
        assert!(controles.iter().filter(|c| c.titulo != "Batería").all(|c| !c.disponible));

        // Auriculares: EQ y macros no disponibles con motivo.
        let cascos = detectado(Tipo::Auriculares, "HeadsetControl");
        let controles = controles_para(&cascos, None);
        let eq = controles.iter().find(|c| c.titulo.contains("Ecualizador")).unwrap();
        assert!(!eq.disponible && !eq.motivo.is_empty());
        assert!(controles.iter().any(|c| c.titulo == "Retorno de micrófono" && c.disponible));

        // Teclado: macros por combinación sí, memoria interna no.
        let teclado = detectado(Tipo::Teclado, "Kernel (solo inventario)");
        let controles = controles_para(&teclado, None);
        assert!(controles.iter().any(|c| c.titulo.contains("combinación") && c.disponible));
        assert!(controles.iter().any(|c| c.titulo.contains("Memoria interna") && !c.disponible));
    }

    #[test]
    fn validaciones_de_acciones() {
        assert!(enviar_dpi_ratbag("id con espacios", 0, 0, 800).is_err());
        assert!(enviar_dpi_ratbag("event3", 0, 0, 50).is_err());
        assert!(enviar_frecuencia_ratbag("event3", 0, 333).is_err());
        assert!(headset_ajuste("no-valido", Some(10), None).is_err());
        assert!(headset_ajuste("046d:0afe", Some(129), None).is_err());
        assert!(headset_ajuste("", None, None).is_err());
    }
}
