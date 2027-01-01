# Visual Lab

[Español](README.md) | **English**

[![CI](https://github.com/byKarpe/VisualLab/actions/workflows/ci.yml/badge.svg)](https://github.com/byKarpe/VisualLab/actions/workflows/ci.yml)
[![Latest Release v0.4.0](https://img.shields.io/badge/release-v0.4.0-C04BFF?style=flat)](https://github.com/byKarpe/VisualLab/releases/tag/v0.4.0)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Listed on Rustyard](https://rustyard.store/badge.svg)](https://rustyard.store/apps/visual-lab/)

**Visual Lab** (*byKarpe´s Projects*) is a real-time visual generator for VJ and live shows, designed to send its output to **Resolume Arena**, **OBS**, or another PC via **NDI**, **Virtual HDMI/DisplayPort clean feed**, or **RTMP**. Available for **Windows (PC)** and **Android (tablet)**, in **Spanish & English**, with an OSVJ-style *Mac Seamless UI* theme system.

> **New Release [v0.4.0](https://github.com/byKarpe/VisualLab/releases/tag/v0.4.0) (Windows, Linux & macOS):**
> Download the installer for **Windows (`Setup.exe`)**, **Linux (`.deb` / `.tar.gz`)**, or **macOS (`.dmg` / `.tar.gz`)**, and see all changes in [`CHANGELOG.md`](CHANGELOG.md).

## What's new in v0.3.0

- **Text generator** with 5 styles (*LED Sign*, *Neon*, *Title*, *Wave*, *Glitch RGB*), 5 animations, and adjustable **background opacity (`0%–100%`)**.
- **Animated logos** with transparent PNG support and 7 animations (*Static*, *Pulse*, *Float*, *Spin 2D*, *3D Flip*, *DVD Bounce*, *Glitch*).
- **Colored smoke fluid** with hands-free auto emission (*Puffs*, *Fountains*, *Spiral*), multi-color palettes, and vorticity control.
- **Water system** (refraction waves & caustics), **iridescent bubbles**, **fire with rising embers**, and **Extra FX** (*Aurora / Plasma*, *3D Starfield / Warp*, and *Kaleidoscope*).
- **Virtual HDMI / DisplayPort output** (borderless clean feed on any monitor) and **RTMP output** for OBS/streaming via `ffmpeg`.
- **Standalone Splash Screen** with new brand logo, **embedded `.exe` icon**, **6 OSVJ-style themes** with saved preferences, and **bilingual ES / EN UI**.

![Visual Lab full scene](docs/img/escena-completa.png)

## What the program does

A single composed scene published through one NDI source:

| Effect | What it does |
| --- | --- |
| **Image → Pixel art** | Loads an image (PNG/JPG/WebP/BMP) and turns it into pixel art with block size, color levels, Bayer dithering and color cycling. |
| **Smoke (fluid)** | Real 2D GPU fluid simulation: velocity, pressure, vorticity and advected dye with gradient shading. Paint by dragging the mouse or finger; Rainbow color or 6 flat colors. |
| **Fire** | Animated procedural fire rising from the bottom edge, with intensity, speed and 3 palettes (Classic, Green, Blue). |
| **LED sign** | User-typed text (up to 64 characters) in a 5×7 bitmap font, with round LEDs scrolling in a loop over a dark strip, LED marquee style. *(PC)* |
| **Digital rain** | Matrix-style glyph columns falling with a bright head and fading tail, with 3 palettes. *(PC)* |

Output: **NDI 6** (`Visual Lab (PC)` / `Visual Lab (Android)`), RGBA, 30 fps, 1280×720 or 1920×1080, with visible status in the interface (streaming, connected receivers, error).

## Platforms

- **Windows 10/11 x64** — Rust + wgpu (GPU) + egui. Portable `VisualLab.exe` binary.
- **Android 8.1+ (tablet, landscape preferred)** — Kotlin + Jetpack Compose + OpenGL ES 3.0, with NDI output through JNI. Source code in [`android/`](android/).

## Download and install

Download the latest version from **[GitHub Releases](https://github.com/byKarpe/VisualLab/releases)**:

- **PC:** `VisualLab-<version>-win64.zip` → unzip and run `VisualLab.exe`.
- **Android:** `VisualLab-<version>-android-src.zip` (source code) or the [`android/`](android/) folder in the repository → open it in Android Studio, build and install on the tablet. Instructions in [`android/README.md`](android/README.md).

> **NDI runtime:** not included in packages because it is proprietary software from Vizrt.
> On Windows install **NDI Tools / NDI Runtime** (free at `ndi.video`). The app looks
> first at those standard installations; if the runtime is in another folder, explicitly set
> `VISUALLAB_NDI_LIBRARY` to the DLL path. A DLL placed next to the executable is not loaded
> automatically. Without the runtime, the app still works as a local preview. On Android add
> the NDI SDK for Android when building (see [`android/README.md`](android/README.md)).

## Quick start (PC)

1. Run `VisualLab.exe` (also accepts an image argument: `VisualLab.exe photo.png`).
2. **Image** tab → **«Load image…»** to enable pixel art.
3. **Pixel Art**: adjust pixel size, colors, dithering and color cycling.
4. **Smoke**: drag the mouse over the preview to paint fluid; enable **«Follow cursor»**
   so the smoke follows the mouse without clicking.
5. **Fire**, **LED text** and **Rain**: enable and adjust each effect to taste.
6. **Output**: choose 1280×720 or 1920×1080 and press **Start NDI** (for safety NDI starts stopped).
7. In **Resolume Arena** add an NDI source and choose **Visual Lab (PC)**.

## Quick start (Android)

1. Open `android/` in Android Studio, build and install on the tablet (or install the APK you generate).
2. Choose an image from the gallery, adjust pixel art and paint smoke by dragging your finger over the preview; add fire if you want.
3. In **Output** choose the resolution and check NDI status.
4. In Resolume Arena (same Wi-Fi/Ethernet network) choose the source **Visual Lab (Android)**.

## Connecting to Resolume Arena

1. Resolume and the device running Visual Lab must be **on the same network** (preferably Ethernet or 5 GHz Wi-Fi; avoid networks with client isolation).
2. In Resolume open the **Sources** tab and drag the NDI source (`Visual Lab (PC)` or `Visual Lab (Android)`) to a cell.
3. If it does not appear: check the firewall, that NDI is "streaming" in Visual Lab and that both machines are in the same IP range. On Windows, NDI Access Manager lets you choose the network interface.

## Updates

Visual Lab uses the **same scheme as OSVJ**:

- On startup (after ~3 s) public GitHub releases are checked in the background if the **«Check for updates on startup»** option is enabled in the **«Updates»** card. It can be disabled from the interface or with `VISUALLAB_NO_UPDATE_CHECK=1`.
- If a newer version exists, a **«Update vX.Y.Z»** button appears in the status bar and the **«Updates»** card in the Output tab shows notes, direct download and release link. There is also a manual **«Check for updates»** button.
- Downloads open in the browser: there is no auto-install, and only official GitHub repository URLs are accepted.
- To publish a version: update `Cargo.toml`, commit and push the `vX.Y.Z` tag (`git tag vX.Y.Z && git push origin vX.Y.Z`). The `.github/workflows/release.yml` workflow builds on Windows, packages the PC ZIP and Android source, and creates the GitHub release with build attestation.
- Manual check from console: `cargo run -- --check-updates`.

## Documentation

- [`docs/GUIA_USUARIO.md`](docs/GUIA_USUARIO.md) — complete user guide (Spanish): installation, interface, every effect, shortcuts and controls, Android, Resolume, updates and troubleshooting.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) — project roadmap and planned improvements.
- [`android/README.md`](android/README.md) — Android app: build, NDI and structure.

## Repository structure

```text
src/                    Windows app in Rust (wgpu + egui)
  main.rs               startup, --selftest, --probe-ndi, --check-updates, --version
  app.rs                Mac Seamless interface and state
  i18n.rs               Spanish/English localization and selector
  render.rs             wgpu engine: scene, uniforms, CPU readback
  fluid.rs              2D GPU fluid simulation (smoke)
  pointer.rs            pointer tracking → fluid splats
  font.rs               5×7 bitmap font for the LED sign
  ndi.rs                NDI sender on a separate thread
  update.rs             GitHub Releases update check
  selftest.rs           headless self-test
  theme.rs              Mac Seamless visual tokens
  shaders/              scene.wgsl (scene) and fluid.wgsl (fluids)
android/                Android app (Kotlin + Compose + OpenGL ES 3.0)
docs/                   User guide, roadmap and images
.github/workflows/      CI and release publishing
```

## Building from source (PC)

Requires Rust 1.88+ (the repo pins 1.100.0 in `rust-toolchain.toml`).

```powershell
cargo run --release                             # opens the app
cargo test                                      # unit tests
cargo run -- --selftest                         # headless GPU render + PNG in dist/
cargo run -- --probe-ndi                        # checks NDI runtime and source
cargo run -- --check-updates                    # checks GitHub releases
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build --release                           # target\release\VisualLab.exe
```

`--selftest` prints the GPU used, confirms that fluid, fire, LED sign and rain modify the scene and saves sample PNGs in `dist/`.

## Credits and license

- Code under **MIT** (see [`LICENSE`](LICENSE)), same as OSVJ. Author: Emiliano (byKarpe).
- Smoke implements the classic GPU fluid simulation algorithm popularized by [WebGL-Fluid-Simulation](https://github.com/PavelDoGreat/WebGL-Fluid-Simulation) by Pavel Dobryakov (MIT); this repository's implementation is its own (Rust/wgpu and OpenGL ES).
- The **NDI** runtime and SDK are property of Vizrt and governed by their own license; they are not included in this repository or in release packages.
