# Khaos 0.6.5 — Panel universal de dispositivos para Linux

Panel nativo en Rust (eframe/egui) para controlar periféricos gaming y
luces RGB en Linux: ratones, teclados, auriculares y placas base, sea
de la marca que sea. Sin cuentas, sin telemetría y sin depender del
programa del fabricante (que en muchos casos, como G HUB, no tiene
versión para Linux).

Aspecto gaming premium con identidad propia de Khaos, al nivel de
acabado de las aplicaciones gaming conocidas pero sin copiar sus
diseños, logos ni marcas: fondo grafito con resplandor sutil,
navegación lateral con iconos vectoriales propios, tarjetas de
dispositivo con imagen o silueta y estado, controles grandes y
limpios y efectos de luz visibles en degradados y barras de luz.
Los nombres de marca solo aparecen cuando son el nombre de un
dispositivo detectado. El icono de Khaos es el del proyecto, sin
cambios.

## Novedades 0.6.5 — imagen original por dispositivo e iconos como Gemini

- **Imagen original al conectar**: cuando un dispositivo se conecta
  y se identifica su modelo, su tarjeta en Dispositivos,
  Iluminación, Catálogo y el editor muestra la imagen de ese modelo
  exacto si está en la biblioteca libre de Khaos
  (`assets/dispositivos/`, manifiesto con autor, fuente y licencia;
  solo Wikimedia Commons CC0/CC BY/CC BY-SA). Si no hay imagen libre
  de ese modelo, se muestra la silueta neón y «Sin imagen del
  modelo»: nunca la foto de otro modelo fingiendo ser el suyo.
- **Poner mi foto**: en Catálogo y en el editor, botón para poner tu
  propia foto (PNG/JPG) de cualquier dispositivo, guardada en
  `~/.config/khos-rust/imagenes/`; se puede quitar y vuelve la
  imagen de biblioteca o la silueta. Cubre cualquier modelo aunque
  no esté en la biblioteca.
- **Buscar imagen en línea** solo si lo pides: abre Wikimedia
  Commons buscando ese modelo y avisa de revisar la licencia en la
  página de cada imagen. Khaos no descarga ni guarda nada de la web
  por su cuenta.
- **Iconos por defecto como Gemini**: siluetas de ratón, teclado,
  auriculares y placa con volumen, relleno oscuro, contorno neón
  grueso y resplandor fuerte; iconos de la barra lateral finos y
  limpios con halo neón. El icono `khos.svg` de la app sigue intacto.

## Novedades 0.6.4 — especificación exacta del PDF de Gemini

- **Paletas exactas del PDF**: Vortex Glass (fondo `#090B10`,
  tarjetas `#141926`, interior `#1C2233`, bordes `#2A344D`, acento
  `#A855F7`, secundario `#2DD4BF`, texto `#F4F7FF`, secundario
  `#8E9BB8`, correcto `#34D399`, aviso `#FBBF24`, peligro
  `#FB7185`) y Khaos Forge (fondo `#0D0B0E`, tarjetas `#18141A`,
  interior `#221C25`, bordes `#362B3A`, acento `#FF2A5F`,
  secundario `#FF8A00`, texto `#F8F4F6`, secundario `#9E8F98`,
  correcto `#10B981`, aviso `#FBBF24`, peligro `#FF3B30`), con
  bisel de 45° (corte de 12 px) y barra de acento superior centrada
  del 24 % del ancho en Forge. Un `tema.json` anterior sigue
  cargando: las paletas de fábrica 0.6.3 suben a las exactas y una
  personalizada se conserva.
- **Geometría exacta**: ventana 1366×800 (mínimo 1024×640) sin
  decoraciones, cabecera de 64 px translúcida (alfa 150, línea
  inferior blanca alfa 18, arrastre y doble clic para maximizar),
  logo K con degradado en x+22, KHAOS a 20 px, CENTRO DE CONTROL a
  9,5 px, píldora central de ancho min(350, 36 %) y alto 34 con
  borde degradado secundario→acento, ES y «— ▢ ✕» a la derecha.
  Dock flotante con relleno de 16, ancho 156, contenido separado 18
  y márgenes de 16. Tarjetas de radio 16, relleno alfa 230, brillo
  superior blanco alfa 26 y borde de 1 px (acento con hover);
  fondo con halos radiales de malla (acento en (min.x+120,
  max.y−60), radio 420, alfa 34; secundario en (max.x−160,
  min.y+80), radio 400, alfa 26).
