# Changelog — Visual Lab

Todos los cambios relevantes de **Visual Lab** (*byKarpe´s Projects*, Open Source under MIT License).

---

## [v0.4.0] — 2027-01-01

### Soporte multiplataforma (Windows, Linux y macOS)
- **Linux (`x86_64`):** paquetes nativos generados automáticamente con GitHub Actions:
  - `VisualLab-0.4.0-linux-x86_64.tar.gz` (portable con lanzador `.desktop` e icono).
  - `VisualLab-0.4.0-linux-amd64.deb` (instalador para Debian / Ubuntu).
  - Detección de pantallas HDMI/DP mediante `xrandr` y rutas NDI estándar en Linux.
- **macOS (Apple Silicon `arm64`):** paquetes nativos generados automáticamente con GitHub Actions:
  - `VisualLab-0.4.0-macos-arm64.dmg` (instalador con bundle `VisualLab.app` e icono `.icns`).
  - `VisualLab-0.4.0-macos-arm64.tar.gz` (portable).
  - Detección de pantallas mediante `NSScreen`, rutas NDI para macOS y preferencias en `~/Library/Application Support/VisualLab/`.
- **Windows (`x64`):** instalador `VisualLab-0.4.0-Setup.exe` (Inno Setup 6) y paquete portable `VisualLab-0.4.0-win64.zip` compilados y atestados directamente desde GitHub Actions.
- **Build provenance (Rustyard):** todos los binarios y paquetes de Windows, Linux y macOS se compilan y atestan con `actions/attest-build-provenance` desde GitHub Actions para compatibilidad automática con **Rustyard**.

---

## [v0.3.0] — 2026-12-30

### Nuevos efectos y generadores en GPU
- **Generador de textos avanzado (`Texto`):**
  - 5 estilos visuales: **Cartel LED**, **Neón**, **Título**, **Onda** y **Glitch RGB**.
  - 5 modos de animación: **Deslizar**, **Fijo**, **Pulso**, **Onda** y **Rebote**.
  - Posición vertical ajustable, control de brillo/halo y **opacidad regulable del fondo de texto (`0 %` a `100 %`)** con acceso rápido para dejar las letras sin fondo.
- **Animaciones de logos (`Logo`):**
  - Carga independiente de logos (soporte completo de transparencia alfa en PNG/WebP) sobre cualquier capa visual.
  - 7 animaciones: **Fijo**, **Pulso**, **Flotar**, **Rotar 2D**, **Giro 3D**, **Rebote DVD** y **Glitch cromático**, además de escala, velocidad, posición X/Y, opacidad y brillo de borde.
- **Humo de colores mejorado (`Humo`):**
  - Emisión automática manos libres: **Manual**, **Bocanadas**, **Fuentes** y **Espiral**.
  - Nuevas paletas multicolor (**Arcoíris**, **Neón Cyber**, **Fuego** + colores planos) y control de **Vorticidad**.
- **Sistema de agua (`Agua`):**
  - Ondas con refracción sobre el fondo/pixel art, cáusticas luminosas animadas, nivel ajustable (hasta pantalla completa) con línea de oleaje y 4 paletas (**Océano**, **Turquesa**, **Neón**, **Cristal**).
- **Sistema de burbujas (`Burbujas`):**
  - Burbujas translúcidas ascendentes con efecto iridiscente y brillos especulares, con controles de intensidad, densidad, velocidad, tamaño y 5 paletas.
- **Fuego mejorado (`Fuego`):**
  - Chispas y brasas ascendentes regulables + nueva paleta **Violeta**.
- **FX Extra (`FX Extra`):**
  - **Aurora / Ondas de plasma** (3 paletas), **Túnel estelar / Warp 3D** (3 paletas) y **Caleidoscopio** radial en tiempo real (`4x`, `6x`, `8x`, `12x`).

### Nuevas salidas de vídeo
- **Salida virtual HDMI / DisplayPort:** detección automática de pantallas conectadas y ventana *Clean Feed* sin bordes ni interfaz en el monitor elegido (con opciones de pantalla completa, siempre encima y estirar, cierre rápido con `Esc`), ideal para captura por HDMI hacia otro PC cuando no hay NDI disponible.
- **Salida RTMP (OBS / Streaming):** emisor RTMP en hilo aparte mediante `ffmpeg` (H.264 `ultrafast` + `zerolatency` + pista AAC silenciosa) con servidor, clave opcional, bitrate configurable (1500–15000 kbps) y 30/60 fps. Comparte la lectura de GPU con NDI.

### Interfaz, marca e instalador
- **Splash Screen independiente:** se muestra centrado antes de abrir la ventana principal con el **nuevo logotipo de Visual Lab**, *byKarpe´s Projects* y *Open Source under MIT License.*.
- **Icono nativo del programa:** el nuevo logotipo está incrustado como icono de `VisualLab.exe` y de la ventana.
- **Sistema de temas estilo OSVJ + menú rápido `Temas ▾`:** 6 temas *Mac Seamless Glassmorphism* (**Mac Seamless**, **Cian Cyber**, **Escenario Carmesí**, **Esmeralda Matrix**, **Oro Solar** y **Estudio Grafito**) con persistencia automática en `%APPDATA%\VisualLab\settings.json` y fondo de lienzo adaptado al tema.
- **Versión bilingüe (Español / English):** cambio instantáneo desde la barra de estado (`ES` / `EN`), desde **Salida** o con `--lang en`.
- **Instalador para Windows (`VisualLab-0.3.0-Setup.exe`):** instalador moderno bilingüe (ES/EN) con Inno Setup 6, accesos directos opcionales y desinstalador limpio.

---

## [v0.2.0]

- Interfaz bilingüe inicial Español / English y `README.en.md`.
- Mejoras de seguridad en la carga del runtime NDI y comprobación de actualizaciones.

---

## [v0.1.0]

- Primera versión pública de **Visual Lab** para Windows (Rust + wgpu + egui) y Android (Kotlin + Compose + OpenGL ES 3.0).
- Pixel art desde imagen, simulación de fluidos 2D (humo), fuego procedural, cartel LED 5×7, lluvia digital estilo Matrix y salida NDI 6 para Resolume Arena.
