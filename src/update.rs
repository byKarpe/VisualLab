//! Comprobación de actualizaciones en GitHub Releases (mismo esquema que OSVJ).
//!
//! Consulta la API pública de releases del repositorio, ignora borradores y
//! versiones preliminares, elige la versión semántica más alta posterior a la
//! actual y ofrece el enlace de descarga del asset de Windows. No hay
//! autoinstalación: al pulsar «Descargar» se abre la descarga en el navegador.

use crate::i18n::t;
use serde_json::Value;
use std::cmp::Ordering;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

/// Página del repositorio en GitHub.
pub const REPO_URL: &str = "https://github.com/byKarpe/VisualLab";
/// Endpoint público de releases (últimas 30).
pub const RELEASES_API: &str =
    "https://api.github.com/repos/byKarpe/VisualLab/releases?per_page=30";
/// Página de releases para abrir manualmente.
pub const RELEASES_PAGE: &str = "https://github.com/byKarpe/VisualLab/releases";
/// Versión compilada de la app.
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Datos de una release posterior a la versión actual.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateInfo {
    /// Versión normalizada (por ejemplo `0.2.0`).
    pub version: String,
    /// Etiqueta original de la release (por ejemplo `v0.2.0`).
    pub tag: String,
    /// Nombre visible de la release.
    pub name: String,
    /// URL de la página de la release.
    pub url: String,
    /// Notas de la release (Markdown).
    pub notes: String,
    /// URL del asset de descarga preferido (Windows), si existe.
    pub download_url: Option<String>,
}

/// Estado de la comprobación de actualizaciones para la interfaz.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum UpdateState {
    /// Aún no se ha comprobado.
    #[default]
    Idle,
    /// Comprobación en curso.
    Checking,
    /// La versión instalada es la última publicada.
    UpToDate,
    /// Hay una versión más nueva disponible.
    Available(UpdateInfo),
    /// Falló la comprobación (sin red, error de GitHub...).
    Error(String),
}

/// Convierte una etiqueta como `v0.10.0` o `1.2.3-beta` en componentes numéricos.
#[must_use]
pub fn parse_version(text: &str) -> Option<Vec<u32>> {
    let trimmed = text.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?;
    if core.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    for piece in core.split('.') {
        parts.push(piece.parse::<u32>().ok()?);
    }
    if parts.is_empty() { None } else { Some(parts) }
}

/// Compara dos versiones numéricas (los componentes faltantes valen 0).
#[must_use]
pub fn compare_versions(a: &[u32], b: &[u32]) -> Ordering {
    let len = a.len().max(b.len());
    for index in 0..len {
        let left = *a.get(index).unwrap_or(&0);
        let right = *b.get(index).unwrap_or(&0);
        match left.cmp(&right) {
            Ordering::Equal => {}
            other => return other,
        }
    }
    Ordering::Equal
}

/// Elige el asset de descarga preferido según la plataforma actual.
fn pick_asset(assets: &[(String, String)]) -> Option<String> {
    let is_windows_pkg = |name: &str| {
        let lower = name.to_ascii_lowercase();
        lower.ends_with(t(".zip")) || lower.ends_with(t(".exe")) || lower.ends_with(t(".msi"))
    };
    let is_linux_pkg = |name: &str| {
        let lower = name.to_ascii_lowercase();
        lower.contains("linux")
            && (lower.ends_with(".tar.gz")
                || lower.ends_with(".deb")
                || lower.ends_with(".appimage"))
    };
    let is_macos_pkg = |name: &str| {
        let lower = name.to_ascii_lowercase();
        (lower.contains("macos") || lower.contains("darwin"))
            && (lower.ends_with(".dmg") || lower.ends_with(".tar.gz") || lower.ends_with(".zip"))
    };

    if cfg!(target_os = "linux") {
        if let Some((_, url)) = assets.iter().find(|(name, _)| is_linux_pkg(name)) {
            return Some(url.clone());
        }
    } else if cfg!(target_os = "macos")
        && let Some((_, url)) = assets.iter().find(|(name, _)| is_macos_pkg(name))
    {
        return Some(url.clone());
    }

    assets
        .iter()
        .find(|(name, _)| {
            let lower = name.to_ascii_lowercase();
            (lower.contains(t("win")) || lower.contains(t("windows"))) && is_windows_pkg(name)
        })
        .or_else(|| assets.iter().find(|(name, _)| is_windows_pkg(name)))
        .or_else(|| assets.first())
        .map(|(_, url)| url.clone())
}