- **Por pantalla**: Dispositivos con banner de 134 px y onda desde
  el 44 % del ancho, título de 18 px, subtítulo de 13 px, chips y
  cuatro tarjetas verticales. Iluminación con tarjeta superior del
  50 % del alto, título de 18 px en (24, 18), onda con inset
  (28, 64)-(28, 44), dispositivos al 12,5/37,5/62,5/87,5 % con
  halo de radio escala×1,45 y alfa 46 (escala = min(alto×0,34,
  ancho×0,08)), EFECTOS y PALETA Y COLOR debajo. Macros en
  columnas 27 %/45 %/resto con hueco de 16, inset 20, títulos de
  17 px, buscador de 34 px y filas de 44 px radio 10 (elegida:
  acento alfa 34, borde de 1,5 y punto de 4 px). Catálogo con
  banner de 106 px, título de 19 px en (24, 38), subtítulo de
  13 px en (24, 66), radar con centro en max.x−310 y radio 44
  (velocidad 1,1; 4,2 escaneando), botón degradado de 220×42 con
  centro en max.x−132 y filtros de 38 px tras hueco de 14.
  Actualizaciones con firmware del 58 % del alto, hueco de 18,
  inset 24, título de 18 px, botón de 180×36 radio 10 y filas con
  anillo de 46 px radio 20. Ajustes con izquierda del 57 %, hueco
  de 18, inset 24, título de 18 px, miniaturas de tema de 160 px
  de alto a mitad de ancho con hueco de 14, acentos
  `[#A855F7, #2DD4BF, #FF2A5F, #39FF14, #FF8A00]` con separación
  de 12 e interruptores degradados; a la derecha idioma/escala
  (75–175 %) y sistema Linux.
- **Estado inicial del PDF**: acento `#A855F7` (tono ≈0,76),
  espectro RGB en 0,72 en la píldora, velocidad 75 % y brillo
  100 %. El código del PDF era un mockup eframe 0.31 sin
  funcionalidad y con datos inventados (versión ficticia 2.4.0,
  «Khaos Swift X»…): no se copian ni los datos ni esa versión;
  Khaos sigue en eframe 0.29.1 y es la 0.6.4.
- Honestidad y funcionalidad intactas: nombres reales,
  «Sin lectura»/«Sin verificar», macros y 33 plantillas,
  posicionales, sincronización y apagar todas las luces,
  biblioteca de 143 modelos, Bluetooth, variantes y
  personalización, actualización desde la app, BIOS oficial sin
  flasheo, créditos e idiomas es/en/zh. Icono `khos.svg` intacto.

## Novedades 0.6.3 — parecido máximo al diseño de Gemini

- **Composición como las imágenes de Gemini**: cabecera fina con
  logo KHAOS «CENTRO DE CONTROL», píldora central arcoíris, ES y
  «— ▢ ✕»; barra lateral flotante estrecha con iconos finos,
  etiqueta debajo, seleccionado con barra de luz, avatar y versión
  abajo.
- **Dispositivos**: tarjeta EFECTO GLOBAL con onda a la derecha y
  chips; cuatro tarjetas verticales altas con el tipo en mayúsculas,
  el nombre real de lo conectado debajo, silueta neón grande
  centrada, anillo de batería, pastilla de estado y datos al pie.
- **Iluminación**: sincronización global con los dispositivos
  grandes unidos por la onda; EFECTOS y PALETA Y COLOR en dos
  tarjetas, con pastillas de efecto, deslizadores degradados en dos
  columnas y rueda de color grande con muestras circulares.
- **Macros**: tres columnas Biblioteca / Secuencia (línea de tiempo)
  / Propiedades y grabación, como la imagen.
