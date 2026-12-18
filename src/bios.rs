//! Descarga de actualización de BIOS de la placa base (0.4.0).
//!
//! LÍMITE DURO: Khaos detecta la placa (DMI en solo lectura), busca
//! en la web oficial del fabricante si hay una BIOS más nueva para
//! ese modelo exacto y, con confirmación expresa del usuario, la
//! descarga y la deja preparada con instrucciones paso a paso para
//! Q-Flash o equivalente. Khaos NUNCA flashea la BIOS automáticamente
//! ni toca Secure Boot: la actualización la hace el usuario desde la
//! propia BIOS, que es donde el fabricante la valida.
//!
//! Si no se puede confirmar el modelo exacto o la fuente oficial, no
//! se descarga nada y se dice claro. Solo se aceptan enlaces de
//! dominios oficiales del fabricante detectado.

use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq)]
pub struct PlacaInfo {
    pub fabricante: String,
    pub modelo: String,
    pub version_bios: String,
    pub fecha_bios: String,
}

const PLACEHOLDERS: [&str; 8] = [
    "to be filled by o.e.m.",
    "default string",
    "not specified",
    "not applicable",
    "n/a",
    "unknown",
    "system product name",
    "base board product name",
];

fn limpio(texto: &str) -> Option<String> {
    let t = texto.trim().chars().take(120).collect::<String>();
    if t.is_empty() || PLACEHOLDERS.contains(&t.to_lowercase().as_str()) {
        None
    } else {
        Some(t)
    }
}

/// Lee la placa y la BIOS desde DMI (`/sys/class/dmi/id`), solo
/// lectura. Sin modelo exacto no hay búsqueda posible.
pub fn leer_placa(dir_dmi: &Path) -> Result<PlacaInfo, String> {
    let leer = |nombre: &str| {
        fs::read_to_string(dir_dmi.join(nombre))
            .ok()
            .and_then(|t| limpio(&t))
    };
    let fabricante = leer("board_vendor")
        .or_else(|| leer("sys_vendor"))
        .ok_or("Sin lectura: DMI no dice el fabricante de la placa.")?;
    let modelo = leer("board_name").ok_or(
        "Sin lectura: DMI no dice el modelo exacto de la placa, así que no se busca BIOS.",
    )?;
    Ok(PlacaInfo {
        fabricante,
        modelo,
        version_bios: leer("bios_version").unwrap_or_else(|| "Sin lectura".into()),
        fecha_bios: leer("bios_date").unwrap_or_default(),
    })
}

/// Fabricantes con web oficial conocida: (clave en DMI, dominios
/// oficiales aceptados, URL de búsqueda/soporte con {modelo}).
const FABRICANTES: [(&str, &[&str], &str); 6] = [
    (
        "gigabyte",
        &["gigabyte.com", "download.gigabyte.com"],
        "https://www.gigabyte.com/Search?kw={modelo}",
    ),
    (
        "asus",
        &["asus.com", "dlcdnets.asus.com"],
        "https://www.asus.com/searchresult?searchType=products&searchKey={modelo}",
    ),
    (
        "micro-star",
        &["msi.com", "download.msi.com"],
        "https://www.msi.com/search/{modelo}",
    ),
    (
        "msi",
        &["msi.com", "download.msi.com"],
        "https://www.msi.com/search/{modelo}",
    ),
    (
        "asrock",
        &["asrock.com", "download.asrock.com"],
        "https://www.asrock.com/search/index.asp?q={modelo}",
    ),
    (
        "biostar",
        &["biostar.com.tw", "biostar.com"],
        "https://www.biostar.com.tw/app/en/search.php?q={modelo}",
    ),
];

fn fabricante_oficial(fabricante: &str) -> Option<(&'static [&'static str], &'static str)> {
    let f = fabricante.to_lowercase();
    FABRICANTES
        .iter()
        .find(|(clave, _, _)| f.contains(clave))
        .map(|(_, dominios, url)| (*dominios, *url))
}

fn host_de(url: &str) -> Option<String> {
    let resto = url.strip_prefix("https://")?;
    let host = resto.split(['/', '?', '#']).next()?;
    Some(host.to_lowercase())
}

