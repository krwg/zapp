use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, Runtime,
};

use crate::model::EngineStatus;
use crate::state::AppState;

pub fn show_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn tray_locale<R: Runtime>(app: &AppHandle<R>) -> String {
    app.try_state::<AppState>()
        .map(|s| s.snapshot().settings.ui_locale)
        .unwrap_or_else(|| "en".into())
}

fn labels(locale: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    if locale.eq_ignore_ascii_case("ru") {
        ("Открыть zapp", "Вкл / Выкл обход", "Выйти", "zapp — обход DPI")
    } else {
        ("Open zapp", "Toggle bypass", "Quit", "zapp — DPI bypass")
    }
}

fn build_menu<R: Runtime>(app: &AppHandle<R>, locale: &str) -> tauri::Result<Menu<R>> {
    let (show, toggle, quit, _) = labels(locale);
    let show_i = MenuItem::with_id(app, "show", show, true, None::<&str>)?;
    let toggle_i = MenuItem::with_id(app, "toggle", toggle, true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit_i = MenuItem::with_id(app, "quit", quit, true, None::<&str>)?;
    Menu::with_items(app, &[&show_i, &toggle_i, &sep, &quit_i])
}

pub fn apply_tray_locale<R: Runtime>(app: &AppHandle<R>, locale: &str) {
    let Some(tray) = app.tray_by_id("main") else {
        return;
    };
    let (_, _, _, tooltip) = labels(locale);
    let _ = tray.set_tooltip(Some(tooltip));
    if let Ok(menu) = build_menu(app, locale) {
        let _ = tray.set_menu(Some(menu));
    }
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let locale = tray_locale(app);
    let menu = build_menu(app, &locale)?;
    let (_, _, _, tooltip) = labels(&locale);

    let icon = app
        .default_window_icon()
        .cloned()
        .expect("default window icon");

    let _tray = TrayIconBuilder::with_id("main")
        .icon(icon)
        .menu(&menu)
        .tooltip(tooltip)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_main_window(app),
            "toggle" => {
                if let Some(state) = app.try_state::<AppState>() {
                    let running = matches!(state.engine.status(), EngineStatus::Running);
                    let next = !running;
                    match state.engine.set_running(next) {
                        Ok(_) => {
                            state.remember_bypass_desired(next);
                            state.history.push(
                                "engine",
                                if running {
                                    "Engine stopped (tray)"
                                } else {
                                    "Engine started (tray)"
                                },
                            );
                            let _ = app.emit("engine:tray-toggled", ());
                        }
                        Err(e) => log::warn!("tray toggle failed: {e}"),
                    }
                }
            }
            "quit" => {
                if let Some(state) = app.try_state::<AppState>() {
                    state.clear_bypass_desired();
                    state.engine.shutdown_for_exit();
                }
                app.exit(0);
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
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}