- **Catálogo**: radar, botón degradado «Buscar dispositivos USB /
  BT», filtros en pastilla y tarjetas anchas con la silueta neón a
  la derecha.
- **Actualizaciones**: lista de firmware y tarjeta BIOS ámbar con
  pasos numerados. **Ajustes**: Apariencia y tema con miniaturas,
  acento neón, interruptores degradados, Idioma y escala y Sistema
  Linux.
- Fondo azul noche con resplandores turquesa/violeta en las
  esquinas, tarjetas translúcidas de borde fino y esquinas muy
  redondeadas, degradado turquesa→violeta en botones, pastillas e
  interruptores, y siluetas neón de trazo fino (ratón, teclado,
  auriculares y placa base detallada).
- Honestidad intacta: nombres reales de lo conectado,
  «Sin lectura»/«Sin verificar» donde no hay datos, nada fingido.
  Icono `khos.svg` intacto. Funcionalidad completa conservada:
  macros y plantillas, sincronización y apagar todas las luces,
  biblioteca de 143 modelos, BIOS oficial sin flasheo,
  actualización desde la app y créditos.

## Novedades 0.6.1 — nombres reales, variantes de color y Bluetooth

- **Nombres reales de los dispositivos conectados, bien visibles**:
  en Dispositivos, Iluminación, Catálogo, editor, Actualizaciones y
  al asignar macros, cada tarjeta lleva como título principal el
  nombre real de lo conectado tal como lo reporta su vía
  (libratbag, HeadsetControl, OpenRGB, Solaar, kernel, sysfs USB o
  BlueZ), cruzado con la biblioteca cuando el modelo coincide
  («Logitech G502 X PLUS», «Logitech G733», «Newskill Serike V2»,
  «Gigabyte B760 GAMING X DDR4»). Marca y tipo van como subtítulo.
  Nada de nombres inventados: si una vía no da nombre,
  «Dispositivo sin nombre (vía X)», y «Sin lectura» donde no hay
  datos. La sincronización de colores y «Apagar todas las luces»
  responden por dispositivo con esos nombres reales.
- **Variantes de color de Vortex Glass**: el diseño de Gemini tal
  cual, con sus iconos de base, en seis colores: turquesa-violeta
  (la de Gemini, principal), violeta, lima, azul eléctrico, rosa y
  naranja. Selector con miniaturas en Ajustes, guardado y aplicado
  al momento.
- **Personalización de acento e iconos**: color de acento libre y
  color de iconos/siluetas que sigue el acento (como en Gemini) o
  se elige aparte. El icono de Khaos (`khos.svg`) se mantiene
  intacto.
- **Detección Bluetooth** como en el diseño de Gemini («Buscar
  dispositivos USB / BT»): en Catálogo se buscan también los
  dispositivos Bluetooth con BlueZ (`bluetoothctl`) en solo
  lectura, con su nombre real, tipo y batería si BlueZ la expone,
  cruzados con la biblioteca y pastilla «Conectado · Bluetooth».
  Khaos no empareja ni conecta nada automáticamente: emparejar lo
  haces tú desde el aviso del sistema. Sin adaptador o sin
  respuesta de BlueZ, «Sin lectura» claro, sin fingir.

## Novedades 0.6.0 — diseño «Vortex Glass» de Gemini

- **Interfaz Vortex Glass** como tema principal (el diseño que trajo
  David de Gemini): cabecera con logo KHAOS «CENTRO DE CONTROL»,
  píldora central «Sincronización RGB activa» con barra arcoíris,
  selector de idioma y botones «— ▢ ✕»; barra lateral flotante con
  iconos mejorados (monitor, bombilla, terminal, rejilla, refresco,
  engranaje) y etiqueta debajo; fondo azul noche con resplandores
  turquesa/violeta, tarjetas translúcidas y degradado
  turquesa→violeta. Siluetas neón detalladas de ratón, teclado,
  auriculares y placa dibujadas en código. Los temas Neón turquesa,
  Pulso violeta y Voltio lima quedan como alternativas, junto a
  Khaos Forge, en Ajustes → Apariencia y tema.
