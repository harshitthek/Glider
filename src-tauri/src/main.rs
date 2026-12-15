#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod gesture;
mod input;
mod output;
mod runtime;

use gesture::Settings;
use runtime::{Shared, Snapshot};
use std::{fs, path::PathBuf};
use tauri::{menu::{MenuBuilder, MenuItemBuilder}, tray::TrayIconBuilder, Manager, State};

struct ConfigFile(PathBuf);

#[tauri::command]
fn snapshot(state: State<'_, Shared>) -> Snapshot {
    state.lock().unwrap().view.clone()
}

#[tauri::command]
fn save_settings(
    settings: Settings, state: State<'_, Shared>, file: State<'_, ConfigFile>,
) -> Result<Snapshot, String> {
    if !settings.valid() {
        return Err("Edge width or sensitivity is out of range.".into());
    }
    let bytes = serde_json::to_vec_pretty(&settings).map_err(|e| e.to_string())?;
    let path = &file.inner().0;
    let parent = path.parent().ok_or("Cannot locate the settings directory.")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temporary, bytes).map_err(|e| e.to_string())?;
    fs::rename(&temporary, path).map_err(|e| e.to_string())?;
    let mut guard = state.lock().unwrap();
    let live = guard.view.live;
    guard.configure(settings, live);
    Ok(guard.view.clone())
}

#[tauri::command]
fn set_live(live: bool, state: State<'_, Shared>) -> Snapshot {
    let mut guard = state.lock().unwrap();
    let settings = guard.view.settings;
    guard.configure(settings, live);
    guard.view.clone()
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let path = app.path().app_config_dir()?.join("settings.json");
            let state = Shared::default();
            if path.exists() {
                let saved = fs::read(&path).ok()
                    .and_then(|data| serde_json::from_slice::<Settings>(&data).ok())
                    .filter(|s| s.valid());
                let mut guard = state.lock().unwrap();
                if let Some(settings) = saved {
                    guard.configure(settings, false);
                } else {
                    guard.view.error = Some("Saved settings could not be read. Using defaults.");
                }
            }
            app.manage(ConfigFile(path));
            app.manage(state.clone());
            let open = MenuItemBuilder::with_id("show", "Show Glider").build(app)?;
            let pause = MenuItemBuilder::with_id("pause", "Switch to preview").build(app)?;
            let quit = MenuItemBuilder::with_id("quit", "Quit Glider").build(app)?;
            let menu = MenuBuilder::new(app).items(&[&open, &pause, &quit]).build()?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().expect("Glider icon").clone())
                .tooltip("Glider")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.unminimize();
                            let _ = window.set_focus();
                        }
                    }
                    "pause" => { set_live(false, app.state::<Shared>()); }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
            runtime::start(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![snapshot, save_settings, set_live])
        .run(tauri::generate_context!())
        .expect("Glider could not start");
}
