# Créditos y licencias de terceros

Khaos es un panel original en Rust. No copia código, marcas, logos ni
diseños de ningún fabricante. Reutiliza herramientas abiertas del
sistema ejecutándolas como programas externos (sin enlazar su código)
y datos públicos de sus listas de dispositivos compatibles, con la
atribución siguiente.

## Herramientas que Khaos ejecuta (programas externos, no código copiado)

| Proyecto | Autor / comunidad | Licencia | Uso en Khaos |
| --- | --- | --- | --- |
| libratbag / ratbagctl | Comunidad libratbag (Red Hat y contribuidores) | MIT | Detección de ratones, perfiles onboard y macros en botones. https://github.com/libratbag/libratbag |
| OpenRGB | Adam Honse (CalcProgrammer1) y comunidad | GPL-2.0-or-later | Iluminación RGB: lista de dispositivos, modos y zonas que cada uno declara. https://gitlab.com/CalcProgrammer1/OpenRGB |
| HeadsetControl | Tim Jonas (Sapd) y comunidad | GPL-3.0 | Batería, luces y retorno de micrófono de auriculares. https://github.com/Sapd/HeadsetControl |
| Solaar | Comunidad Solaar | GPL-2.0-or-later | Batería y PPP de dispositivos inalámbricos compatibles. https://github.com/pwr-Solaar/Solaar |
| curl | Daniel Stenberg y comunidad curl | Licencia curl (tipo MIT) | Consultas HTTPS con argumentos fijos y timeouts: releases de GitHub para actualizar Khaos y web oficial del fabricante para buscar BIOS. Se usa la herramienta del sistema en vez de una biblioteca HTTP/TLS pesada para dos consultas ocasionales. https://curl.se |
| espeak-ng | Comunidad eSpeak NG | GPL-3.0-or-later | Voz de los avisos de batería en es/en/zh. https://github.com/espeak-ng/espeak-ng |

Como se ejecutan como programas externos del sistema, sus licencias
GPL no se extienden al código de Khaos; se citan por reconocimiento.

## Datos de la base de dispositivos

`datos/dispositivos.json` es un catálogo propio de Khaos (94 modelos en 0.4.0). Los hechos
públicos (qué vía controla cada familia de dispositivos en Linux)
proceden de las listas públicas de dispositivos compatibles de
libratbag (MIT), OpenRGB (GPL-2.0-or-later), HeadsetControl (GPL-3.0)
y Solaar (GPL-2.0-or-later), citados arriba. No se ha copiado código
de ninguno. Los VID:PID incluidos son solo los conocidos
públicamente; el resto va marcado «Sin verificar» en el propio dato.

## Bibliotecas Rust

| Biblioteca | Licencia | Uso |
| --- | --- | --- |
| eframe / egui | MIT OR Apache-2.0 | Interfaz nativa. https://github.com/emilk/egui |
| serde_json | MIT OR Apache-2.0 | JSON de configuración, perfiles y catálogo. |
| image | MIT OR Apache-2.0 | Lectura de imágenes PNG/JPEG. |

## Paleta de acentos

