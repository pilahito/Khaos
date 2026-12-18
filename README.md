# Khaos 0.4.0 — Panel universal de dispositivos para Linux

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
- **Base de datos de dispositivos** (`datos/dispositivos.json`, 94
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
- **Sincronizar todos los colores a la vez** (nuevo en 0.4.0): un
  control maestro aplica color, efecto, brillo y velocidad a todos
  los dispositivos que OpenRGB detecte (más la placa por su helper),
  con respuesta por dispositivo: quién aplicó, quién no soporta ese
  efecto y quién falló. Perfiles de sincronización guardados y
  aplicación al abrir Khaos solo si lo activas.
- **Editor de cualquier dispositivo** (nuevo en 0.4.0): cada
  dispositivo detectado —auriculares, teclado, ratón, placa y demás—
  abre su editor con lo que su vía Linux permita de verdad: colores
  y efectos (OpenRGB), PPP/frecuencia/macros/memoria integrada
  (libratbag), batería y retorno de micrófono (HeadsetControl),
  macros por combinación (teclado). Lo que no soporte se muestra como
  no disponible con el motivo; no se finge.
- **Actualización desde la app** (nuevo en 0.4.0): botón «Buscar
  actualizaciones» en Ajustes y aviso discreto en la cabecera.
  Consulta las releases públicas de `pilahito/Khaos` en GitHub sin
  cuenta ni token; si aún no hay releases, lo dice («Todavía no hay
  versiones publicadas»). Descarga solo con tu confirmación, verifica
  tamaño y SHA-256 si la release lo publica (si no, lo dice), deja la
  nueva versión en carpeta aparte con instrucciones y solo sustituye
  el binario actual si lo confirmas, con copia del anterior para
  volver atrás. Canal estable o con pre-releases, «ahora no»,
  «saltar esta versión» y comprobación automática opcional apagada
  por defecto. Sin telemetría: la única red es la consulta a GitHub
  que pides o activas. También por consola:
  `khos-rust --buscar-actualizacion` (solo consulta, nunca instala).
- **Descargar actualización de BIOS** (nuevo en 0.4.0): detecta la
  placa y su BIOS (DMI en solo lectura), busca en la web oficial del
  fabricante una BIOS más nueva para ese modelo exacto y, con tu
  confirmación, la descarga verificando tamaño y hash si el
  fabricante lo publica, con instrucciones paso a paso para Q-Flash
  o equivalente. **Khaos nunca flashea la BIOS ni toca Secure Boot**:
  la actualización la haces tú desde la propia BIOS. Si no se puede
  confirmar el modelo exacto o la fuente oficial, no descarga nada.
  Por consola: `khos-rust --buscar-bios` (solo busca).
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
| curl | Actualización desde la app y búsqueda de BIOS oficial | `sudo pacman -S curl` |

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
  controlador. La BIOS solo se descarga y se prepara; nunca se
  flashea desde Khaos ni se toca Secure Boot.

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
