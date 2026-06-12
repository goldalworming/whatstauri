//! WhatsTauri — a lightweight WhatsApp Web desktop wrapper.
//!
//! The main window loads `https://web.whatsapp.com` directly in the system
//! webview (WebView2 on Windows, WKWebView on macOS). All privileged work
//! happens in Rust; the remote page is granted only event emit/listen IPC.

mod badge;
mod settings;
mod shortcuts;
mod tray;
mod ua;

use std::sync::Mutex;

use serde::Deserialize;
use tauri::{AppHandle, Listener, Manager, Runtime, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_opener::OpenerExt;

pub use settings::Settings;

const WHATSAPP_URL: &str = "https://web.whatsapp.com";

/// Shared, in-memory settings (also mirrored to the store on every change).
pub struct AppState {
    pub settings: Mutex<Settings>,
}

/// Bring the main window to the foreground (used by the tray and the
/// single-instance plugin).
pub fn show_and_focus<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Mutate the shared settings and persist the result.
pub fn update_settings<R: Runtime, F: FnOnce(&mut Settings)>(app: &AppHandle<R>, f: F) {
    let state = app.state::<AppState>();
    let mut guard = state.settings.lock().unwrap();
    f(&mut guard);
    settings::save(app, &guard);
}

/// True if `host` belongs to WhatsApp (kept in-webview); everything else opens
/// in the system browser.
fn is_whatsapp_host(host: &str) -> bool {
    host == "whatsapp.com"
        || host == "whatsapp.net"
        || host.ends_with(".whatsapp.com")
        || host.ends_with(".whatsapp.net")
}

/// Open an http(s) URL in the system browser, ignoring any other scheme.
fn open_external<R: Runtime>(app: &AppHandle<R>, raw_url: &str) {
    if let Ok(url) = tauri::Url::parse(raw_url) {
        if url.scheme() == "http" || url.scheme() == "https" {
            let _ = app.opener().open_url(url.as_str(), None::<&str>);
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default()
        // single-instance MUST be registered first.
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            show_and_focus(app);
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::default().build());

    #[cfg(any(target_os = "macos", windows))]
    {
        builder = builder.plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ));
    }

    builder
        .setup(|app| {
            let handle = app.handle().clone();

            let settings = settings::load(&handle);
            app.manage(AppState {
                settings: Mutex::new(settings.clone()),
            });

            // Read the user's optional custom.css and template it into init.js as
            // a JSON-escaped string literal (replacing the "__CSS_PAYLOAD__" token).
            let css = handle
                .path()
                .app_config_dir()
                .ok()
                .map(|dir| dir.join("custom.css"))
                .and_then(|path| std::fs::read_to_string(path).ok())
                .unwrap_or_default();
            let css_literal = serde_json::to_string(&css).unwrap_or_else(|_| "\"\"".to_string());
            let init_js =
                include_str!("../injected/init.js").replace("\"__CSS_PAYLOAD__\"", &css_literal);

            // Navigation guard: anything off the WhatsApp domains opens externally.
            let nav_handle = handle.clone();
            let window = WebviewWindowBuilder::new(
                &handle,
                "main",
                WebviewUrl::External(WHATSAPP_URL.parse().expect("valid WhatsApp URL")),
            )
            .title("WhatsApp")
            .user_agent(ua::user_agent())
            .initialization_script(&init_js)
            .on_navigation(move |url| {
                if url.scheme() == "http" || url.scheme() == "https" {
                    let host = url.host_str().unwrap_or("");
                    if !is_whatsapp_host(host) {
                        open_external(&nav_handle, url.as_str());
                        return false;
                    }
                }
                true
            })
            .inner_size(1100.0, 720.0)
            .min_inner_size(800.0, 600.0)
            .visible(false)
            .build()?;

            let tray = tray::setup_tray(&handle, &settings)?;
            shortcuts::register(&handle, &window);

            // unread-changed (untrusted) -> validate -> badge surfaces.
            {
                let win = window.clone();
                let tray = tray.clone();
                handle.listen("unread-changed", move |event| {
                    #[derive(Deserialize)]
                    struct Payload {
                        count: i64,
                    }
                    let count = serde_json::from_str::<Payload>(event.payload())
                        .map(|p| p.count)
                        .unwrap_or(0)
                        .clamp(0, 9999) as u32;
                    badge::update_badge(&win, &tray, count);
                });
            }

            // open-external (untrusted) -> validate scheme -> system browser.
            {
                let h = handle.clone();
                handle.listen("open-external", move |event| {
                    #[derive(Deserialize)]
                    struct Payload {
                        url: String,
                    }
                    if let Ok(p) = serde_json::from_str::<Payload>(event.payload()) {
                        open_external(&h, &p.url);
                    }
                });
            }

            // Decide initial visibility now that everything is wired.
            let launched_minimized = std::env::args().any(|arg| arg == "--minimized");
            if !(settings.start_minimized || launched_minimized) {
                let _ = window.show();
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            // Close button hides to tray instead of quitting.
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running WhatsTauri");
}