- **Sincronización completa y apagado total**: onda espectral/arcoíris
  y demás efectos a todo lo conectado a la vez con respuesta por
  dispositivo, botón «Apagar todas las luces» y encender/restaurar el
  efecto anterior. Quien no responda queda marcado.
- **Plantillas de macros por temática** (33): Gaming FPS, MOBA, MMO,
  Oficina, Edición de vídeo, Streaming, Navegador, Multimedia,
  Sistema y Accesibilidad, listas para usar y editar en la línea de
  tiempo de tres columnas (Biblioteca / Secuencia / Propiedades).
- **Macros de ratón posicionales**: clic aquí y clic allí con
  selector visual de puntos sobre rejilla y coordenadas en % de la
  pantalla; pasos de tecla y retardo. Solo se emiten con tu
  confirmación y por ydotool si está disponible; si no, «Sin
  verificar» y no se finge. Grabar teclas del sistema en Wayland no
  tiene vía confirmada y se dice claro.
- **Biblioteca ampliada a 143 modelos** y más vías abiertas
  detectadas (OpenRazer, ckb-next, liquidctl, además de libratbag,
  OpenRGB, HeadsetControl y Solaar) para que quien descargue Khaos
  encuentre su dispositivo o placa y sepa qué puede hacer con él.
  Acciones rápidas para auriculares (luces, retorno, sistema);
  ecualizador «Sin verificar» si la vía no lo declara.
- **Créditos y colaboración** visibles en Ajustes y en
  `CREDITOS.md`: cada proyecto con autor, URL y licencia.

## Colaborar

¿Tu dispositivo o placa no está en la biblioteca? Aporta una entrada
a `datos/dispositivos.json` (marca, modelo, tipo, vías abiertas en
Linux y capacidades con «Sin verificar» donde no conste), una
plantilla de macro en `src/plantillas.rs` o un tema nuevo en
`src/theme.rs`, y abre un pull request o un issue en el repositorio
de Khaos contando qué probaste en hardware real. Solo se adapta a
Rust código con licencia compatible y citando a sus autores con su
URL; el código GPL se usa como programa externo citado, nunca
pegado. Gracias a las comunidades de libratbag, OpenRGB,
HeadsetControl, Solaar, OpenRazer, ckb-next y liquidctl.

## Qué hace

- **Interfaz gaming renovada** (nuevo en 0.5.0): tres propuestas de
  diseño profesionales para elegir en Ajustes, todas con modo
  oscuro/claro y acento libre: **1) Neón turquesa** (grafito y azul
  acero con turquesa neón y violeta, el predeterminado), **2) Pulso
  violeta** (grafito violáceo con violeta neón y azul eléctrico) y
  **3) Voltio lima** (negro con verde lima neón y azul eléctrico).
  El selector enseña una miniatura real de cada tema, se aplica al
  momento y se guarda. Fotos numeradas de las tres propuestas
  (Dispositivos, Iluminación y Ajustes) en `propuestas/`, generadas
  desde la app real con `khos-rust --vistas-propuestas propuestas`.
  Si la imagen incrustada de un dispositivo es el marcador neutro
  del repositorio público, la tarjeta dibuja una silueta propia en
  su lugar en vez de un rectángulo gris.

- **Detección universal**: busca dispositivos con OpenRGB (luces),
  libratbag/ratbagctl (ratones), HeadsetControl (auriculares), Solaar
  y el inventario del kernel/USB en solo lectura. Cada dispositivo
  aparece con lo que la herramienta que lo detecta declara de verdad.
- **Base de datos de dispositivos** (`datos/dispositivos.json`, 143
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
- **Personalización**: selector de tema con miniaturas (Neón
  turquesa, Pulso violeta, Voltio lima), paleta de acentos neón +
  color libre, modo oscuro/claro dentro de cada tema, densidad de
  la interfaz y variantes de color del icono (el original es el
  predeterminado e intacto).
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
cargo run --locked -- --vistas-propuestas propuestas
```
