# KHOS Rust
Panel nativo en Rust (eframe/egui) para controlar el hardware del PC en Linux: periféricos
(ratón, auriculares, teclado), placa base, iluminación RGB y similares, en un solo programa.

## Alcance
| Área | Objetivo | Estado hoy |
| --- | --- | --- |
| Ratón Logitech G502 X Plus | DPI, batería, ajustes | Lectura de batería y DPI con Solaar |
| Auriculares Logitech G733 | Batería, luces, aviso de batería baja | Con HeadsetControl y avisos de voz |
| Teclado Newskill Serike V2 | Inventario y combinaciones Fn | Solo detección y ayuda; sin escribir en el teclado |
| Placa base y RGB de la torre | Control de iluminación y ajustes avanzados | Detección del controlador RGB; el control usa un runtime de OpenRGB propio |
| Macros | Macros propias y de la comunidad | Macros de escritorio ejecutadas desde el panel |

Lo que no se haya verificado en hardware real se marca «Sin verificar» y nunca se simula.
Khaos es un proyecto independiente: no gestiona temas ni dotfiles.

Detalles técnicos del modelo actual (Logitech G733 y G502 X Plus):
No usa Python, React, navegador, servidor web, ni conexiones de telemetría.
Solo la búsqueda explícita de actualizaciones consulta repositorios de CachyOS.

## Compilar
Requiere Rust y las bibliotecas de ejecución de Wayland/X11 y OpenGL.
```sh
cargo build --locked
cargo run --locked
```

En CachyOS, la detección local usa Solaar y HeadsetControl ya instalados.
El ajuste de sensibilidad confirma la relectura de PPP; las luces y el
retorno de micrófono se aplican solo al solicitarlo. El G733 no permite
leer el valor actual del retorno. El software no altera perfiles al arrancar.
El comprobador de paquetes usa `checkupdates` para consultar, no para instalar.
Macros y actualización de firmware quedan sin implementar en este hardware.
La versión React anterior se conserva separada.

```sh
cargo test --locked
cargo run --locked -- --diagnostico
cargo run --locked -- --prueba-gui
```

## Fotografías de los dispositivos
La portada muestra PNG oficiales de Logitech, incrustados en el ejecutable.
Se indica que el negro es un acabado de referencia porque no se detecta por USB.
Consulta `assets/PROCEDENCIA.md` antes de redistribuir o publicar estas imágenes.

## Panel unificado
El inventario detecta por sysfs el Serike V2 y el controlador RGB ITE de la torre; no escribe paquetes HID ni actualiza firmware. Las macros de escritorio se guardan en la configuración privada de KHOS. Pueden abrir aplicaciones, reproducir o pausar multimedia y ajustar el volumen por pasos. Se ejecutan desde el panel, no se asignan a botones físicos de los periféricos y no generan pulsaciones de teclas. La consulta de actualizaciones no instala paquetes.

### Aviso y vista del teclado
En Auriculares, «Escuchar batería» consulta el G733 y reproduce un aviso en español a volumen moderado; «Batería baja» se usa hasta el 20 %. Se necesita PipeWire/pw-play y los archivos WAV del directorio assets. La página Teclado incorpora una foto oficial del Serike V2 y las combinaciones Fn de su manual. Los ejemplos de Macros solo rellenan el borrador: guardar no los ejecuta. Son macros de escritorio; no se asignan a botones físicos.

### Estado real de carga
Las tarjetas muestran el estado que proporciona el controlador, no una inferencia por cable o alfombrilla. G733 usa HeadsetControl y muestra la estimación solo si la recibe; el G502 X Plus obtiene el estado del kernel HID++ y recurre a Solaar. El indicador se actualiza cada 30 segundos sin emitir sonido. POWERPLAY se declara identificado solo si aparece con ese nombre y el proveedor Logitech en el inventario USB.

## Control opcional de la torre
La prueba y el color comprueban un único ITE 048d:5702 y ejecutan OpenRGB sin red ni acceso a los demás nodos de dispositivos, mediante rgb/control-torre. El binario de OpenRGB no se distribuye en el ZIP: se preparó en el NVMe a partir del paquete firmado de CachyOS. La prueba no cambia el color. Los controles de color no aparecen hasta que el controlador está confirmado. Se requiere acceso temporal solo a ese dispositivo y no se actualiza firmware.

## Publicación
Esta copia no incluye datos personales, números de serie ni las fotografías
oficiales de los fabricantes (ver `assets/PROCEDENCIA.md`).
`rgb/control-torre` necesita la variable `KHOS_NVME_UUID` y un runtime de
OpenRGB propio en `rgb/runtime`, que no se incluye.
Las rutas de `src/battery_voice.rs` y `src/rgb.rs` apuntan a
`/mnt/velocidad/Apps/KHOS-Rust`: cámbialas por tu carpeta de instalación.
Contribuciones y modelos nuevos son bienvenidos mediante issues y pull requests.
