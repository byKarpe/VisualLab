# Futuro y mejoras previstas — Visual Lab

Visual Lab es un proyecto abierto (MIT). Esta hoja de ruta recoge ideas y mejoras para las
próximas versiones; el orden es orientativo y puede cambiar según el uso en directo.

## Estado actual (v0.1.x)

- **PC (Windows):** pixel art desde imagen, humo por simulación de fluidos 2D en GPU, fuego
  procedural, cartel LED deslizante, lluvia digital tipo Matrix, salida NDI a 1280×720 o
  1920×1080, interfaz Mac Seamless y actualizaciones vía GitHub Releases.
- **Android:** pixel art, humo por fluidos, fuego y salida NDI (fuente `Visual Lab (Android)`).

## Corto plazo

### Android a la par que PC
- Llevar a Android el **cartel LED** (fuente 5×7, texto editable y desplazamiento en bucle) y
  la **lluvia digital** con sus paletas.
- Comprobación de actualizaciones en Android con el mismo esquema de GitHub Releases.
- Guardar los ajustes de la sesión (color, parámetros, resolución) al cerrar la app.

### Efectos y fluido
- Control de **opacidad/mezcla por efecto** para combinar capas con más control.
- Más paletas y opciones del fluido: fuerza de vorticidad, velocidad, disipación y resolución
  de simulación/colorante (calidad ajustable según la GPU).
- **Texto LED** con varias líneas, desplazamiento vertical y más juegos de caracteres.
- **Lluvia** con densidad por columnas y glifos personalizados.

### Control en directo
- Atajos de teclado para cambiar de efecto y activar/desactivar capas.
- Modo pantalla completa para la vista previa.
- Botón de pánico / negro en la salida.

## Medio plazo

### Más efectos visuales
- **Plasma** clásico de demoscene con paletas.
- **Túnel / campo de estrellas** (warp) en perspectiva.
- **Caleidoscopio** y **ondas de agua** sobre la imagen pixel art.
- **Retro sun / rejilla synthwave** procedural.
- Efectos **reactivos al audio** (espectro y detección de beat) usando micrófono o entrada de
  línea en Android y PC.

### Salidas e integración
- **NDI HX / modo de bajo ancho de banda** para redes Wi-Fi congestionadas.
- **Spout (Windows)** para compartir textura localmente con menor latencia en el mismo PC.
- **Grabación de la salida** a MP4 (con `ffmpeg`) para guardar sesiones.
- **Múltiples fuentes NDI** (una por efecto o escena) para Resolume.
- **SRT/RTMP opcional** como extra para enviar a equipos remotos mediante un puente
  (`ffmpeg`/MediaMTX → NDI/Spout), ya que Resolume no consume SRT de forma nativa.

### Sesiones y presets
- Guardar y cargar **proyectos de Visual Lab** (efectos activos, parámetros, imagen de fondo,
  resolución).
- **Presets por efecto** y banco de colores favoritos.
- Deshacer/rehacer cambios de parámetros.

### Control externo
- **MIDI y OSC** (como en OSVJ) para disparar efectos y mover parámetros desde controladores.
- **Mando remoto web** desde el móvil u otra tablet (cambiar efectos, colores y opacidad).
- Sincronización con **BPM / tap tempo** para animar el ciclo de color y la lluvia.

## Largo plazo

- **iOS / iPadOS** y soporte de más plataformas de escritorio.
- **Instalador MSI/Inno** para Windows y actualización asistida (descarga y reemplazo del
  ejecutable) manteniendo siempre la comprobación de GitHub Releases.
- **Firma de código** de los ejecutables y publicación de APK Android en Releases cuando la
  licencia del SDK NDI lo permita.
- **Internacionalización** (inglés) y mejoras de accesibilidad.
- **Plugins declarativos** de efectos para ampliar la biblioteca sin tocar el núcleo.

## Cómo contribuir

Las propuestas y errores se pueden reportar en
[GitHub Issues](https://github.com/byKarpe/VisualLab/issues). El código es MIT; las
contribuciones son bienvenidas siguiendo el estilo y las pruebas existentes (`cargo test`,
`cargo clippy`, `cargo fmt` en PC; pruebas JUnit en Android).
