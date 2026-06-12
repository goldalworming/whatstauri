//! Window-scoped zoom shortcuts.
//!
//! The key combos (Ctrl/Cmd +, -, 0) are captured in `injected/init.js` — NOT
//! registered as global OS hotkeys — and forwarded as a `zoom` event. Here we
//! apply the new zoom to the webview and persist it. We also apply the
//! persisted zoom once at startup.

use serde::Deserialize;
use tauri::{AppHandle, Listener, Manager, Runtime, WebviewWindow};

use crate::settings::{ZOOM_MAX, ZOOM_MIN};
use crate::{update_settings, AppState};

const ZOOM_STEP: f64 = 0.1;

#[derive(Deserialize)]
struct ZoomPayload {
    action: String,
}

/// Apply the persisted zoom and start listening for `zoom` events.
pub fn register<R: Runtime>(app: &AppHandle<R>, window: &WebviewWindow<R>) {
    let initial = app.state::<AppState>().settings.lock().unwrap().zoom;
    let _ = window.set_zoom(initial);

    let win = window.clone();
    let handle = app.clone();
    app.listen("zoom", move |event| {
        let action = serde_json::from_str::<ZoomPayload>(event.payload())
            .map(|p| p.action)
            .unwrap_or_default();

        let mut applied = None;
        update_settings(&handle, |s| {
            s.zoom = match action.as_str() {
                "in" => (s.zoom + ZOOM_STEP).clamp(ZOOM_MIN, ZOOM_MAX),
                "out" => (s.zoom - ZOOM_STEP).clamp(ZOOM_MIN, ZOOM_MAX),
                "reset" => 1.0,
                _ => s.zoom,
            };
            applied = Some(s.zoom);
        });

        if let Some(zoom) = applied {
            let _ = win.set_zoom(zoom);
        }
    });
}
