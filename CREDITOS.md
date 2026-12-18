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
| image | MIT OR Apache-2.0 | Lectura de imágenes PNG. |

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
