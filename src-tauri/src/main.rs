// Release builds on Windows are GUI apps: no console window behind the launcher.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod remote_images;
mod system;

use std::sync::{Arc, Mutex};

use avalon_core::{Catalog, Library};
use avalon_steam::SteamSource;
use remote_images::RemoteImages;
use tauri::Manager;

/// Shared state behind every command.
pub struct AppState {
    catalog: Catalog,
    library: Mutex<Library>,
}

fn main() {
    tauri::Builder::default()
        .register_asynchronous_uri_scheme_protocol(
            remote_images::SCHEME,
            |ctx, request, responder| {
                let images = Arc::clone(&ctx.app_handle().state::<Arc<RemoteImages>>());
                tauri::async_runtime::spawn_blocking(move || {
                    responder.respond(images.respond(request.uri()));
                });
            },
        )
        .setup(|app| {
            let mut catalog = Catalog::new();
            if let Some(steam) = SteamSource::discover() {
                catalog.register(steam);
            }

            // The UI may only read local images from the sources' artwork folders.
            let scope = app.asset_protocol_scope();
            for dir in catalog.artwork_dirs() {
                scope.allow_directory(&dir, true)?;
            }

            let paths = app.path();
            let library = Library::load(paths.app_data_dir()?.join("library.json"))?;
            let images = RemoteImages::new(paths.app_cache_dir()?.join("images"));

            app.manage(AppState {
                catalog,
                library: Mutex::new(library),
            });
            app.manage(Arc::new(images));
            system::watch_guide_button(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::all_games,
            commands::library,
            commands::add_game,
            commands::remove_game,
            commands::reorder_library,
            commands::launch_game,
            system::exit_app,
            system::shut_down,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start avalon");
}
