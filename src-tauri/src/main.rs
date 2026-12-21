#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const DEFAULT_APP_URL: &str = "http://localhost:3000";

fn resolve_app_url() -> Option<Url> {
    let raw = std::env::var("SIGHTLINE_APP_URL").unwrap_or_else(|_| DEFAULT_APP_URL.to_string());
    let parsed = Url::parse(raw.trim()).ok()?;
    match parsed.scheme() {
        "http" | "https" => Some(parsed),
        _ => None,
    }
}

fn toggle_click_through(app: &AppHandle, state: &AtomicBool) {
    if let Some(window) = app.get_webview_window("main") {
        let next = !state.load(Ordering::Relaxed);
        state.store(next, Ordering::Relaxed);
        let _ = window.set_always_on_top(next);
        let _ = window.set_ignore_cursor_events(next);
        let js = format!(
            "window.dispatchEvent(new CustomEvent('sightline:click-through', {{ detail: {} }}));",
            if next { "true" } else { "false" }
        );
        let _ = window.eval(&js);
    }
}

fn toggle_mute(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.set_focus();
            // Dispatch "m" shortcut equivalent so the existing Sightline web HUD toggles mute cleanly
            let _ = window.eval(
                "window.dispatchEvent(new KeyboardEvent('keydown', { key: 'm', bubbles: true }));",
            );
        } else {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

fn main() {
    let click_through = Arc::new(AtomicBool::new(false));
    let click_through_shortcut = Arc::clone(&click_through);
    let click_through_tray = Arc::clone(&click_through);

    let shortcut_overlay = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyO);
    let shortcut_mute = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Space);

    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    if shortcut == &shortcut_overlay {
                        toggle_click_through(app, &click_through_shortcut);
                    } else if shortcut == &shortcut_mute {
                        toggle_mute(app);
                    }
                })
                .build(),
        )
        .setup(move |app| {
            let target_url = match resolve_app_url() {
                Some(url) => WebviewUrl::External(url),
                None => WebviewUrl::App("index.html".into()),
            };

            let mut builder = WebviewWindowBuilder::new(app, "main", target_url)
                .title("Sightline")
                .inner_size(1440.0, 900.0)
                .min_inner_size(960.0, 600.0)
                .resizable(true)
                .center();

            if let Some(icon) = app.default_window_icon().cloned() {
                builder = builder.icon(icon)?;
            }

            let _window = builder.build()?;

            // Register global shortcuts (ignore if another app already claimed one)
            let _ = app.global_shortcut().register(shortcut_overlay);
            let _ = app.global_shortcut().register(shortcut_mute);

            // Native Windows System Tray
            let show_item = MenuItem::with_id(app, "show", "Show Sightline", true, None::<&str>)?;
            let overlay_item = MenuItem::with_id(
                app,
                "overlay",
                "Toggle Click-Through (Ctrl+Shift+O)",
                true,
                None::<&str>,
            )?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &overlay_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .tooltip("Sightline — Screen Co-Pilot")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app_handle, event| match event.id().as_ref() {
                    "show" => {
                        if let Some(win) = app_handle.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "overlay" => toggle_click_through(app_handle, &click_through_tray),
                    "quit" => app_handle.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(win) = tray.app_handle().get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }

            let _tray = tray_builder.build(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Sightline");
}
