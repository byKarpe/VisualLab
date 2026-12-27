# Visual Lab para Android

App de tablet (Android 8.1+, preferentemente horizontal) que genera visuales en tiempo real y
los publica como fuente **NDI** para **Resolume Arena**. Interfaz en español con el estándar
visual *Mac Seamless UI* de OSVJ.

## Qué incluye

- **Imagen:** elegir una foto de la galería (selector del sistema, sin permisos de
  almacenamiento); se reduce a 2048 px como máximo.
- **Píxel Art:** tamaño de píxel (1–32), niveles de color (2–16), trama Bayer y ciclo de color.
- **Humo:** simulación de fluidos 2D real en OpenGL ES 3.0; se pinta arrastrando el dedo sobre
  la vista previa (solo el primer dedo); color Arcoíris o 6 colores planos; tamaño de pincel,
  densidad y duración; «Limpiar humo».
- **Fuego:** procedural desde el borde inferior con intensidad, velocidad y paletas
  Clásico/Verde/Azul.
- **Salida:** 1280×720 o 1920×1080 a 30 fps; fuente NDI **Visual Lab (Android)**; estado de
  NDI e interruptor para iniciar/detener.

> El cartel LED y la lluvia digital ya están en la versión de PC; su llegada a Android está
> prevista en la hoja de ruta ([`../docs/ROADMAP.md`](../docs/ROADMAP.md)).

## Requisitos para compilar

- Android Studio reciente (AGP 9.2, Kotlin 2.2, Compose BOM 2026.02).
- Android SDK con **compileSdk 37**; la app usa `minSdk 27` y `targetSdk 36`.
- Para activar NDI: **NDK + CMake 3.22.1** y el **NDI SDK for Android** (se descarga aparte
  desde `ndi.video`, aceptando la licencia de Vizrt).

## Compilar e instalar

1. Abre esta carpeta (`android/`) en Android Studio.
2. Espera la sincronización de Gradle y pulsa **Run ▶** con la tablet conectada por USB
   (depuración USB activada) o genera un APK con:

   ```powershell
   .\gradlew.bat assembleDebug
   ```

   El APK queda en `app\build\outputs\apk\debug\app-debug.apk`.
3. Pruebas unitarias de la lógica del puntero:

   ```powershell
   .\gradlew.bat testDebugUnitTest
   ```

## Activar NDI (opcional)

El proyecto compila y funciona **sin** el SDK NDI (solo vista previa): `app/build.gradle.kts`
detecta si existe `app/src/main/jniLibs/<abi>/libndi.so` y solo entonces activa el puente
nativo. Para habilitar la salida NDI:

1. Instala el **NDI SDK for Android** desde `ndi.video` y acepta su licencia.
2. Copia las cabeceras del SDK a `app/src/main/cpp/Include/` (por ejemplo
   `Processing.NDI.Lib.h`, `Processing.NDI.Send.h`, `Processing.NDI.structs.h`, etc.).
3. Copia `libndi.so` de cada ABI que quieras soportar a
   `app/src/main/jniLibs/<abi>/libndi.so` (por ejemplo `arm64-v8a`, que es la ABI de la
   mayoría de tablets actuales; también puedes añadir `armeabi-v7a` y `x86_64`).
4. Vuelve a sincronizar/compilar: Gradle detectará las librerías, compilará
   `app/src/main/cpp/ndi_bridge.cpp` con CMake y la tarjeta **Salida** mostrará la fuente
   `Visual Lab (Android)`.

Notas importantes:

- Las cabeceras y `libndi.so` son software propietario de Vizrt: **no se incluyen en este
  repositorio** y están ignorados por `.gitignore`; no los subas a un repositorio público.
- Según los términos de Vizrt, Android puede requerir una licencia comercial de NDI para
  distribuir la app con NDI activado; verifica la licencia antes de publicar un APK.
- Sin NDI la app muestra «NDI: no disponible · SDK NDI de Android no incluido» y el resto de
  funciones (pixel art, humo, fuego) funciona completa.

## Uso con Resolume Arena

1. Tablet y PC con Resolume en la misma red Wi-Fi/Ethernet (mejor 5 GHz o adaptador USB-C
   Ethernet; el emulador Android suele fallar con la difusión mDNS).
2. La app mantiene la pantalla encendida y adquiere un `MulticastLock` para el descubrimiento
   NDI; concede permisos de red si el sistema los pide.
3. En Resolume, pestaña **Sources** → elige **Visual Lab (Android)**.

## Estructura

```text
app/src/main/java/com/visuallab/app/
  MainActivity.kt          pantalla completa, inmersivo, NsdManager, MulticastLock, selector de imagen
  ui/Theme.kt              tokens visuales Mac Seamless
  ui/VisualLabScreen.kt    diseño: fondo, barra superior, riel, vista previa 16:9, controles, estado
  ui/Controls.kt           tarjetas de cristal, botones cápsula, acción primaria, chips de color
  ui/Icons.kt              iconos vectoriales del riel
  state/LabParams.kt       parámetros y opciones de la app
  render/GlRenderer.kt     renderizador OpenGL ES 3.0: FBOs, pases, blit y lectura para NDI
  render/FluidSim.kt       simulación de fluidos (velocidad, presión, vorticidad, colorante)
  render/PointerTracker.kt seguimiento del dedo → splats
  render/Shaders.kt        shaders GLSL ES 3.0 (escena, fluidos y blit)
  ndi/NdiBridge.kt         puente JNI con libndi.so
  ndi/NdiSenderService.kt  emisor NDI en hilo aparte
app/src/main/cpp/          CMakeLists.txt y ndi_bridge.cpp (puente C++ con NDI)
app/src/test/              pruebas JUnit de PointerTracker
```

## Licencia

Código bajo **MIT** (ver [`../LICENSE`](../LICENSE)). El SDK/runtime NDI es propiedad de
Vizrt y se rige por su propia licencia.