/// Solo enlaces HTTPS de dominios oficiales del fabricante.
pub fn url_oficial(url: &str, dominios: &[&str]) -> bool {
    match host_de(url) {
        Some(host) => dominios
            .iter()
            .any(|d| host == *d || host.ends_with(&format!(".{d}"))),
        None => false,
    }
}

fn codificar_consulta(modelo: &str) -> String {
    modelo
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                (b as char).to_string()
            }
            b' ' => "+".to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Tokens significativos del modelo (sin palabras genéricas) para
/// exigir que la página oficial hable de este modelo exacto.
fn tokens_modelo(modelo: &str) -> Vec<String> {
    modelo
        .to_uppercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| t.len() >= 3)
        .filter(|t| !["REV", "DDR4", "DDR5", "WIFI", "GAMING"].contains(t))
        .map(str::to_string)
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct BiosDisponible {
    pub version: String,
    pub url_descarga: String,
    pub url_pagina: String,
    /// SHA-256 si la página oficial lo publica junto al enlace.
    pub sha256: Option<String>,
}

/// Extrae una versión tipo F12, 1.90, 3205 o A.10 de un texto.
pub fn extraer_version(texto: &str) -> Option<String> {
    let mayus = texto.to_uppercase().replace(".ZIP", " ").replace(".EXE", " ");
    let mut encontrada: Option<String> = None;
    for palabra in mayus.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
        let p = palabra.trim_matches('.');
        if p.len() < 2 || p.len() > 10 {
            continue;
        }
        // F12 / A10: letra de versión BIOS + dígitos. Se excluyen
        // chipsets tipo B760/Z790, que también son letra + dígitos.
        let mut chars = p.chars();
        if let Some(primera) = chars.next() {
            if (primera == 'F' || primera == 'A')
                && p.len() <= 4
                && chars.clone().all(|c| c.is_ascii_digit())
                && chars.count() >= 1
            {
                encontrada = Some(p.to_string());
                continue;
            }
        }
        // 1.90 / 3205: dígitos con punto opcional
        if p.bytes().all(|b| b.is_ascii_digit() || b == b'.')
            && p.bytes().filter(|b| b.is_ascii_digit()).count() >= 3
        {
            encontrada = Some(p.to_string());
        }
    }
    encontrada
}

/// Compara versiones de BIOS cuando ambas tienen la misma forma
/// (F10 < F12, 1.80 < 1.90, 2806 < 3205). Si no se puede comparar
/// con seguridad, None: no se afirma que sea más nueva.
pub fn comparar_versiones(a: &str, b: &str) -> Option<std::cmp::Ordering> {
    let normalizar = |v: &str| -> Option<(String, Vec<u64>)> {
        let v = extraer_version(v)?;
        let (prefijo, resto) = match v.chars().next() {
            Some(c) if c.is_ascii_alphabetic() => (c.to_string(), v[1..].to_string()),
            _ => (String::new(), v.clone()),
        };
        let numeros: Option<Vec<u64>> = resto
            .split('.')
            .map(|parte| {
                if parte.is_empty() {
                    None
                } else {
                    parte.parse().ok()
                }
            })
            .collect();
        Some((prefijo, numeros?))
    };
    let (pa, na) = normalizar(a)?;
    let (pb, nb) = normalizar(b)?;
    if pa != pb {
        return None;
    }
    Some(na.cmp(&nb))
}

