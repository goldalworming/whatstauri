//! Persisted settings, backed by `tauri-plugin-store` ("settings.json").
//!
//! There is intentionally no settings UI window — settings are changed through
//! the tray menu and keyboard shortcuts only.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime};
use tauri_plugin_store::StoreExt;

const STORE_FILE: &str = "settings.json";

/// Zoom is clamped to this inclusive range everywhere it is set.
pub const ZOOM_MIN: f64 = 0.5;
pub const ZOOM_MAX: f64 = 2.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub start_minimized: bool,
    pub autostart: bool,
    pub zoom: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            start_minimized: false,
            autostart: false,
            zoom: 1.0,
        }
    }
}

/// Load settings from the store, falling back to defaults for any missing or
/// corrupt value (never panics).
pub fn load<R: Runtime>(app: &AppHandle<R>) -> Settings {
    let def = Settings::default();
    let store = match app.store(STORE_FILE) {
        Ok(store) => store,
        Err(_) => return def,
    };

    Settings {
        start_minimized: store
            .get("start_minimized")
            .and_then(|v| v.as_bool())
            .unwrap_or(def.start_minimized),
        autostart: store
            .get("autostart")
            .and_then(|v| v.as_bool())
            .unwrap_or(def.autostart),
        zoom: store
            .get("zoom")
            .and_then(|v| v.as_f64())
            .unwrap_or(def.zoom)
            .clamp(ZOOM_MIN, ZOOM_MAX),
    }
}

/// Persist settings to the store.
pub fn save<R: Runtime>(app: &AppHandle<R>, settings: &Settings) {
    if let Ok(store) = app.store(STORE_FILE) {
        store.set("start_minimized", settings.start_minimized);
        store.set("autostart", settings.autostart);
        store.set("zoom", settings.zoom);
        let _ = store.save();
    }
}
