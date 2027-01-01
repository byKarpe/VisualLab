//! Persistencia ligera de preferencias de usuario (tema e idioma) en JSON.

use crate::i18n::Language;
use crate::theme::ThemePreset;
use std::fs;
use std::path::PathBuf;

/// Preferencias guardadas entre sesiones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppSettings {
    /// Tema visual preferido.
    pub theme: ThemePreset,
    /// Idioma preferido.
    pub lang: Language,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemePreset::MacSeamless,
            lang: Language::Es,
        }
    }
}

/// Ruta del archivo de preferencias del usuario.
fn settings_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return Some(
                PathBuf::from(appdata)
                    .join("VisualLab")
                    .join("settings.json"),
            );
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return Some(
                PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("VisualLab")
                    .join("settings.json"),
            );
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
            && !xdg.trim().is_empty()
        {
            return Some(PathBuf::from(xdg).join("visuallab").join("settings.json"));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return Some(
            PathBuf::from(home)
                .join(".config")
                .join("visuallab")
                .join("settings.json"),
        );
    }
    None
}

/// Carga las preferencias guardadas (o devuelve valores por defecto si no existen).
#[must_use]
pub fn load() -> AppSettings {
    let Some(path) = settings_path() else {
        return AppSettings::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return AppSettings::default();
    };
    parse_settings(&raw)
}

/// Guarda las preferencias del usuario en disco (ignora errores silenciosamente).
pub fn save(settings: AppSettings) {
    let Some(path) = settings_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let payload = serialize_settings(settings);
    let _ = fs::write(path, payload);
}

/// Serializa las preferencias a JSON legible.
#[must_use]
pub fn serialize_settings(settings: AppSettings) -> String {
    serde_json::json!({
        "theme": settings.theme.id(),
        "lang": settings.lang.code().to_ascii_lowercase(),
    })
    .to_string()
}

/// Parsea preferencias desde JSON.
#[must_use]
pub fn parse_settings(raw: &str) -> AppSettings {
    let mut out = AppSettings::default();
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return out;
    };
    if let Some(theme_id) = val.get("theme").and_then(serde_json::Value::as_str)
        && let Some(preset) = ThemePreset::from_id(theme_id)
    {
        out.theme = preset;
    }
    if let Some(lang_str) = val.get("lang").and_then(serde_json::Value::as_str)
        && let Some(lang) = Language::from_arg(lang_str)
    {
        out.lang = lang;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_settings_preserves_theme_and_language() {
        let original = AppSettings {
            theme: ThemePreset::ObsidianCyber,
            lang: Language::En,
        };
        let json = serialize_settings(original);
        let parsed = parse_settings(&json);
        assert_eq!(parsed, original);
    }

    #[test]
    fn invalid_json_falls_back_to_defaults() {
        assert_eq!(parse_settings("not json"), AppSettings::default());
    }
}
