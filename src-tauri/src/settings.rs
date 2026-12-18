//! Persisted preferences (the output folder and the language), stored as
//! JSON in the OS app-config directory.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub const DEFAULT_FOLDER_NAME: &str = "SW3 Compressed";

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub output_dir: Option<PathBuf>,
    /// A language code from `i18n::Lang`; `None` until the user has chosen
    /// one (the app then asks). Kept as text so a code this version doesn't
    /// know (say, after downgrading) falls back to English instead of
    /// making the whole file unreadable.
    pub language: Option<String>,
}

pub struct SettingsState(pub Mutex<Settings>);

fn settings_file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("settings.json"))
}

pub fn load(app: &AppHandle) -> Settings {
    settings_file(app)
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// Change some settings and save them. The change only takes effect once
/// it is saved.
pub fn update(app: &AppHandle, change: impl FnOnce(&mut Settings)) -> std::io::Result<()> {
    let state = app.state::<SettingsState>();
    let mut current = state.0.lock().unwrap();
    let mut next = current.clone();
    change(&mut next);
    save(app, &next)?;
    *current = next;
    Ok(())
}

/// The language the user chose, if any (unknown codes count as none).
pub fn language(app: &AppHandle) -> Option<crate::i18n::Lang> {
    let state = app.state::<SettingsState>();
    let code = state.0.lock().unwrap().language.clone();
    code.as_deref().and_then(crate::i18n::Lang::from_code)
}

fn save(app: &AppHandle, settings: &Settings) -> std::io::Result<()> {
    let Some(path) = settings_file(app) else { return Ok(()) };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, serde_json::to_vec_pretty(settings)?)
}

/// `~/Pictures/SW3 Compressed` on both macOS and Windows, falling back to
/// Documents or the home folder on unusual setups.
pub fn default_output_dir(app: &AppHandle) -> PathBuf {
    let p = app.path();
    p.picture_dir()
        .or_else(|_| p.document_dir())
        .or_else(|_| p.home_dir())
        .unwrap_or_else(|_| std::env::temp_dir())
        .join(DEFAULT_FOLDER_NAME)
}

/// The folder compressed files go to. It is (re)created on every call, so the
/// app keeps working even if the user deletes the folder while it runs.
pub fn output_dir(app: &AppHandle) -> std::io::Result<PathBuf> {
    let state = app.state::<SettingsState>();
    let configured = state.0.lock().unwrap().output_dir.clone();
    let dir = match configured {
        Some(d) if d.is_absolute() => d,
        _ => default_output_dir(app),
    };
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// "Pictures / SW3 Compressed" — the last two path components, as shown in
/// the Save-to card.
pub fn short_label(path: &Path) -> String {
    let parts: Vec<String> = path
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    match parts.as_slice() {
        [] => path.display().to_string(),
        [one] => one.clone(),
        [.., a, b] => format!("{a} / {b}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_and_newer_settings_files_still_load() {
        // 0.1.x files have no language; unknown fields and codes are ignored.
        let old: Settings = serde_json::from_str(r#"{"output_dir":"/photos/out"}"#).unwrap();
        assert_eq!(old.output_dir, Some(PathBuf::from("/photos/out")));
        assert_eq!(old.language, None);
        let newer: Settings = serde_json::from_str(r#"{"output_dir":null,"language":"xx","theme":"dark"}"#).unwrap();
        assert_eq!(newer.language.as_deref(), Some("xx"));
        assert_eq!(newer.language.as_deref().and_then(crate::i18n::Lang::from_code), None);
        let empty: Settings = serde_json::from_str("{}").unwrap();
        assert!(empty.output_dir.is_none() && empty.language.is_none());
    }

    #[test]
    fn labels() {
        let p: PathBuf = ["/", "Users", "m", "Pictures", "SW3 Compressed"].iter().collect();
        assert_eq!(short_label(&p), "Pictures / SW3 Compressed");
        let p: PathBuf = ["/", "Photos"].iter().collect();
        assert_eq!(short_label(&p), "Photos");
    }
}
