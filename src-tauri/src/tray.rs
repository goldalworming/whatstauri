//! System tray icon + menu. The close button hides to tray (see lib.rs); the
//! tray "Quit" item is the ONLY path that actually exits the app.

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Runtime};

use crate::settings::Settings;
use crate::{show_and_focus, update_settings};

/// Build the tray icon and wire up its menu + click behaviour. Returns the
/// `TrayIcon` so the caller can keep it alive and update its tooltip.
pub fn setup_tray<R: Runtime>(
    app: &AppHandle<R>,
    settings: &Settings,
) -> tauri::Result<TrayIcon<R>> {
    let show = MenuItem::with_id(app, "show", "Show WhatsApp", true, None::<&str>)?;
    let minimized = CheckMenuItem::with_id(
        app,
        "minimized",
        "Start minimized",
        true,
        settings.start_minimized,
        None::<&str>,
    )?;
    let autostart = CheckMenuItem::with_id(
        app,
        "autostart",
        "Start on login",
        true,
        settings.autostart,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&show, &minimized, &autostart, &separator, &quit])?;

    // Cloned handles so the menu-event closure can read the live checked state.
    let minimized_handle = minimized.clone();
    let autostart_handle = autostart.clone();

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("WhatsApp")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "show" => show_and_focus(app),
            "quit" => app.exit(0),
            "minimized" => {
                let checked = minimized_handle.is_checked().unwrap_or(false);
                update_settings(app, |s| s.start_minimized = checked);
            }
            "autostart" => {
                let checked = autostart_handle.is_checked().unwrap_or(false);
                set_autostart(app, checked);
                update_settings(app, |s| s.autostart = checked);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_and_focus(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    builder.build(app)
}

/// Enable/disable launch-on-login. No-op on platforms without the autostart
/// plugin (this app targets Windows + macOS only).
#[cfg(any(target_os = "macos", windows))]
fn set_autostart<R: Runtime>(app: &AppHandle<R>, enable: bool) {
    use tauri_plugin_autostart::ManagerExt;
    let manager = app.autolaunch();
    let _ = if enable {
        manager.enable()
    } else {
        manager.disable()
    };
}

#[cfg(not(any(target_os = "macos", windows)))]
fn set_autostart<R: Runtime>(_app: &AppHandle<R>, _enable: bool) {}
