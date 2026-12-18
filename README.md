# Khaos 0.3.0 — Panel universal de dispositivos para Linux

Panel nativo en Rust (eframe/egui) para controlar periféricos gaming y
luces RGB en Linux: ratones, teclados, auriculares y placas base, sea
de la marca que sea. Sin cuentas, sin telemetría y sin depender del
programa del fabricante (que en muchos casos, como G HUB, no tiene
versión para Linux).

Aspecto gaming premium con identidad propia de Khaos (grafito, azul
acero y turquesa neón, con violeta de segundo acento). No replica
marcas, logos ni diseños de ningún fabricante; los nombres de marca
solo aparecen cuando son el nombre de un dispositivo detectado. El
icono de Khaos es el del proyecto, sin cambios.

## Qué hace

- **Detección universal**: busca dispositivos con OpenRGB (luces),
  libratbag/ratbagctl (ratones), HeadsetControl (auriculares), Solaar
  y el inventario del kernel/USB en solo lectura. Cada dispositivo
  aparece con lo que la herramienta que lo detecta declara de verdad.
- **Base de datos de dispositivos** (`datos/dispositivos.json`, 30
  modelos de las marcas principales): nombre, tipo, VID:PID cuando
  consta públicamente, vías de control en Linux, capacidades (PPP,
  frecuencia, macros, memoria integrada, RGB, batería) y límites.
  Lo que no consta va marcado «Sin verificar» en el propio dato.
  Buscable en la interfaz antes de comprar o conectar, y actualizable
  sin recompilar dejando una copia en
  `~/.config/khos-rust/dispositivos.json`.
- **Memoria integrada (perfiles onboard)**: en ratones como el G502
  HERO el perfil viaja dentro del ratón. Khaos lee los perfiles
  onboard con libratbag y escribe macros en botones onboard solo con
  doble confirmación. La vía HID++ 0x8100 queda «Sin verificar».
- **Iluminación**: efectos (fijo, respiración, ola/arcoíris, reactivo,
  apagado) por dispositivo o sincronizados, perfiles guardados y
  apagado al cerrar si lo activas.
- **Macros**: en botones del ratón (libratbag, doble confirmación),
  por combinación de teclas para el teclado (con la línea `bind` de
  Hyprland generada) y editor local seguro que nunca emite entrada
  real a otras ventanas.
- **Batería con voz**: aviso con el porcentaje real, umbrales,
  volumen e histéresis; voz espeak-ng en el idioma elegido.
- **Personalización**: paleta de acentos + color libre, modo
  oscuro/claro, densidad de la interfaz y variantes de color del
  icono (el original es el predeterminado e intacto).
- **Idiomas**: español (es-ES), inglés y chino simplificado (zh-CN),
  con selector en Ajustes aplicado al momento. Para el chino se carga
  la fuente CJK abierta del sistema (Noto Sans CJK) si existe.
- **Perfil global exportable** en JSON (iluminación + macros +
  combinaciones), con validación al importar.

## Requisitos e instalación

Requiere Rust y las bibliotecas de Wayland/X11 y OpenGL:

```sh
cargo build --locked
cargo run --locked
```

Herramientas opcionales (Khaos funciona sin ellas y explica qué falta
y el comando para instalarla en Arch/CachyOS, Debian/Ubuntu y Fedora;
nunca instala nada por su cuenta):

| Herramienta | Para qué | Arch/CachyOS |
| --- | --- | --- |
| OpenRGB | Luces RGB de cualquier dispositivo compatible | `sudo pacman -S openrgb` |
| libratbag | Ratones gaming: perfiles onboard y macros en botones | `sudo pacman -S libratbag` |
| HeadsetControl | Auriculares: batería, luces, retorno de micrófono | `sudo pacman -S headsetcontrol` |
| Solaar | Batería y PPP de inalámbricos compatibles | `sudo pacman -S solaar` |
| espeak-ng | Voz de batería con el porcentaje exacto | `sudo pacman -S espeak-ng` |

Permisos: si una herramienta ve el dispositivo pero no puede leerlo,
la sección Detección ofrece reglas udev para copiar o instalar con
doble confirmación (el diálogo del sistema pide la contraseña; Khaos
nunca la pide ni la guarda).

## Qué funciona con qué

- **Ratones**: detección y macros en botones vía libratbag si el
  modelo está en su lista; luces vía OpenRGB si lo declara; batería y
  PPP vía Solaar/kernel cuando se informa.
- **Teclados**: inventario del kernel, macros por combinación de
  teclas desde Khaos y luces vía OpenRGB si lo declara. La grabación
  dentro del teclado depende del protocolo de cada modelo.
- **Auriculares**: batería, luces y retorno vía HeadsetControl si el
  modelo es compatible. Sin botones, no hay macros: acciones rápidas
  desde el panel.
- **Placas base / RGB**: efectos y zonas que OpenRGB declare para el
  controlador. Sin tocar BIOS ni firmware.

## Límites honestos

Lo no probado en hardware real se marca «Sin verificar» o «Sin
lectura»; Khaos nunca simula éxito ni inventa lecturas. Escribir en
la memoria onboard o en botones pide doble confirmación. Los comandos
externos se ejecutan con argumentos fijos, sin shell, con tiempo
límite y salida limitada.

## Créditos

Herramientas abiertas ejecutadas como programas externos, datos
públicos de sus listas de dispositivos, paleta Catppuccin (MIT) y
fuentes: ver [CREDITOS.md](CREDITOS.md).

## Desarrollo

```sh
cargo test --locked
cargo run --locked -- --diagnostico
cargo run --locked -- --vistas vistas
```
