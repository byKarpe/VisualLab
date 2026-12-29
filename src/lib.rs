//! Visual Lab: generador de visuales interactivos (pixel art, fluido de humo y
//! fuego) con salida NDI para Resolume Arena.
//!
//! Estándar visual: Mac Seamless UI de OSVJ (ver [`theme`]).

pub mod app;
pub mod fluid;
pub mod font;
pub mod i18n;
pub mod ndi;
pub mod pointer;
pub mod render;
pub mod selftest;
pub mod theme;
pub mod update;

pub use app::{APP_NAME, APP_VERSION, MIN_WINDOW, VisualLabApp};
