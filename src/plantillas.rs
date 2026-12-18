//! Plantillas de macros fáciles por temática (0.6.0): listas para
//! usar, ver en la línea de tiempo y editar. Las que emiten teclas
//! o clics solo se ejecutan con confirmación expresa y por la vía
//! real disponible (ydotool); sin vía, «Sin verificar».
use crate::macro_pad::{Action, Macro, Step};

pub struct Plantilla {
    pub tematica: &'static str,
    pub nombre: &'static str,
    pub descripcion: &'static str,
    pub pasos: &'static [Paso],
}
#[derive(Clone, Copy)]
pub enum Paso {
    Tecla(&'static str),
    Espera(u32),
    Accion(Action),
    Comando(&'static str),
    Raton(u8, u8, bool),
}
impl Plantilla {
    pub fn a_macro(&self) -> Macro {
        Macro {
            name: self.nombre.to_string(),
            actions: self.pasos.iter().map(|p| match p {
                Paso::Tecla(t) => Step::Tecla(t.to_string()),
                Paso::Espera(ms) => Step::Espera(*ms),
                Paso::Accion(a) => Step::Integrada(*a),
                Paso::Comando(c) => Step::Comando(c.to_string()),
                Paso::Raton(x, y, clic) => Step::Raton { x: *x, y: *y, clic: *clic },
            }).collect(),
        }
    }
    pub fn emite_entrada(&self) -> bool {
        self.pasos.iter().any(|p| matches!(p, Paso::Tecla(_) | Paso::Raton(..)))
    }
}
use Paso::{Accion, Comando, Espera, Raton, Tecla};

pub const TEMATICAS: [&str; 10] = [
    "Gaming FPS", "MOBA", "MMO", "Oficina", "Edición de vídeo",
    "Streaming", "Navegador", "Multimedia", "Sistema", "Accesibilidad",
];

pub const PLANTILLAS: &[Plantilla] = &[
    // Gaming FPS
    Plantilla { tematica: "Gaming FPS", nombre: "Combo FPS", descripcion: "Recargar, cambiar de arma y disparar: R, pausa, Q, pausa, clic.", pasos: &[Tecla("R"), Espera(45), Tecla("Q"), Espera(60), Raton(50, 50, true)] },
    Plantilla { tematica: "Gaming FPS", nombre: "Cambio rápido de arma", descripcion: "Q dos veces con pausa corta, el clásico cambio rápido.", pasos: &[Tecla("Q"), Espera(90), Tecla("Q")] },
    Plantilla { tematica: "Gaming FPS", nombre: "Construir y cubrirse", descripcion: "Pared, rampa y agacharse (ajusta las teclas a tu juego).", pasos: &[Tecla("F"), Espera(120), Tecla("G"), Espera(120), Tecla("Ctrl")] },
    Plantilla { tematica: "Gaming FPS", nombre: "Agacharse y asomarse", descripcion: "Ctrl, pausa, Q para asomarte por la esquina.", pasos: &[Tecla("Ctrl"), Espera(150), Tecla("Q")] },
    Plantilla { tematica: "Gaming FPS", nombre: "Saltar y recargar", descripcion: "Espacio y R al caer.", pasos: &[Tecla("Space"), Espera(420), Tecla("R")] },
    // MOBA
    Plantilla { tematica: "MOBA", nombre: "Combo de habilidades", descripcion: "Q, W, E y definitiva R en cadena.", pasos: &[Tecla("Q"), Espera(160), Tecla("W"), Espera(160), Tecla("E"), Espera(200), Tecla("R")] },
    Plantilla { tematica: "MOBA", nombre: "Volver a base y comprar", descripcion: "B para volver y clic en la tienda (ajusta el punto).", pasos: &[Tecla("B"), Espera(800), Raton(85, 88, true)] },
    Plantilla { tematica: "MOBA", nombre: "Ping en el mapa", descripcion: "Alt+clic en la esquina del minimapa.", pasos: &[Tecla("Alt"), Raton(92, 82, true)] },
    // MMO
    Plantilla { tematica: "MMO", nombre: "Rotación de daño", descripcion: "1, 2, 3 y 4 con pausas de reutilización.", pasos: &[Tecla("1"), Espera(350), Tecla("2"), Espera(350), Tecla("3"), Espera(350), Tecla("4")] },
    Plantilla { tematica: "MMO", nombre: "Curación urgente", descripcion: "F1 para seleccionarte y tecla de cura.", pasos: &[Tecla("F1"), Espera(120), Tecla("5")] },
    Plantilla { tematica: "MMO", nombre: "Montura y mapa", descripcion: "Montura con H y mapa con M.", pasos: &[Tecla("H"), Espera(600), Tecla("M")] },
    // Oficina
    Plantilla { tematica: "Oficina", nombre: "Copiar y pegar", descripcion: "Ctrl+C, pausa y Ctrl+V.", pasos: &[Tecla("Ctrl+C"), Espera(120), Tecla("Ctrl+V")] },
    Plantilla { tematica: "Oficina", nombre: "Guardar y buscar", descripcion: "Ctrl+S y Ctrl+F.", pasos: &[Tecla("Ctrl+S"), Espera(200), Tecla("Ctrl+F")] },
    Plantilla { tematica: "Oficina", nombre: "Seleccionar todo y copiar", descripcion: "Ctrl+A y Ctrl+C.", pasos: &[Tecla("Ctrl+A"), Espera(100), Tecla("Ctrl+C")] },
    Plantilla { tematica: "Oficina", nombre: "Deshacer y rehacer", descripcion: "Ctrl+Z y Ctrl+Y.", pasos: &[Tecla("Ctrl+Z"), Espera(150), Tecla("Ctrl+Y")] },
    Plantilla { tematica: "Oficina", nombre: "Abrir archivos y terminal", descripcion: "Archivos de TitanOS y CloudTerm.", pasos: &[Accion(Action::Files), Espera(400), Accion(Action::CloudTerm)] },
    // Edición de vídeo
    Plantilla { tematica: "Edición de vídeo", nombre: "Cortar en el cursor", descripcion: "C para cortar y Supr para borrar el trozo.", pasos: &[Tecla("C"), Espera(150), Tecla("Delete")] },
    Plantilla { tematica: "Edición de vídeo", nombre: "Marcar entrada y salida", descripcion: "I y O para el rango de exportación.", pasos: &[Tecla("I"), Espera(200), Tecla("O")] },
    Plantilla { tematica: "Edición de vídeo", nombre: "Reproducir y pantalla completa", descripcion: "Espacio y F.", pasos: &[Tecla("Space"), Espera(200), Tecla("F")] },
    // Streaming
    Plantilla { tematica: "Streaming", nombre: "Escena juego", descripcion: "Ctrl+Alt+1 (configura el atajo en OBS).", pasos: &[Tecla("Ctrl+Alt+1")] },
    Plantilla { tematica: "Streaming", nombre: "Escena cámara", descripcion: "Ctrl+Alt+2 (configura el atajo en OBS).", pasos: &[Tecla("Ctrl+Alt+2")] },
    Plantilla { tematica: "Streaming", nombre: "Silenciar micrófono", descripcion: "Silencia o activa la salida de audio.", pasos: &[Accion(Action::Mute)] },
    Plantilla { tematica: "Streaming", nombre: "Pausa de directo", descripcion: "Escena de pausa y micrófono en silencio.", pasos: &[Tecla("Ctrl+Alt+3"), Espera(250), Accion(Action::Mute)] },
    // Navegador
    Plantilla { tematica: "Navegador", nombre: "Pestaña nueva y buscar", descripcion: "Ctrl+T y Ctrl+L para escribir la dirección.", pasos: &[Tecla("Ctrl+T"), Espera(250), Tecla("Ctrl+L")] },
    Plantilla { tematica: "Navegador", nombre: "Cerrar y reabrir pestaña", descripcion: "Ctrl+W y Ctrl+Shift+T.", pasos: &[Tecla("Ctrl+W"), Espera(300), Tecla("Ctrl+Shift+T")] },
    Plantilla { tematica: "Navegador", nombre: "Recargar sin caché", descripcion: "Ctrl+Shift+R.", pasos: &[Tecla("Ctrl+Shift+R")] },
    // Multimedia
    Plantilla { tematica: "Multimedia", nombre: "Pausa y volumen", descripcion: "Pausa la música y sube el volumen.", pasos: &[Accion(Action::Pause), Espera(200), Accion(Action::Louder)] },
    Plantilla { tematica: "Multimedia", nombre: "Modo cine", descripcion: "Pausa, volumen y silencio alternado.", pasos: &[Accion(Action::Pause), Espera(250), Accion(Action::Louder), Espera(150), Accion(Action::Louder)] },
    // Sistema
    Plantilla { tematica: "Sistema", nombre: "Captura de pantalla", descripcion: "grim guarda la captura en Imágenes (si está instalado).", pasos: &[Comando("grim")] },
    Plantilla { tematica: "Sistema", nombre: "Bloquear pantalla", descripcion: "hyprlock bloquea la sesión.", pasos: &[Comando("hyprlock")] },
    Plantilla { tematica: "Sistema", nombre: "Terminal rápida", descripcion: "Abre CloudTerm.", pasos: &[Accion(Action::CloudTerm)] },
    // Accesibilidad
    Plantilla { tematica: "Accesibilidad", nombre: "Clic aquí y clic allí", descripcion: "Repite el clic en dos sitios: 25 % y 75 % de la pantalla. Ajusta los puntos en el selector visual.", pasos: &[Raton(25, 50, true), Espera(400), Raton(75, 50, true)] },
    Plantilla { tematica: "Accesibilidad", nombre: "Doble clic en el centro", descripcion: "Dos clics seguidos en el centro de la pantalla.", pasos: &[Raton(50, 50, true), Espera(160), Raton(50, 50, true)] },
    Plantilla { tematica: "Accesibilidad", nombre: "Zoom de pantalla", descripcion: "Super y + para acercar (según tu compositor).", pasos: &[Tecla("Super"), Espera(150), Tecla("Super")] },
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plantillas_validas_y_por_tematica() {
        assert!(PLANTILLAS.len() >= 30);
        for tematica in TEMATICAS {
            assert!(PLANTILLAS.iter().any(|p| p.tematica == tematica), "{tematica}");
        }
        for p in PLANTILLAS {
            let m = p.a_macro();
            assert!(!m.actions.is_empty() && m.actions.len() <= crate::macro_pad::MAX_STEPS);
            // Round-trip por el JSON guardado de macros.
            let json = crate::macro_pad::codificar(&[m.clone()]);
            assert_eq!(crate::macro_pad::decodificar(&json).unwrap()[0].actions, m.actions);
        }
    }
}