Los tonos pastel de la paleta de acentos de Ajustes proceden de
Catppuccin (https://github.com/catppuccin/catppuccin), licencia MIT,
© Catppuccin. El acento predeterminado (turquesa) y el icono de Khaos
son propios del proyecto.

## Fuentes

Para mostrar chino simplificado, Khaos carga si existe la fuente del
sistema Noto Sans CJK (© Google, licencia SIL Open Font License
1.1). No se redistribuye ninguna fuente dentro de Khaos.

## Referencias sin reutilizar

OpenMouse (AGPL-3.0) y OpenRazer (GPL-2.0-or-later) se mencionan solo
como referencia de protocolos; no se ha copiado código suyo en esta
versión por incompatibilidad de licencia con una reutilización
directa sin adoptar sus términos.

## Actualizaciones y BIOS

La actualización desde la app consulta la API pública de GitHub
(`pilahito/Khaos`) sin cuenta ni token y verifica el SHA-256 que la
propia release publique. La búsqueda de BIOS solo acepta enlaces de
dominios oficiales del fabricante detectado (Gigabyte, ASUS, MSI,
ASRock, BIOSTAR); Khaos descarga y prepara el fichero, pero nunca
flashea la BIOS ni toca Secure Boot.

## Investigación de proyectos abiertos (0.6.0)

Proyectos reales que dan soporte a dispositivos en Linux, revisados
para que cualquiera que descargue Khaos encuentre su dispositivo o
placa. Khaos los aprovecha como **programas externos** cuando son
GPL (no se pega su código) y adapta solo ideas y hechos públicos:

| Proyecto | Licencia | Qué cubre | Cómo lo usa Khaos |
| --- | --- | --- | --- |
| libratbag / Piper | MIT / GPL-2.0-or-later | Ratones gaming: DPI, botones, perfiles onboard, LED | Vía externa ratbagctl; hechos de su lista de dispositivos |
| OpenRGB | GPL-2.0-or-later | RGB de cientos de dispositivos y placas de muchas marcas | Vía externa; modos/zonas que cada dispositivo declara |
| HeadsetControl | GPL-3.0 | Auriculares: batería, luces, retorno de micrófono, ecualizador donde exista | Vía externa para auriculares Logitech y demás |
| Solaar | GPL-2.0-or-later | Logitech inalámbrico: batería, DPI, ajustes HID++ | Vía externa |
| OpenRazer | GPL-2.0 | Razer: ratones, teclados, DPI y RGB | Detectado como herramienta; vía externa, sin copiar código |
| ckb-next | GPL-2.0 | Corsair: teclados, ratones, RGB y macros | Detectado como herramienta; vía externa |
| liquidctl | GPL-3.0 | Refrigeración, ventiladores y controladores RGB | Detectado como herramienta; vía externa |

La biblioteca `datos/dispositivos.json` (versión 2) amplía modelos de
Logitech (incluidos auriculares G935/G533/G535/G522), Razer,
SteelSeries, Corsair, HyperX, ASUS, MSI, Gigabyte, ASRock, BIOSTAR y
controladores, con «Sin verificar» donde no consta en hardware real.

## Imágenes de dispositivos (0.6.5)

La biblioteca `assets/dispositivos/` solo incluye fotos del modelo
exacto con licencia que permite redistribuir, procedentes de
Wikimedia Commons (CC0, CC BY o CC BY-SA). Cada imagen cita autor,
página fuente y licencia en `assets/dispositivos/manifiesto.json`,
en esta sección y en la propia app. Las marcas y modelos pertenecen
a sus fabricantes; las fotos son de sus autores y no implican
respaldo de ningún fabricante. Donde no consta una imagen libre del
modelo exacto, Khaos muestra la silueta neón y «Sin imagen del
modelo», y el usuario puede poner su propia foto.

| Modelo | Autor | Licencia | Fuente |
| --- | --- | --- | --- |
| Logitech G502 X PLUS | Stan Lee | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0) | https://commons.wikimedia.org/wiki/File:2026_G502_X_PLUS_(side_view).jpg |
| Logitech G733 | Solomon203 | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0) | https://commons.wikimedia.org/wiki/File:Logitech_G733_and_Twitch_Headphone_Stand_at_K7_Entertainment_live_studio_20251004.jpg |
| Logitech G502 HERO | Spiileer | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) | https://commons.wikimedia.org/wiki/File:G502_Hero.jpg |
| Keychron K8 | Triple-green | [CC BY 2.0](https://creativecommons.org/licenses/by/2.0) | https://commons.wikimedia.org/wiki/File:Keychron_K8_Non-Backlight_Wireless_Mechanical_Keyboard_-_52766711146_(cropped).jpg |
| Logitech MX Master 3S | Hayden Schiff | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0) | https://commons.wikimedia.org/wiki/File:Logitech_MX_Master_3S_HS01.jpg |
| Logitech G305 | Julien Sinan | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0) | https://commons.wikimedia.org/wiki/File:Une_souris_Logitech_G305..jpg |
| Logitech G903 LIGHTSPEED | Jacek Halicki | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0) | https://commons.wikimedia.org/wiki/File:2023_Mysz_komputerowa_Logitech_G903_Lightspeed.jpg |
| Razer BlackWidow Ultimate 2014 | osman.gucel | [CC BY 2.0](https://creativecommons.org/licenses/by/2.0) | https://commons.wikimedia.org/wiki/File:Razer_BlackWidow_Ultimate_2014_Elite_Mechanical_Gaming_Keyboard.jpg |
| Microsoft Xbox Wireless Controller Series X|S | uKER | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0) | https://commons.wikimedia.org/wiki/File:Xbox_Series_Controller_Carbon_Black.jpg |

Todas redimensionadas a máx. 800 px de ancho. Notas de variante en `assets/dispositivos/manifiesto.json`.

