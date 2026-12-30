//! Soporte bilingüe (Español / English) para la interfaz de Visual Lab.

use std::sync::atomic::{AtomicU8, Ordering};

static CURRENT_LANG: AtomicU8 = AtomicU8::new(0);

/// Idioma activo global (usado por módulos en segundo plano como NDI y actualizaciones).
#[must_use]
pub fn current_language() -> Language {
    match CURRENT_LANG.load(Ordering::Relaxed) {
        1 => Language::En,
        _ => Language::Es,
    }
}

/// Actualiza el idioma global.
pub fn set_global_language(lang: Language) {
    CURRENT_LANG.store(
        match lang {
            Language::Es => 0,
            Language::En => 1,
        },
        Ordering::Relaxed,
    );
}

/// Traduce cadenas estáticas usadas por `ndi.rs` y `update.rs`.
#[must_use]
pub fn t(es: &'static str) -> &'static str {
    if !current_language().is_english() {
        return es;
    }
    match es {
        "estado NDI no disponible" => "NDI status unavailable",
        "La URL debe usar https://" => "URL must use https://",
        "El enlace de actualización no es válido." => "Update link is invalid.",
        _ => es,
    }
}

/// Formatea una cadena localizada para mensajes de error dinámicos.
#[macro_export]
macro_rules! trf {
    ($($arg:tt)*) => {
        format!($($arg)*)
    };
}

/// Idioma activo de la interfaz.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// Español (por defecto).
    #[default]
    Es,
    /// Inglés.
    En,
}

impl Language {
    /// Código corto del idioma (`ES` / `EN`).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Es => "ES",
            Self::En => "EN",
        }
    }

    /// Nombre completo del idioma.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Es => "Español",
            Self::En => "English",
        }
    }

    /// Devuelve `true` si el idioma activo es inglés.
    #[must_use]
    pub const fn is_english(self) -> bool {
        matches!(self, Self::En)
    }

    /// Alterna entre Español e Inglés.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Es => Self::En,
            Self::En => Self::Es,
        }
    }

    /// Parsea un código de idioma desde argumentos (`es`, `en`, `english`, `spanish`).
    #[must_use]
    pub fn from_arg(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "es" | "es-es" | "es-ar" | "spanish" | "espanol" | "español" => Some(Self::Es),
            "en" | "en-us" | "en-gb" | "english" | "ingles" | "inglés" => Some(Self::En),
            _ => None,
        }
    }
}

/// Selecciona el texto en español o inglés según el idioma activo.
#[must_use]
pub const fn tr<'a>(lang: Language, es: &'a str, en: &'a str) -> &'a str {
    match lang {
        Language::Es => es,
        Language::En => en,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tr_returns_matching_language_text() {
        assert_eq!(tr(Language::Es, "Humo", "Smoke"), "Humo");
        assert_eq!(tr(Language::En, "Humo", "Smoke"), "Smoke");
    }

    #[test]
    fn from_arg_parses_es_and_en() {
        assert_eq!(Language::from_arg("en"), Some(Language::En));
        assert_eq!(Language::from_arg("English"), Some(Language::En));
        assert_eq!(Language::from_arg("ES"), Some(Language::Es));
        assert_eq!(Language::from_arg("fr"), None);
    }

    #[test]
    fn toggle_switches_between_es_and_en() {
        assert_eq!(Language::Es.toggle(), Language::En);
        assert_eq!(Language::En.toggle(), Language::Es);
    }
}
