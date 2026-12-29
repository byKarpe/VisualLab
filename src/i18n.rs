//! Localización ES/EN de la interfaz de Visual Lab.
//!
//! `t("...")` traduce literales estáticos y `trf!` traduce cadenas
//! formateadas. El idioma se guarda en `settings.json` junto al resto de
//! preferencias.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

/// Idiomas disponibles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// Español (por defecto).
    #[default]
    Es,
    /// English.
    En,
}

impl Language {
    /// Detecta el idioma del sistema o de las variables de entorno.
    #[must_use]
    pub fn detect() -> Self {
        for variable in ["VISUALLAB_LANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(value) = std::env::var(variable) {
                let lower = value.trim().to_ascii_lowercase();
                if lower.starts_with("es") {
                    return Self::Es;
                }
                if lower.starts_with("en") {
                    return Self::En;
                }
            }
        }
        if let Some(locale) = sys_locale::get_locale() {
            let lower = locale.to_ascii_lowercase();
            if lower.starts_with("es") {
                return Self::Es;
            }
            if lower.starts_with("en") {
                return Self::En;
            }
        }
        Self::Es
    }

    /// Código corto para la interfaz (`ES` / `EN`).
    #[must_use]
    pub const fn badge(self) -> &'static str {
        match self {
            Self::Es => "ES",
            Self::En => "EN",
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Idioma activo.
#[must_use]
pub fn language() -> Language {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Language::En,
        _ => Language::Es,
    }
}

/// Cambia el idioma activo.
pub fn set_language(lang: Language) {
    CURRENT.store(
        match lang {
            Language::Es => 0,
            Language::En => 1,
        },
        Ordering::Relaxed,
    );
}

fn settings_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("LOCALAPPDATA"))
        .or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(base).join("VisualLab").join("settings.json"))
}

/// Carga el idioma guardado, si existe.
#[must_use]
pub fn load_language() -> Option<Language> {
    let path = settings_path()?;
    let value: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    match value.get("language").and_then(Value::as_str)? {
        "es" => Some(Language::Es),
        "en" => Some(Language::En),
        _ => None,
    }
}

/// Guarda el idioma en `settings.json` conservando el resto de claves.
pub fn save_language(lang: Language) -> Result<(), String> {
    let path = settings_path().ok_or_else(|| "No settings folder found".to_owned())?;
    let mut value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    if !value.is_object() {
        value = serde_json::json!({});
    }
    if let Some(object) = value.as_object_mut() {
        object.insert(
            "language".to_owned(),
            Value::String(match lang {
                Language::Es => "es".to_owned(),
                Language::En => "en".to_owned(),
            }),
        );
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    std::fs::write(
        &path,
        serde_json::to_string_pretty(&value).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())
}

/// Idioma inicial: preferencia guardada o idioma del sistema.
#[must_use]
pub fn initial_language() -> Language {
    load_language().unwrap_or_else(Language::detect)
}

/// Traducciones exactas ES→EN.
const EN: &[(&str, &str)] = &[];

/// Plantillas formateadas ES→EN.
const TEMPLATES: &[(&str, &str)] = &[];

fn dictionary() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| EN.iter().copied().collect())
}

/// Traduce un literal estático de la interfaz.
#[must_use]
pub fn t(es: &'static str) -> &'static str {
    if language() == Language::Es {
        return es;
    }
    dictionary().get(es).copied().unwrap_or(es)
}

/// Traduce una cadena de interfaz, exacta o con placeholders formateados.
#[must_use]
pub fn tr(text: &str) -> String {
    if language() == Language::Es {
        return text.to_owned();
    }
    if let Some(en) = dictionary().get(text) {
        return (*en).to_owned();
    }
    for (es, en) in TEMPLATES {
        if let Some(translated) = match_template(es, en, text) {
            return translated;
        }
    }
    text.to_owned()
}

fn template_literals(template: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '{' {
            if chars.peek() == Some(&'{') {
                chars.next();
                current.push('{');
                continue;
            }
            parts.push(std::mem::take(&mut current));
            for inner in chars.by_ref() {
                if inner == '}' {
                    break;
                }
            }
        } else if c == '}' {
            if chars.peek() == Some(&'}') {
                chars.next();
            }
            current.push('}');
        } else {
            current.push(c);
        }
    }
    parts.push(current);
    parts
}

fn match_template(es: &str, en: &str, text: &str) -> Option<String> {
    if !es.contains('{') {
        return None;
    }
    let parts = template_literals(es);
    let mut rest = text;
    let mut values: Vec<String> = Vec::new();
    if let Some(first) = parts.first()
        && !first.is_empty()
    {
        rest = rest.strip_prefix(first.as_str())?;
    }
    for (index, part) in parts.iter().enumerate().skip(1) {
        let is_last = index + 1 == parts.len();
        if is_last {
            if part.is_empty() {
                values.push(rest.to_owned());
                rest = "";
            } else {
                let value = rest.strip_suffix(part.as_str())?;
                values.push(value.to_owned());
                rest = "";
            }
        } else if part.is_empty() {
            values.push(String::new());
        } else {
            let pos = rest.find(part.as_str())?;
            values.push(rest[..pos].to_owned());
            rest = &rest[pos + part.len()..];
        }
    }
    if !rest.is_empty() {
        return None;
    }
    let mut out = String::new();
    let mut chars = en.chars().peekable();
    let mut value_index = 0;
    while let Some(c) = chars.next() {
        if c == '{' {
            if chars.peek() == Some(&'{') {
                chars.next();
                out.push('{');
                continue;
            }
            for inner in chars.by_ref() {
                if inner == '}' {
                    break;
                }
            }
            out.push_str(values.get(value_index).map_or("", String::as_str));
            value_index += 1;
        } else if c == '}' {
            if chars.peek() == Some(&'}') {
                chars.next();
            }
            out.push('}');
        } else {
            out.push(c);
        }
    }
    if value_index > values.len() {
        return None;
    }
    Some(out)
}

/// Como `format!`, pero traduce la cadena resultante.
#[macro_export]
macro_rules! trf {
    ($fmt:literal $(, $arg:expr)* $(,)?) => {
        $crate::i18n::tr(&format!($fmt $(, $arg)*))
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_and_serde() {
        assert_eq!(Language::Es.badge(), "ES");
        assert_eq!(Language::En.badge(), "EN");
        let en: Language = serde_json::from_str("\"en\"").expect("serde en");
        assert_eq!(en, Language::En);
    }

    #[test]
    fn template_matcher_keeps_values_in_order() {
        assert_eq!(
            match_template("Pantalla {}", "Screen {}", "Pantalla 2").as_deref(),
            Some("Screen 2")
        );
    }
}
