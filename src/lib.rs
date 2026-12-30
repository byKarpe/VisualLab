//! Visual Lab: generador de visuales interactivos (pixel art, humo de colores,
//! fuego, agua, burbujas, textos, animaciones de logos y FX) con salida NDI,
//! HDMI/DP y RTMP.
//!
//! Estándar visual: Mac Seamless UI de OSVJ (ver [`theme`]).

pub mod app;
pub mod display;
pub mod fluid;
pub mod font;
pub mod i18n;
pub mod ndi;
pub mod pointer;
pub mod render;
pub mod rtmp;
pub mod selftest;
pub mod settings;
pub mod splash;
pub mod theme;
pub mod update;

pub use app::{APP_NAME, APP_VERSION, MIN_WINDOW, VisualLabApp};
