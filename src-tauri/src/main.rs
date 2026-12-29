// Release builds on Windows are GUI apps: no console window behind the launcher.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(feature = "addons")]
mod addons;
mod artwork;
mod backup;
mod browser;
mod commands;
mod desktop;
mod drives;
mod feed;
mod film;
mod front;
mod gallery;
mod game_music;
mod game_window;
#[cfg(windows)]
mod icon;
mod layers;
mod log;
mod manual;
mod media;
mod mouse;
mod overlay;
mod pads;
mod pairing;
mod pause;
mod phone;
mod play;
mod remote_images;
mod screens;
mod sleep;
mod sound;
mod stood;
mod storage;
mod store;
mod system;
mod thumbnail;
#[cfg(feature = "updates")]
mod updates;

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use artwork::CustomArt;
use avalon_core::{Catalog, Library};
use avalon_steam::SteamSource;
use manual::Manuals;
use remote_images::RemoteImages;
use screens::Screens;
use tauri::{Manager, RunEvent, WebviewWindowBuilder, webview::PageLoadEvent};

/// Shared state behind every command.
pub struct AppState {
    catalog: Catalog,
    library: Mutex<Library>,
    art: CustomArt,
}

/// The commands the interface can call; with addons, theirs too.
macro_rules! handler {
    ($($extra:path),* $(,)?) => {
        tauri::generate_handler![
            commands::all_games,
            commands::hidden_games,
            commands::hide_game,
            commands::unhide_game,
            commands::rename_game,
            commands::shelves,
            commands::reorder_shelves,
            commands::set_shelf_hidden,
            commands::set_shelf_pinned,
            commands::set_shelf_theme,
            commands::game_boxes,
            commands::set_game_box,
            commands::reorder_shelf,
            commands::put_on_shelf,
            commands::profile,
            commands::achievements,
            commands::game_details,
            commands::trophies,
            commands::store_page,
            commands::patch_notes,
            commands::manage_game,
            artwork::artwork_choose,
            artwork::artwork_reset,
            gallery::gallery_ready,
            gallery::gallery_key,
            gallery::gallery_pictures,
            gallery::gallery_take,
            manual::manual,
            manual::manual_files,
            manual::manual_choose,
            manual::manual_remove,
            commands::library,
            commands::add_game,
            commands::remove_game,
            commands::reorder_library,
            commands::merge_stats,
            commands::unmerge_stats,
            commands::set_played_version,
            commands::launch_game,
            commands::downloads,
            storage::storage,
            feed::feed,
            feed::feed_renew,
            feed::feed_saw,
            feed::wishlist,
            overlay::overlay_playing,
            overlay::overlay_close,
            overlay::overlay_keyboard_close,
            overlay::overlay_mouse,
            overlay::overlay_pause,
            overlay::overlay_quit,
            overlay::overlay_to_avalon,
            pads::mouse_strike,
            pads::mouse_write,
            pads::pads_batteries,
            pads::pads_dress,
            pads::pads_follow,
            pads::pads_place,
            pads::pads_rumble,
            phone::phone_state,
            phone::phone_on,
            phone::phone_off,
            phone::phone_renew,
            phone::phone_tell,
            pairing::pairing_begin,
            pairing::pairing_end,
            pairing::pairing_again,
            pairing::pairing_bluetooth_on,
            screens::screens,
            screens::screen_try,
            screens::screen_keep,
            sound::sound,
            sound::sound_volume,
            sound::sound_output,
            store::open_store,
            play::start_game,
            play::stop_waiting,
            play::resume_game,
            play::quit_game,
            browser::browser_open,
            browser::browser_asked,
            browser::browser_begin,
            browser::browser_layout,
            browser::browser_visit,
            browser::browser_go,
            browser::browser_mouse,
            browser::browser_key,
            browser::browser_tell,
            browser::browser_zoom,
            browser::browser_answer,
            browser::browser_end,
            browser::browser_hide,
            browser::browser_forget,
            browser::browser_playing,
            browser::browser_tabs,
            browser::browser_close,
            browser::browser_front,
            browser::browser_order,
            browser::browser_hush,
            media::media_library,
            media::media_look_up,
            media::media_thumbnail,
            media::media_sources,
            media::media_hide,
            media::media_unhide,
            media::media_places,
            media::media_folders_add,
            media::media_folder_remove,
            media::media_mark,
            media::media_tickets,
            media::media_ticket_away,
            media::media_intros,
            media::media_intros_rest,
            media::media_intro,
            game_music::game_music_before,
            game_music::game_music_songs,
            game_music::game_music_song,
            game_music::game_music_make_folders,
            game_music::game_music_open_folder,
            film::film_open,
            film::film_asked,
            film::film_get_player,
            film::film_begin,
            film::film_control,
            film::film_end,
            film::film_hide,
            backup::backup_save,
            backup::backup_open,
            backup::backup_restore,
            system::exit_app,
            system::shut_down,
            system::restart,
            system::sleep,
            #[cfg(feature = "updates")]
            updates::update_own,
            #[cfg(feature = "updates")]
            updates::update_look,
            #[cfg(feature = "updates")]
            updates::update_get,
            #[cfg(feature = "updates")]
            updates::update_put,
            log::note_failure,
            log::save_report,
            $($extra),*
        ]
    };
}

