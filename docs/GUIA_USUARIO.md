# Guía de usuario — Visual Lab

Visual Lab genera visuales en tiempo real (pixel art, humo fluido, fuego, cartel LED y lluvia
digital) y los publica por **NDI** para usarlos en **Resolume Arena**. Funciona en **Windows
(PC)** y en **tablet Android**. Toda la interfaz está en español.

---

## 1. Requisitos

### PC (Windows)

- Windows 10/11 x64 con GPU compatible con Vulkan o DirectX 12 (el render corre en GPU).
- **NDI Runtime / NDI Tools** instalado (gratuito en `ndi.video`) para publicar la fuente NDI.
  Sin runtime la app funciona igualmente como vista previa local.
- Resolume Arena en el mismo PC o en otro equipo de la misma red.
- Para compilar desde el código: Rust 1.88 o superior (el repositorio fija 1.100.0).

### Android (tablet)

- Android 8.1 (API 27) o superior; se recomienda tablet en horizontal.
- Para compilar: Android Studio reciente, Android SDK (compileSdk 37) y, si se quiere activar
  NDI, el SDK NDI for Android más NDK/CMake (ver [`../android/README.md`](../android/README.md)).
- Resolume Arena en un PC de la misma red Wi-Fi/Ethernet.

---

## 2. Instalación

### PC