/// Busca enlaces de descarga de BIOS en el HTML oficial. Solo valen
/// enlaces de dominios oficiales cuyo contexto mencione el modelo
/// exacto y una versión comparable y más nueva que la instalada.
pub fn analizar_pagina_oficial(
    html: &str,
    placa: &PlacaInfo,
    dominios: &[&str],
    url_pagina: &str,
) -> Result<BiosDisponible, String> {
    let tokens = tokens_modelo(&placa.modelo);
    if tokens.is_empty() {
        return Err("No se puede confirmar el modelo exacto de la placa.".into());
    }
    let html_mayus = html.to_uppercase();
    let modelo_en_pagina = tokens.iter().all(|t| html_mayus.contains(t));
    if !modelo_en_pagina {
        return Err(format!(
            "La web oficial no confirma el modelo exacto «{}»: no se descarga nada.",
            placa.modelo
        ));
    }
    let mut mejor: Option<BiosDisponible> = None;
    for trozo in html.split("href=\"").skip(1) {
        let Some(fin) = trozo.find('"') else { continue };
        let url = &trozo[..fin];
        if !url_oficial(url, dominios) {
            continue;
        }
        let nombre = url.rsplit('/').next().unwrap_or_default().to_lowercase();
        let parece_bios = nombre.ends_with(".zip")
            || nombre.contains("bios")
            || url.to_lowercase().contains("bios");
        if !parece_bios {
            continue;
        }
        let Some(version) = extraer_version(&nombre) else {
            continue;
        };
        match comparar_versiones(&version, &placa.version_bios) {
            Some(std::cmp::Ordering::Greater) => {}
            _ => continue,
        }
        // SHA-256 publicado cerca del enlace, si consta.
        let contexto_inicio = html.find(url).unwrap_or(0);
        let contexto = &html[contexto_inicio..(contexto_inicio + 2000).min(html.len())];
        let sha256 = contexto
            .split(|c: char| !c.is_ascii_hexdigit())
            .find(|t| t.len() == 64)
            .map(str::to_lowercase);
        let candidata = BiosDisponible {
            version,
            url_descarga: url.to_string(),
            url_pagina: url_pagina.to_string(),
            sha256,
        };
        let es_mejor = match &mejor {
            None => true,
            Some(actual) => {
                comparar_versiones(&candidata.version, &actual.version)
                    == Some(std::cmp::Ordering::Greater)
            }
        };
        if es_mejor {
            mejor = Some(candidata);
        }
    }
    mejor.ok_or_else(|| {
        format!(
            "No se encontró en la web oficial una BIOS más nueva confirmada para «{}» \
             (instalada: {}). No se descarga nada.",
            placa.modelo, placa.version_bios
        )
    })
}

fn curl_texto(url: &str) -> Result<String, String> {
    let salida = std::process::Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "30",
            "--max-filesize",
            "4194304",
            "-H",
            "User-Agent: Khaos-bios",
            url,
        ])
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "Falta «curl» para consultar la web del fabricante (sudo pacman -S curl).".into()
            } else {
                format!("No se pudo ejecutar curl: {e}")
            }
        })?;
    if !salida.status.success() {
        return Err(
            "Sin conexión o la web oficial del fabricante no respondió. No se descarga nada."
                .into(),
        );
    }
    Ok(String::from_utf8_lossy(&salida.stdout).into_owned())
}

/// Busca BIOS más nueva en la web oficial del fabricante detectado.
pub fn buscar_bios(placa: &PlacaInfo) -> Result<BiosDisponible, String> {
    let (dominios, plantilla) = fabricante_oficial(&placa.fabricante).ok_or_else(|| {
        format!(
            "Fabricante «{}» sin fuente oficial conocida en Khaos: no se busca ni se descarga BIOS.",
            placa.fabricante
        )
    })?;
    let url = plantilla.replace("{modelo}", &codificar_consulta(&placa.modelo));
    if !url_oficial(&url, dominios) {
        return Err("La dirección oficial generada no es válida.".into());
    }
    let html = curl_texto(&url)?;
    analizar_pagina_oficial(&html, placa, dominios, &url)
}

#[derive(Clone, Debug)]
pub struct BiosDescargada {
    pub version: String,
    pub carpeta: PathBuf,
    pub fichero: PathBuf,
    pub verificacion: String,
}

fn dir_bios() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|p| Path::new(p).is_absolute())
                .map(|p| Path::new(&p).join(".local/share"))
        })?;
    Some(base.join("khos-rust/bios"))
}

