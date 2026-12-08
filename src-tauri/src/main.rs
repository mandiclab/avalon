// Release builds on Windows are GUI apps: no console window behind the launcher.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use std::sync::Mutex;

use avalon_core::{Catalog, Library};
use avalon_steam::SteamSource;
use tauri::Manager;

/// Shared state behind every command.
pub struct AppState {
    catalog: Catalog,
    library: Mutex<Library>,
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let mut catalog = Catalog::new();
            if let Some(steam) = SteamSource::discover() {
                catalog.register(steam);
            }

            // The UI may only read images from the sources' artwork folders.
            let scope = app.asset_protocol_scope();
            for dir in catalog.artwork_dirs() {
                scope.allow_directory(&dir, true)?;
            }

            let library = Library::load(app.path().app_data_dir()?.join("library.json"))?;
            app.manage(AppState {
                catalog,
                library: Mutex::new(library),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::installed_games,
            commands::library,
            commands::add_game,
            commands::remove_game,
            commands::launch_game,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Avalon");
}