/// Selecciona la mejor release estable posterior a `current` a partir del JSON
/// de la API de GitHub Releases.
#[must_use]
pub fn best_update(releases_json: &Value, current: &str) -> Option<UpdateInfo> {
    let current_version = parse_version(current).unwrap_or_else(|| vec![0, 0, 0]);
    let releases = releases_json.as_array()?;
    let mut best: Option<(Vec<u32>, UpdateInfo)> = None;
    for release in releases {
        if release
            .get(t("draft"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            continue;
        }
        if release
            .get(t("prerelease"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            continue;
        }
        let tag = release
            .get(t("tag_name"))
            .and_then(Value::as_str)
            .unwrap_or(t(""));
        let Some(version) = parse_version(tag) else {
            continue;
        };
        if compare_versions(&version, &current_version) != Ordering::Greater {
            continue;
        }
        if let Some((best_version, _)) = &best
            && compare_versions(&version, best_version) != Ordering::Greater
        {
            continue;
        }
        let assets: Vec<(String, String)> = release
            .get(t("assets"))
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|asset| {
                        let name = asset.get(t("name")).and_then(Value::as_str)?.to_owned();
                        let url = asset
                            .get(t("browser_download_url"))
                            .and_then(Value::as_str)?
                            .to_owned();
                        Some((name, url))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let download_url = pick_asset(&assets);
        let version_text = version
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(t("."));
        let info = UpdateInfo {
            version: version_text,
            tag: tag.to_owned(),
            name: release
                .get(t("name"))
                .and_then(Value::as_str)
                .unwrap_or(tag)
                .to_owned(),
            url: release
                .get(t("html_url"))
                .and_then(Value::as_str)
                .unwrap_or(RELEASES_PAGE)
                .to_owned(),
            notes: release
                .get(t("body"))
                .and_then(Value::as_str)
                .unwrap_or(t(""))
                .trim()
                .to_owned(),
            download_url,
        };
        best = Some((version, info));
    }
    best.map(|(_, info)| info)
}

/// Lanza una comprobación en segundo plano y devuelve el receptor del resultado.
#[must_use]
pub fn check_async() -> Receiver<Result<Option<UpdateInfo>, String>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(fetch_updates());
    });
    receiver
}

fn fetch_updates() -> Result<Option<UpdateInfo>, String> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        .build();
    let agent: ureq::Agent = config.into();
    let body = agent
        .get(RELEASES_API)
        .header(t("Accept"), t("application/vnd.github+json"))
        .header(
            t("User-Agent"),
            concat!("VisualLab/", env!("CARGO_PKG_VERSION")),
        )
        .call()
        .map_err(|error| crate::trf!("GitHub no respondió: {error}"))?
        .body_mut()
        .read_to_string()
        .map_err(|error| crate::trf!("No se pudo leer la respuesta: {error}"))?;
    let json: Value =
        serde_json::from_str(&body).map_err(|error| crate::trf!("Respuesta inválida: {error}"))?;
    Ok(best_update(&json, CURRENT_VERSION))
}

fn settings_path() -> Option<PathBuf> {
    let base = std::env::var_os(t("APPDATA"))
        .or_else(|| std::env::var_os(t("LOCALAPPDATA")))
        .or_else(|| std::env::var_os(t("HOME")))?;
    Some(
        PathBuf::from(base)
            .join(t("VisualLab"))
            .join(t("settings.json")),
    )
}

/// Indica si se deben buscar actualizaciones automáticamente al abrir la app.
#[must_use]
pub fn load_check_on_start() -> bool {
    if std::env::var(t("VISUALLAB_NO_UPDATE_CHECK")).is_ok_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    }) {
        return false;
    }
    let Some(path) = settings_path() else {
        return true;
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return true;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return true;
    };
    value
        .get(t("check_updates_on_start"))
        .and_then(Value::as_bool)
        .unwrap_or(true)
}

