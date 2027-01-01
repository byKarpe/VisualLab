# Visual Lab

**Español** | [English](README.en.md)

[![CI](https://github.com/byKarpe/VisualLab/actions/workflows/ci.yml/badge.svg)](https://github.com/byKarpe/VisualLab/actions/workflows/ci.yml)
[![Último Release v0.4.0](https://img.shields.io/badge/release-v0.4.0-C04BFF?style=flat)](https://github.com/byKarpe/VisualLab/releases/tag/v0.4.0)
[![Licencia: MIT](https://img.shields.io/badge/licencia-MIT-blue.svg)](LICENSE)
[![Listed on Rustyard](https://rustyard.store/badge.svg)](https://rustyard.store/apps/visual-lab/)
[![Rustyard crew: Deckhand](https://rustyard.store/crew/deckhand.svg)](https://github.com/rustyardorg/rustyard/pulls?q=is%3Apr+is%3Amerged+author%3AbyKarpe)

**Visual Lab** (*byKarpe´s Projects*) es un generador de visuales en tiempo real para VJ y directo,
pensado para enviar su salida a **Resolume Arena**, **OBS** u otro equipo mediante **NDI**,
**salida virtual HDMI/DisplayPort** o **RTMP**. Disponible para **Windows (PC)** y **Android
(tablet)**, en **Español e Inglés**, con sistema de temas *Mac Seamless UI* al estilo OSVJ.

> **Nuevo Release [v0.4.0](https://github.com/byKarpe/VisualLab/releases/tag/v0.4.0) (Windows, Linux y macOS):**
> Descarga el instalador para **Windows (`Setup.exe`)**, **Linux (`.deb` / `.tar.gz`)** o **macOS (`.dmg` / `.tar.gz`)**, y consulta el detalle completo de novedades en [`CHANGELOG.md`](CHANGELOG.md).

![Escena completa de Visual Lab](docs/img/escena-completa.png)

## Novedades en v0.3.0

- **Generador de textos** con 5 estilos (*Cartel LED*, *Neón*, *Título*, *Onda*, *Glitch RGB*), 5 animaciones y **opacidad de fondo regulable (`0 %–100 %`)**.
- **Animaciones de logos** con soporte de PNG transparente y 7 modos (*Fijo*, *Pulso*, *Flotar*, *Rotar 2D*, *Giro 3D*, *Rebote DVD*, *Glitch*).
- **Humo de colores** con emisión automática (*Bocanadas*, *Fuentes*, *Espiral*), paletas multicolor y control de vorticidad.
- **Sistema de agua** (ondas, refracción y cáusticas), **sistema de burbujas iridiscentes**, **fuego con chispas** y **FX Extra** (*Aurora / Plasma*, *Túnel estelar / Warp* y *Caleidoscopio*).
- **Salida virtual HDMI / DisplayPort** (*Clean Feed* sin bordes en el monitor seleccionado) y **salida RTMP** para OBS o servidores de streaming vía `ffmpeg`.
- **Splash Screen independiente** con nuevo logotipo, **icono nativo del `.exe`**, **menú de 6 temas estilo OSVJ** con guardado automático y **soporte bilingüe Español / English**.

Ver todas las notas de la versión en [`CHANGELOG.md`](CHANGELOG.md).

## Qué hace el programa

Una sola escena compuesta en GPU que se publica simultáneamente por **NDI**, **HDMI/DP** y **RTMP**:

| Efecto | Qué hace |
| --- | --- |
| **Imagen → Pixel art** | Carga una imagen (PNG/JPG/WebP/BMP) y la convierte en pixel art con tamaño de bloque, niveles de color, trama Bayer y ciclo de color. |
| **Logo animado** | Carga un logo (recomendado PNG transparente) con 7 animaciones, escala, posición, opacidad y brillo de borde. *(PC)* |
| **Generador de textos** | Texto en 5 estilos (*LED*, *Neón*, *Título*, *Onda*, *Glitch*), 5 animaciones, posición vertical y opacidad de fondo ajustable. *(PC)* |
| **Humo de colores** | Simulación de fluidos 2D real en GPU: pintado con ratón/dedo o emisión automática (*Bocanadas*, *Fuentes*, *Espiral*), vorticidad y paletas multicolor. |
| **Fuego + chispas** | Fuego procedural animado con brasas ascendentes, intensidad, velocidad y 4 paletas (*Clásico*, *Verde*, *Azul*, *Violeta*). |
| **Sistema de agua** | Ondas de refracción sobre la escena, cáusticas luminosas, nivel ajustable y 4 paletas. *(PC)* |
| **Sistema de burbujas** | Burbujas translúcidas iridiscentes ascendentes con densidad, tamaño, velocidad y 5 paletas. *(PC)* |
| **Lluvia digital** | Columnas de glifos estilo Matrix que caen con cabeza brillante y cola que se desvanece, con 3 paletas. *(PC)* |
| **FX Extra** | *Aurora / Ondas de plasma*, *Túnel estelar / Warp 3D* y *Caleidoscopio* radial en tiempo real. *(PC)* |

Salidas: **NDI 6** (`Visual Lab (PC)` / `Visual Lab (Android)`), **Salida virtual HDMI / DP**
(*Clean Feed* a velocidad nativa GPU) y **RTMP** (H.264 baja latencia para OBS/streaming), en
1280×720 o 1920×1080.

## Plataformas

- **Windows 10/11 x64** — Rust + wgpu (GPU) + egui. Binario portable `VisualLab.exe`.
- **Android 8.1+ (tablet, preferentemente horizontal)** — Kotlin + Jetpack Compose + OpenGL ES
  3.0, con salida NDI mediante JNI. Código fuente en [`android/`](android/).

## Descargar e instalar

Descarga la última versión (**[v0.4.0](https://github.com/byKarpe/VisualLab/releases/tag/v0.4.0)**) desde **[GitHub Releases](https://github.com/byKarpe/VisualLab/releases)**:

- **Windows (Instalador recomendado):** `VisualLab-0.4.0-Setup.exe` (o portable `VisualLab-0.4.0-win64.zip`).
- **Linux (`x86_64`):** `VisualLab-0.4.0-linux-amd64.deb` (Debian/Ubuntu) o `VisualLab-0.4.0-linux-x86_64.tar.gz` (portable).
- **macOS (Apple Silicon `arm64`):** `VisualLab-0.4.0-macos-arm64.dmg` (`VisualLab.app`) o `VisualLab-0.4.0-macos-arm64.tar.gz`.
- **Android:** `VisualLab-0.4.0-android-src.zip` (código fuente) o la carpeta [`android/`](android/)
  del repositorio → ábrelo en Android Studio, compila e instala en la tablet.
  Instrucciones en [`android/README.md`](android/README.md).

> **Runtime NDI:** no se incluye en los paquetes porque es software propietario de Vizrt.
> En Windows instala **NDI Tools / NDI Runtime** (gratuito en `ndi.video`) o copia
> `Processing.NDI.Lib.x64.dll` junto a `VisualLab.exe` (o define la variable
> `VISUALLAB_NDI_LIBRARY` con la ruta al DLL). Si no hay runtime, la app funciona igualmente
> como vista previa local. En Android hay que añadir el SDK NDI for Android al compilar
> (ver [`android/README.md`](android/README.md)).

## Inicio rápido (PC)

1. Ejecuta `VisualLab.exe` (también acepta una imagen por argumento: `VisualLab.exe foto.png`).
2. Pestaña **Imagen** → **«Cargar imagen…»** para activar el pixel art.
3. **Píxel Art**: ajusta tamaño de píxel, colores, trama y ciclo de color.
4. **Humo**: arrastra el ratón sobre la vista previa para pintar fluido; activa **«Seguir cursor»**
   para que el humo acompañe al ratón sin pulsar.
5. **Fuego**, **Texto LED** y **Lluvia**: activa y ajusta cada efecto a tu gusto.
6. **Salida**: elige 1280×720 o 1920×1080; NDI se inicia automáticamente.
7. En **Resolume Arena** añade una fuente NDI y elige **Visual Lab (PC)**.

## Inicio rápido (Android)

1. Abre `android/` en Android Studio, compila e instala en la tablet (o instala el APK que
   generes).
2. Elige una imagen de la galería, ajusta el pixel art y pinta humo arrastrando el dedo sobre
   la vista previa; añade fuego si quieres.
3. En **Salida** elige la resolución y comprueba el estado de NDI.
4. En Resolume Arena (misma red Wi-Fi/ Ethernet) elige la fuente **Visual Lab (Android)**.

## Conectar con Resolume Arena

1. Resolume y el dispositivo que ejecuta Visual Lab deben estar **en la misma red** (mejor
   Ethernet o Wi-Fi 5 GHz; evita redes con aislamiento de clientes).
2. En Resolume abre la pestaña **Sources** y arrastra la fuente NDI
   (`Visual Lab (PC)` o `Visual Lab (Android)`) a una celda.
3. Si no aparece: comprueba el firewall, que NDI esté «emitiendo» en Visual Lab y que ambos
   equipos estén en el mismo rango de IP. En Windows, NDI Access Manager permite elegir la
   interfaz de red.

## Actualizaciones

Visual Lab usa el **mismo esquema que OSVJ**:

- Al abrir la app (a los ~3 s) se consultan las releases públicas de GitHub en segundo plano.
- Si hay una versión más nueva, aparece un botón **«Actualización vX.Y.Z»** en la barra de
  estado y la tarjeta **«Actualizaciones»** en la pestaña Salida, con notas, descarga directa y
  enlace a la release. También hay un botón manual **«Buscar actualizaciones»**.
- La descarga se abre en el navegador: no hay autoinstalación.
- Para publicar una versión: actualiza `Cargo.toml`, haz commit y empuja la etiqueta `vX.Y.Z`
  (`git tag vX.Y.Z && git push origin vX.Y.Z`). El workflow `.github/workflows/release.yml`
  compila en Windows, empaqueta el ZIP del PC y el código Android, y crea la release en GitHub.
- Comprobación manual desde consola: `cargo run -- --check-updates`.

## Documentación

- [`docs/GUIA_USUARIO.md`](docs/GUIA_USUARIO.md) — guía de usuario completa: instalación,
  interfaz, cada efecto, atajos y controles, Android, Resolume, actualizaciones y solución de
  problemas.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) — futuro del proyecto y mejoras previstas.
- [`android/README.md`](android/README.md) — app Android: compilación, NDI y estructura.

## Estructura del repositorio

```text
src/                    App Windows en Rust (wgpu + egui)
  main.rs               arranque, --selftest, --probe-ndi, --check-updates
  app.rs                interfaz Mac Seamless y estado
  render.rs             motor wgpu: escena, uniforms, lectura a CPU
  fluid.rs              simulación de fluidos 2D en GPU (humo)
  pointer.rs            seguimiento del puntero → splats del fluido
  font.rs               fuente bitmap 5×7 del cartel LED
  ndi.rs                emisor NDI en hilo aparte
  update.rs             comprobación de actualizaciones en GitHub Releases
  selftest.rs           autodiagnóstico sin ventana
  theme.rs              tokens visuales Mac Seamless
  shaders/              scene.wgsl (escena) y fluid.wgsl (fluidos)
android/                App Android (Kotlin + Compose + OpenGL ES 3.0)
docs/                   Guía de usuario, hoja de ruta e imágenes
.github/workflows/      CI y publicación de releases
```

## Compilar desde el código (PC)

Requiere Rust 1.88+ (el repo fija 1.100.0 en `rust-toolchain.toml`).

```powershell
cargo run --release                             # abre la app
cargo test                                      # pruebas unitarias
cargo run -- --selftest                         # render GPU sin ventana + PNG en dist/
cargo run -- --probe-ndi                        # comprueba runtime y fuente NDI
cargo run -- --check-updates                    # comprueba releases en GitHub
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build --release                           # target\release\VisualLab.exe
```

`--selftest` imprime la GPU usada, confirma que fluido, fuego, cartel LED y lluvia modifican la
escena y guarda PNG de muestra en `dist/`.

## Créditos y licencia

- Código bajo **MIT** (ver [`LICENSE`](LICENSE)), igual que OSVJ. Autor: Emiliano (byKarpe).
- El humo implementa el algoritmo clásico de simulación de fluidos en GPU popularizado por
  [WebGL-Fluid-Simulation](https://github.com/PavelDoGreat/WebGL-Fluid-Simulation) de Pavel
  Dobryakov (MIT); la implementación de este repositorio es propia (Rust/wgpu y OpenGL ES).
- El runtime y el SDK de **NDI** son propiedad de Vizrt y se rigen por su propia licencia; no
  se incluyen en este repositorio ni en los paquetes de release.