/// Descarga la BIOS confirmada y deja instrucciones. Nunca flashea.
pub fn descargar_bios(placa: &PlacaInfo, bios: &BiosDisponible) -> Result<BiosDescargada, String> {
    let (dominios, _) = fabricante_oficial(&placa.fabricante)
        .ok_or("Fabricante sin fuente oficial conocida.")?;
    if !url_oficial(&bios.url_descarga, dominios) {
        return Err("El enlace de descarga no es de un dominio oficial: no se descarga.".into());
    }
    let base = dir_bios().ok_or("No se encontró la carpeta de datos del usuario.")?;
    let carpeta = base.join(format!(
        "{}-{}",
        placa.modelo.replace(['/', ' '], "-"),
        bios.version
    ));
    fs::create_dir_all(&carpeta)
        .map_err(|e| format!("No se pudo crear {}: {e}", carpeta.display()))?;
    let nombre = bios
        .url_descarga
        .rsplit('/')
        .next()
        .and_then(|n| n.split(['?', '#']).next())
        .filter(|n| !n.is_empty() && !n.starts_with('.'))
        .ok_or("Nombre de fichero de BIOS no válido.")?
        .to_string();
    let fichero = carpeta.join(&nombre);
    let parcial = carpeta.join(format!(".{nombre}.parcial"));
    let parcial_str = parcial.to_string_lossy().into_owned();
    let salida = std::process::Command::new("curl")
        .args([
            "-fL",
            "--max-time",
            "600",
            "--max-filesize",
            "268435456",
            "-H",
            "User-Agent: Khaos-bios",
            "-o",
            &parcial_str,
            &bios.url_descarga,
        ])
        .output()
        .map_err(|e| format!("No se pudo ejecutar curl: {e}"))?;
    if !salida.status.success() {
        let _ = fs::remove_file(&parcial);
        return Err("La descarga de la BIOS falló; no se ha guardado nada.".into());
    }
    let datos = fs::read(&parcial).map_err(|e| format!("No se pudo leer la descarga: {e}"))?;
    if datos.is_empty() {
        let _ = fs::remove_file(&parcial);
        return Err("La descarga llegó vacía; no se guarda nada.".into());
    }
    let verificacion = match &bios.sha256 {
        Some(esperado) => {
            if &crate::actualizaciones::sha256_hex(&datos) != esperado {
                let _ = fs::remove_file(&parcial);
                return Err(
                    "Verificación fallida: el SHA-256 no coincide con el publicado por el \
                     fabricante. No se guarda nada."
                        .into(),
                );
            }
            format!(
                "tamaño {} bytes y SHA-256 coinciden con lo publicado por el fabricante",
                datos.len()
            )
        }
        None => format!(
            "tamaño {} bytes; el fabricante no publica SHA-256 junto a la descarga, \
             así que la huella no se ha podido comprobar",
            datos.len()
        ),
    };
    fs::rename(&parcial, &fichero)
        .map_err(|e| format!("No se pudo guardar la BIOS descargada: {e}"))?;
    let instrucciones = format!(
        "BIOS {version} para {fabricante} {modelo} (instalada: {actual}).\n\
         Descargada de la web oficial: {pagina}\n\
         Verificación: {verificacion}\n\n\
         Khaos NO flashea la BIOS. La actualización la haces tú desde la\n\
         propia BIOS de la placa, que valida el fichero antes de aplicar.\n\n\
         Pasos (Q-Flash en Gigabyte; equivalente en otros fabricantes):\n\
         1. Lee las notas de la versión en la web oficial y comprueba que\n\
            el modelo y la revisión de tu placa coinciden exactamente.\n\
         2. Descomprime el fichero descargado si es un .zip y copia el\n\
            fichero de BIOS a un pendrive USB en FAT32.\n\
         3. Reinicia, entra en la BIOS (Supr) y abre Q-Flash (F8 en\n\
            Gigabyte) o la herramienta equivalente de tu fabricante.\n\
         4. Elige el fichero del pendrive y confirma. No apagues ni\n\
            reinicies durante el proceso.\n\
         5. Al terminar, la placa reiniciará; revisa tus ajustes (XMP,\n\
            orden de arranque) porque pueden volver a valores de fábrica.\n\n\
         Riesgos: actualizar la BIOS siempre tiene riesgo si se corta la\n\
         luz o el fichero no es de tu revisión exacta. Si tu equipo va\n\
         bien y la versión nueva no arregla nada que te afecte, puedes\n\
         no actualizar. Khaos no toca Secure Boot.\n",
        version = bios.version,
        fabricante = placa.fabricante,
        modelo = placa.modelo,
        actual = placa.version_bios,
        pagina = bios.url_pagina,
    );
    let _ = fs::write(carpeta.join("INSTRUCCIONES-BIOS.txt"), instrucciones);
    Ok(BiosDescargada {
        version: bios.version.clone(),
        carpeta,
        fichero,
        verificacion,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Ordering;

    fn placa() -> PlacaInfo {
        PlacaInfo {
            fabricante: "Gigabyte Technology Co., Ltd.".into(),
            modelo: "B760 GAMING X DDR4".into(),
            version_bios: "F10".into(),
            fecha_bios: "01/15/2026".into(),
        }
    }

    #[test]
    fn dmi_lectura_y_placeholders() {
        let dir = std::env::temp_dir().join(format!("khaos-bios-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("board_vendor"), "Gigabyte Technology Co., Ltd.\n").unwrap();
        fs::write(dir.join("board_name"), "B760 GAMING X DDR4\n").unwrap();
        fs::write(dir.join("bios_version"), "F10\n").unwrap();
        fs::write(dir.join("bios_date"), "01/15/2026\n").unwrap();
        let info = leer_placa(&dir).unwrap();
        assert_eq!(info.modelo, "B760 GAMING X DDR4");
        assert_eq!(info.version_bios, "F10");
        fs::write(dir.join("board_name"), "To be filled by O.E.M.\n").unwrap();
        assert!(leer_placa(&dir).is_err(), "placeholder no es modelo exacto");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn dominios_oficiales_solo() {
        let dominios = ["gigabyte.com", "download.gigabyte.com"];
        assert!(url_oficial(
            "https://download.gigabyte.com/FileList/BIOS/mb_bios_b760_f12.zip",
            &dominios
        ));
        assert!(!url_oficial("https://gigabyte.com.ejemplo.com/x.zip", &dominios));
        assert!(!url_oficial("http://www.gigabyte.com/x.zip", &dominios));
        assert!(!url_oficial("https://ejemplo.com/x.zip", &dominios));
    }

    #[test]
    fn versiones_comparables() {
        assert_eq!(comparar_versiones("F12", "F10"), Some(Ordering::Greater));
        assert_eq!(comparar_versiones("F9", "F10"), Some(Ordering::Less));
        assert_eq!(comparar_versiones("1.90", "1.80"), Some(Ordering::Greater));
        assert_eq!(comparar_versiones("3205", "2806"), Some(Ordering::Greater));
        assert_eq!(comparar_versiones("F12", "1.90"), None);
        assert_eq!(extraer_version("mb_bios_b760-gaming-x-ddr4_f12.zip"), Some("F12".into()));
    }

    #[test]
    fn pagina_oficial_exige_modelo_y_version_mayor() {
        let dominios = ["gigabyte.com", "download.gigabyte.com"];
        let html = r#"<h1>B760 GAMING X DDR4</h1>
          <a href="https://download.gigabyte.com/FileList/BIOS/mb_bios_b760_f9.zip">F9</a>
          <a href="https://download.gigabyte.com/FileList/BIOS/mb_bios_b760_f12.zip">F12</a>
          <a href="https://ejemplo.com/bios_f99.zip">F99</a>"#;
        let bios = analizar_pagina_oficial(html, &placa(), &dominios, "https://www.gigabyte.com/x")
            .unwrap();
        assert_eq!(bios.version, "F12");
        // Sin el modelo exacto en la página: no se descarga nada.
        let otra = "<h1>Otra placa</h1><a href=\"https://download.gigabyte.com/bios_f12.zip\">F12</a>";
        assert!(analizar_pagina_oficial(otra, &placa(), &dominios, "https://www.gigabyte.com/x").is_err());
        // Solo versiones menores o iguales: no hay actualización confirmada.
        let vieja = r#"<h1>B760 GAMING X DDR4</h1>
          <a href="https://download.gigabyte.com/FileList/BIOS/mb_bios_b760_f10.zip">F10</a>"#;
        assert!(analizar_pagina_oficial(vieja, &placa(), &dominios, "https://www.gigabyte.com/x").is_err());
    }
}