1. Descarga `VisualLab-<versión>-win64.zip` desde
   [GitHub Releases](https://github.com/byKarpe/VisualLab/releases) y descomprímelo.
2. Ejecuta `VisualLab.exe`. Windows puede pedir confirmación de SmartScreen porque el binario
   no está firmado.
3. Runtime NDI: la app lo busca en este orden:
   1. `C:\Program Files\NDI\NDI 6 Tools\Runtime\Processing.NDI.Lib.x64.dll` y `C:\Program Files\NDI\NDI 6 Runtime\Processing.NDI.Lib.x64.dll` (instalación estándar de NDI Tools/Runtime).
   2. Variable de entorno `VISUALLAB_NDI_LIBRARY` (ruta explícita al `Processing.NDI.Lib.x64.dll`).
   3. Búsqueda automática del runtime instalado por el crate NDI.
   No se carga automáticamente una DLL colocada junto al ejecutable.
4. Comprobación rápida desde consola: `VisualLab.exe --probe-ndi` (o
   `cargo run -- --probe-ndi` si compilas tú).

### Android

Compila e instala la app desde la carpeta [`android/`](../android/README.md) con Android
Studio, o instala el APK que generes. El APK no se distribuye con `libndi.so` por la licencia
de Vizrt: el proyecto compila y funciona sin NDI (solo vista previa) y activa NDI cuando
añades el SDK NDI for Android antes de compilar.

---

## 3. La interfaz (estándar Mac Seamless de OSVJ)

- **Ventana PC sin barra de título:** franja superior de 44 px con semáforos (cerrar,
  minimizar, maximizar) a la izquierda, título centrado y zona de arrastre; doble clic
  maximiza/restaura; los bordes redimensionan.
- **Fondo continuo** índigo → violeta con halos magenta/púrpura, esquinas redondeadas de
  16 px y tarjetas de cristal translúcidas con borde claro.
- **Barra lateral de 68 px** con los apartados: **Imagen, Píxel Art, Humo, Fuego, Texto LED,
  Lluvia y Salida**. El ítem activo se marca en violeta con indicador `#C04BFF`.
- **Vista previa 16:9** en el centro: muestra exactamente la escena que sale por NDI. En
  modo Humo se pinta arrastrando sobre ella.
- **Panel derecho:** tarjetas de controles del apartado activo.
- **Barra inferior:** estado de NDI (punto de color y texto), versión y resolución/fps a la
  derecha; si hay actualización disponible aparece el botón **«Actualización vX.Y.Z»**.

En **Android** la interfaz es a pantalla completa (sin semáforos): franja superior con título
y estado NDI, barra lateral, vista previa 16:9, panel de controles y barra de estado.

---

## 4. Apartados de la app de PC

### 4.1 Imagen

- **«Cargar imagen…»**: abre el selector de archivos (PNG, JPG, WebP, BMP). Las imágenes de
  más de 2048 px de lado se reducen automáticamente.
- Al cargar una imagen, la app pasa sola a **Píxel Art**.
- **«Quitar imagen»** vuelve al fondo continuo de Visual Lab.
- La imagen se ajusta a la salida 16:9 cubriendo el lienzo (se recorta lo sobrante).
- La tarjeta **«Cómo se usa»** resume los pasos básicos.

### 4.2 Píxel Art

| Control | Defecto | Rango | Qué hace |
| --- | --- | --- | --- |
| Píxel | 8 | 1–32 | Tamaño de cada bloque de pixel art, en píxeles de salida. |
| Colores | 8 | 2–16 | Niveles de color por canal (menos = aspecto más retro). |
| Ciclo de color | 0.00 | 0.00–1.00 | Rota el tono de la imagen con el tiempo. |
| Trama Bayer (dither) | No | Sí/No | Añade trama ordenada 4×4 al posterizar. |

La tarjeta **«Vista rápida»** muestra el bloque y los niveles activos.

### 4.3 Humo (fluido)

El humo es una **simulación de fluidos 2D real en GPU** (campo de velocidad, presión,
vorticidad y colorante advectado), con el mismo aspecto que WebGL-Fluid-Simulation: los trazos
se arremolinan solos, forman haces de luz por sombreado y se desvanecen.

- **Cómo pintar:** haz clic o arrastra sobre la vista previa; cada movimiento inyecta fluido
  con la dirección del trazo. Un clic suave deja una pequeña bocanada.
- **«Seguir cursor»**: con la opción activa, mover el ratón sobre la vista previa (sin pulsar)
  inyecta fluido siguiendo el cursor. Vuelve a pulsar para desactivarla.
- **«Limpiar humo»**: vacía velocidad y colorante de la simulación.
- **Color del humo:** 7 muestras circulares — **Arcoíris** (por defecto; el tono recorre el
  tiempo) y 6 colores planos: Blanco, Cian, Magenta, Violeta, Naranja y Verde.
- **Pincel:** Tamaño 8–120 (defecto 60; radio del simulador = 0.25 × tamaño / 60).
- **Densidad:** 0.20–1.50 (defecto 0.90): multiplica la cantidad de colorante inyectado.
- **Duración (s):** 0.4–4.0 s (defecto 1.0): vida media del humo; el colorante se disipa con
  `ln(2) / duración`.

El humo se compone sobre la escena con brillo por pantalla más cuerpo de color saturado, de
modo que ilumina el pixel art sin taparlo.

### 4.4 Fuego

Fuego procedural aditivo que sube desde el borde inferior de la escena.

| Control | Defecto | Rango |
| --- | --- | --- |
| Intensidad | 0.00 (apagado) | 0.00–1.00 |
| Velocidad | 1.00 | 0.20–3.00 |
| Paleta | Clásico | Clásico · Verde · Azul |

### 4.5 Texto LED (PC)

Cartel de LEDs deslizante tipo marquesina.

- **Texto:** campo de una línea, hasta 64 caracteres. Se muestra en mayúsculas ASCII; los
  acentos se simplifican a su letra base (`á → A`, `ñ → N`, `ü → U`); el resto de caracteres
  no soportados se muestran como espacio. Texto vacío apaga el cartel. Por defecto:
  `VISUAL LAB · NDI · RESOLUME`.
- **Velocidad (px/s):** −300 a 300 (defecto 90). Negativa invierte el sentido; 0 deja el texto
  fijo.
- **Tamaño LED:** 4–28 px por celda (defecto 14).
- **Color del cartel:** Arcoíris o los 6 colores planos (defecto Cian).
- **Aspecto:** banda oscura horizontal centrada de alto `7 × tamaño LED`, matriz de LEDs
  apagados tenue y LEDs encendidos redondos con halo; el texto se repite en bucle.

### 4.6 Lluvia (PC)

Lluvia digital estilo Matrix: columnas de glifos que caen con cabeza blanca brillante y cola
que se desvanece; los glifos parpadean por celda.

| Control | Defecto | Rango |
| --- | --- | --- |
| Intensidad | 0.00 (apagada) | 0.00–1.00 |
| Velocidad | 1.00 | 0.20–3.00 |
| Tamaño | 14 px | 6–28 px |
| Paleta | Verde | Verde · Cian · Magenta |

### 4.7 Idioma y salida

- **Idioma:** selector `ES | EN` en la barra de estado inferior. La preferencia se guarda en
  `settings.json`; al primer arranque se detecta el idioma del sistema.

### 4.8 Salida

- **Resolución de salida:** `1280×720` (defecto) o `1920×1080`; salida constante a 30 fps.
- **Salida NDI:** muestra el estado (`emitiendo`, `iniciando…`, `detenido` o el motivo del
  error) y los receptores conectados. Botón **«Detener NDI» / «Iniciar NDI»**. Por seguridad
  NDI empieza detenido hasta que se pulsa **Iniciar NDI**. La fuente se llama **Visual Lab (PC)**.
- **Actualizaciones:** versión actual, estado de la comprobación, notas de la nueva versión si
  existe, casilla **«Buscar actualizaciones al iniciar»**, botones **«Descargar vX.Y.Z»**,
  **«Ver release»** y **«Buscar actualizaciones»**.

### 4.8 Orden de composición

1. Fondo continuo (si no hay imagen) o pixel art de la imagen.
2. Fuego (aditivo desde abajo).
3. Humo (colorante del fluido con sombreado).
4. Cartel LED (banda + LEDs).
5. Lluvia digital (mezcla por pantalla).
6. Viñeta muy suave.

---

## 5. Controles y línea de comandos (PC)

- Arrastrar sobre la vista previa: pinta humo (si el apartado Humo está activo; el fluido se
  inyecta igualmente al arrastrar con el puntero sobre la vista previa).
- Semáforos: cerrar, minimizar, maximizar. Arrastrar la franja superior mueve la ventana.
- `VisualLab.exe [imagen]` — abre la app (opcionalmente con una imagen cargada).
- `VisualLab.exe --selftest` — render de prueba sin ventana; guarda PNG en `dist/`.
- `VisualLab.exe --probe-ndi` — comprueba la carga del runtime NDI y crea la fuente 1 segundo.
- `VisualLab.exe --check-updates` — consulta GitHub Releases e indica si hay novedad.
- `VisualLab.exe --help` — ayuda.

---

## 6. App Android

La app Android ofrece la misma filosofía en pantalla táctil:

- **Secciones:** Imagen, Píxel Art, Humo, Fuego y Salida.
- **Imagen:** selector de fotos del sistema (`PickVisualMedia`, sin permisos de
  almacenamiento); la imagen se decodifica y reduce si supera 2048 px.
- **Píxel Art:** Píxel, Colores, Trama Bayer y Ciclo de color con los mismos valores que en PC.
- **Humo:** arrastra el dedo sobre la vista previa para pintar fluido; un toque deja una
  bocanada; color Arcoíris o 6 colores; Tamaño, Densidad, Duración; **«Limpiar humo»**. Solo el
  primer dedo pinta.
- **Fuego:** Intensidad, Velocidad y paletas Clásico/Verde/Azul.
- **Salida:** 1280×720 / 1920×1080, estado NDI, iniciar/detener. Fuente **Visual Lab (Android)**.
- La pantalla permanece encendida y en horizontal; interfaz a pantalla completa.
- **Pendiente para próximas versiones:** cartel LED y lluvia digital (ya disponibles en PC; ver
  [`ROADMAP.md`](ROADMAP.md)).

Compilación, activación de NDI y estructura: [`../android/README.md`](../android/README.md).

---

## 7. Usar Visual Lab con Resolume Arena

1. Conecta el PC (o la tablet) y el equipo con Resolume a la **misma red**. Mejor cable
   Ethernet o Wi-Fi 5 GHz; evita redes de invitados con aislamiento de clientes.
2. Arranca Visual Lab y comprueba que la barra de estado dice **«NDI: emitiendo · Visual Lab
   (PC)»** (o Android).
3. En Resolume abre la pestaña **Sources**; en la lista aparecerá la fuente NDI. Arrástrala a
   una celda o capa como cualquier clip.
4. Si hay varios receptores, la barra de estado indica cuántos están conectados.
5. Firewall de Windows: permite `VisualLab.exe` en redes privadas.

Resolume **no acepta SRT de forma nativa**; sus entradas de red son NDI (y Spout/Syphon en el
mismo equipo). Visual Lab publica por NDI, que es lo que Resolume consume directamente.

---

## 8. Actualizaciones

- Al abrir la app, a los ~3 segundos se consulta la API pública de GitHub Releases del
  repositorio (`byKarpe/VisualLab`) si la opción **«Buscar actualizaciones al iniciar»** está
  activada (se puede desactivar desde la interfaz o con `VISUALLAB_NO_UPDATE_CHECK=1`).
- Se ignoran borradores y versiones preliminares; se elige la versión más alta posterior a la
  instalada y se prefiere el paquete de Windows.
- Si hay novedad: botón en la barra de estado + tarjeta en **Salida** con notas, descarga y
  enlace a la release. La descarga se abre en el navegador; **no hay autoinstalación** y solo
  se aceptan URLs del repositorio oficial `github.com/byKarpe/VisualLab`.
- También puedes comprobarlo manualmente con **«Buscar actualizaciones»** o
  `--check-updates`.
- Para publicar una versión: actualiza la versión en `Cargo.toml`, haz commit y empuja la
  etiqueta `vX.Y.Z`. El workflow de release compila el PC y empaqueta también el código
  Android en un ZIP; la release nueva aparece automáticamente a los usuarios.

---

## 9. Solución de problemas

| Problema | Solución |
| --- | --- |
| «NDI: no disponible · No se encontró el runtime NDI 6…» | Instala NDI Tools/Runtime o define `VISUALLAB_NDI_LIBRARY` con la ruta explícita al `Processing.NDI.Lib.x64.dll`. |
| Resolume no ve la fuente NDI | Misma red y rango IP; firewall permitiendo `VisualLab.exe`; NDI Access Manager para elegir la interfaz de red; evita Wi-Fi con aislamiento de clientes. |
| La fuente aparece «Offline» o 0×0 en Resolume | Suele ser un desajuste de IP/red entre equipos; desactiva adaptadores sobrantes o usa IPs manuales en el mismo rango. |
| El humo no se ve | Sube «Densidad», pinta arrastrando sobre la vista previa y comprueba que no esté pulsado «Limpiar humo»; en Android, sube la Densidad y arrastra el dedo. |
| Va lento en una tablet o PC modesto | Usa 1280×720, sube el tamaño de píxel (bloques más grandes), baja la intensidad de lluvia o el tamaño de la ventana. |
| Android: NDI no disponible | El proyecto se compiló sin `libndi.so` (ver `android/README.md`). La app sigue funcionando como vista previa. |
| Android: Resolume no descubre la fuente | Misma red, multicast permitido (la app adquiere `MulticastLock`), tablet real (el emulador suele fallar), permisos de red. |
| No aparecen actualizaciones | Sin conexión o la API de GitHub no responde; el error se muestra en la tarjeta «Actualizaciones». |

---

## 10. Privacidad

Visual Lab no recopila ni envía datos personales. Las únicas conexiones de red son: la
consulta pública de releases de GitHub para comprobar actualizaciones y el tráfico NDI en la
red local.