/// Guarda la preferencia de comprobar actualizaciones al iniciar.
pub fn save_check_on_start(enabled: bool) -> Result<(), String> {
    let Some(path) = settings_path() else {
        return Err(t("No se encontró una carpeta de configuración de usuario").to_owned());
    };
    let mut value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    if !value.is_object() {
        value = serde_json::json!({});
    }
    if let Some(object) = value.as_object_mut() {
        object.insert(t("check_updates_on_start").to_owned(), Value::Bool(enabled));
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

/// Comprueba que una URL de actualización apunte al repositorio oficial.
#[must_use]
pub fn allowed_url(url: &str) -> bool {
    !url.chars().any(char::is_whitespace)
        && (url == RELEASES_PAGE
            || url.starts_with(t("https://github.com/byKarpe/VisualLab/releases/"))
            || url.starts_with(t("https://github.com/byKarpe/VisualLab/releases/download/")))
}

/// Abre una URL en el navegador del sistema (descarga o página de la release).
pub fn open_url(url: &str) -> Result<(), String> {
    if !allowed_url(url) {
        return Err(t("La URL de actualización no pertenece al repositorio oficial").to_owned());
    }
    webbrowser::open(url)
        .map(|_| ())
        .map_err(|error| crate::trf!("No se pudo abrir el enlace: {error}"))
}

/// Prueba de línea de comandos: consulta GitHub Releases e imprime el resultado.
pub fn probe() -> i32 {
    match fetch_updates() {
        Ok(Some(info)) => {
            println!(
                "Actualización disponible: v{} ({}) → {}",
                info.version,
                info.tag,
                info.download_url.as_deref().unwrap_or(&info.url)
            );
            0
        }
        Ok(None) => {
            println!("Tenés la última versión (v{CURRENT_VERSION})");
            0
        }
        Err(error) => {
            eprintln!("No se pudo comprobar actualizaciones: {error}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_repository_release_urls_are_allowed() {
        assert!(allowed_url(t(
            "https://github.com/byKarpe/VisualLab/releases"
        )));
        assert!(allowed_url(t(
            "https://github.com/byKarpe/VisualLab/releases/tag/v0.1.1"
        )));
        assert!(allowed_url(t(
            "https://github.com/byKarpe/VisualLab/releases/download/v0.1.1/VisualLab-0.1.1-win64.zip"
        )));
        assert!(!allowed_url(t("https://example.com/VisualLab/releases")));
        assert!(!allowed_url(t("https://github.com/byKarpe/Other/releases")));
        assert!(!allowed_url(t(
            "https://github.com/byKarpe/VisualLab/releases evil"
        )));
    }

    #[test]
    fn parse_version_accepts_prefix_and_suffix() {
        assert_eq!(parse_version(t("v0.10.0")), Some(vec![0, 10, 0]));
        assert_eq!(parse_version(t("0.1.0")), Some(vec![0, 1, 0]));
        assert_eq!(parse_version(t("1.2.3-beta")), Some(vec![1, 2, 3]));
        assert_eq!(parse_version(t("basura")), None);
        assert_eq!(parse_version(t("")), None);
    }

    #[test]
    fn compare_versions_orders_numerically() {
        assert_eq!(compare_versions(&[0, 10, 0], &[0, 9, 9]), Ordering::Greater);
        assert_eq!(compare_versions(&[1, 0], &[1, 0, 0]), Ordering::Equal);
        assert_eq!(compare_versions(&[0, 1, 0], &[0, 2, 0]), Ordering::Less);
    }

    #[test]
    fn best_update_picks_highest_stable_newer() {
        let releases = json!([
            {
                t("tag_name"): t("v0.1.5"),
                t("name"): t("Vieja"),
                t("html_url"): t("https://example.test/old"),
                t("draft"): false,
                t("prerelease"): false,
                t("assets"): []
            },
            {
                t("tag_name"): t("v0.2.0"),
                t("name"): t("Visual Lab 0.2.0"),
                t("html_url"): t("https://example.test/020"),
                t("draft"): false,
                t("prerelease"): false,
                t("body"): t("Novedades"),
                t("assets"): [
                    { t("name"): t("VisualLab-0.2.0-win64.zip"), t("browser_download_url"): t("https://example.test/VisualLab-0.2.0-win64.zip") },
                    { t("name"): t("notes.txt"), t("browser_download_url"): t("https://example.test/notes.txt") }
                ]
            },
            {
                t("tag_name"): t("v0.3.0"),
                t("name"): t("Borrador"),
                t("draft"): true,
                t("prerelease"): false,
                t("assets"): []
            },
            {
                t("tag_name"): t("v0.4.0"),
                t("name"): t("Beta"),
                t("draft"): false,
                t("prerelease"): true,
                t("assets"): []
            },
            {
                t("tag_name"): t("v0.1.0"),
                t("name"): t("Actual"),
                t("draft"): false,
                t("prerelease"): false,
                t("assets"): []
            }
        ]);
        let info = best_update(&releases, t("0.1.0")).expect("debe haber actualización");
        assert_eq!(info.version, "0.2.0");
        assert_eq!(info.tag, "v0.2.0");
        assert_eq!(info.name, "Visual Lab 0.2.0");
        assert_eq!(
            info.download_url.as_deref(),
            Some("https://example.test/VisualLab-0.2.0-win64.zip")
        );
        assert_eq!(info.notes, "Novedades");
    }

    #[test]
    fn best_update_returns_none_when_up_to_date() {
        let releases = json!([
            {
                t("tag_name"): t("v0.1.0"),
                t("draft"): false,
                t("prerelease"): false,
                t("assets"): []
            }
        ]);
        assert_eq!(best_update(&releases, t("0.1.0")), None);
        assert_eq!(best_update(&json!([]), t("0.1.0")), None);
    }

    #[test]
    fn pick_asset_prefers_platform_package() {
        let assets = vec![
            (
                t("notas.txt").to_owned(),
                t("https://x/notas.txt").to_owned(),
            ),
            (
                t("VisualLab-0.4.0-linux-x86_64.tar.gz").to_owned(),
                t("https://x/linux").to_owned(),
            ),
            (
                t("VisualLab-0.4.0-macos-arm64.dmg").to_owned(),
                t("https://x/mac").to_owned(),
            ),
            (
                t("VisualLab-0.4.0-win64.zip").to_owned(),
                t("https://x/win").to_owned(),
            ),
        ];
        let expected = if cfg!(target_os = "linux") {
            "https://x/linux"
        } else if cfg!(target_os = "macos") {
            "https://x/mac"
        } else {
            "https://x/win"
        };
        assert_eq!(pick_asset(&assets).as_deref(), Some(expected));
        assert_eq!(pick_asset(&[]), None);
    }
}