fn main() {
    let builder = tauri::Builder::default();
    #[cfg(feature = "addons")]
    let builder = addons::register(builder).invoke_handler(handler![
        addons::addons_list,
        addons::addons_install,
        addons::addons_set_enabled,
        addons::addons_uninstall,
        addons::addons_open_folder,
        addons::addons_files,
        addons::addons_folders,
        addons::addons_make_folder,
        addons::addons_tags,
        addons::addons_set_setting,
    ]);
    #[cfg(not(feature = "addons"))]
    let builder = builder.invoke_handler(handler![]);
    #[cfg(feature = "updates")]
    let builder = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updates::Updates::default());
    builder
        .register_asynchronous_uri_scheme_protocol(
            remote_images::SCHEME,
            |ctx, request, responder| {
                let images = Arc::clone(&ctx.app_handle().state::<Arc<RemoteImages>>());
                tauri::async_runtime::spawn_blocking(move || {
                    responder.respond(images.respond(request.uri()));
                });
            },
        )
        .on_page_load(|webview, page| {
            // avalon opens ready for the controller: once its page is up, its
            // window gets the front and the page in it the focus. Without it the
            // page hears nothing until it is clicked. Only the first time, never
            // when the page is loaded again.
            static FOCUSED: AtomicBool = AtomicBool::new(false);
            if webview.label() == "main"
                && page.event() == PageLoadEvent::Finished
                && !FOCUSED.swap(true, Ordering::Relaxed)
            {
                let _ = webview.window().set_focus();
                let _ = webview.set_focus();
            }
        })
        .setup(|app| {
            let paths = app.path();
            log::begin(&paths.app_log_dir()?);
            // Before anything of the user's is read.
            let restored = backup::take_over(&paths.app_data_dir()?);

            let mut catalog = Catalog::new();
            if let Some(steam) = SteamSource::discover() {
                catalog.register(steam.with_cache(paths.app_cache_dir()?.join("steam")));
            }

            let library = Library::load(paths.app_data_dir()?.join("library.json"))?;
            let art = CustomArt::new(paths.app_data_dir()?.join("artwork"));
            let images = RemoteImages::new(paths.app_cache_dir()?.join("images"));

            let manuals = Manuals::new(
                paths.app_data_dir()?.join("manuals"),
                paths.app_cache_dir()?.join("manuals"),
            );

            // The UI may only read local files from the sources' artwork and
            // screenshot folders, the user's own art and the manuals.
            let scope = app.asset_protocol_scope();
            for dir in catalog.artwork_dirs() {
                scope.allow_directory(&dir, true)?;
            }
            scope.allow_directory(art.dir(), true)?;
            for dir in manuals.dirs() {
                scope.allow_directory(dir, true)?;
            }

            app.manage(AppState {
                catalog,
                library: Mutex::new(library),
                art,
            });
            app.manage(Arc::new(images));
            app.manage(manuals);
            app.manage(gallery::Gallery::new(
                paths.app_config_dir()?.join("steamgriddb-key"),
            ));
            app.manage(browser::Asked::default());
            app.manage(film::Asked::default());
            app.manage(media::Media::new(app.handle())?);
            app.manage(feed::Feeds::open(&paths.app_data_dir()?));
            app.manage(game_music::GameMusic::open(
                &paths.app_data_dir()?,
                &paths.app_cache_dir()?,
            ));

            // Up to 4.0 avalon could keep a Steam Web API key here, for friends. Nothing uses it any more.
            let _ = std::fs::remove_file(paths.app_config_dir()?.join("steam-web-api-key"));

            // The screen first, then the window, which opens on it.
            app.manage(Arc::new(Screens::open(
                app.path().app_config_dir()?.join("screen.json"),
            )));
            let window = app.config().app.windows.first().expect("avalon's window");
            let mut window = WebviewWindowBuilder::from_config(app.handle(), window)?;
            if let Some(script) = restored.and_then(|kept| backup::script(&kept, backup::now())) {
                window = window.initialization_script(script);
            }
            let main = window.build()?;
            #[cfg(windows)]
            if let Ok(window) = main.hwnd() {
                let _ = icon::wear(windows::Win32::Foundation::HWND(window.0));
            }
            screens::watch(app.handle(), &main);
            log::watch(&main);

            overlay::setup(app.handle())?;
            pads::watch(app.handle().clone());
            phone::open(app.handle(), &app.path().app_config_dir()?);
            #[cfg(feature = "addons")]
            addons::setup(app)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to start avalon")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                pause::resume();
                mouse::undress();
                app.state::<Arc<Screens>>().close();
                log::end();
            }
        });
}
