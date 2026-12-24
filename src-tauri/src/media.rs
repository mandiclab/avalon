//! The user's own music, films and series: the commands around `avalon-media`.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

use avalon_media::{
    Folder, Hidden, Intros, Kind, Library, MediaLibrary, Place, Source, Ticket, Titles, folders_in,
    playlists::{self, Playlists},
};
use tauri::{AppHandle, Manager, State, ipc::Channel};

use crate::{
    commands::{CommandError, CommandResult},
    drives, film,
    remote_images::cache_file_name,
    thumbnail,
};

/// The library, read from the disk only once it is asked for.
pub struct Media {
    data: PathBuf,
    cache: PathBuf,
    library: OnceLock<MediaLibrary>,
    /// One small picture is made at a time.
    drawing: Mutex<()>,
    /// Where the titles of the series are.
    intros: OnceLock<Mutex<Intros>>,
    /// The user wants something: no more listening for now.
    busy: AtomicBool,
}

impl Media {
    pub fn new(app: &AppHandle) -> tauri::Result<Self> {
        let paths = app.path();
        Ok(Self {
            data: paths.app_data_dir()?.join("media"),
            cache: paths.app_cache_dir()?.join("media"),
            library: OnceLock::new(),
            drawing: Mutex::default(),
            intros: OnceLock::new(),
            busy: AtomicBool::new(false),
        })
    }

    pub fn library(&self) -> &MediaLibrary {
        self.library
            .get_or_init(|| MediaLibrary::open(&self.data, &self.cache))
    }

    fn intros(&self) -> MutexGuard<'_, Intros> {
        self.intros
            .get_or_init(|| Mutex::new(Intros::open(self.cache.join("intros.json"))))
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// A small picture of a video or of a large picture, made once; none where it cannot be made.
    fn thumbnail(&self, path: &Path) -> Option<PathBuf> {
        let modified = fs::metadata(path).ok()?.modified().ok()?;
        let name = cache_file_name(&format!("{}|{modified:?}.png", path.display()));
        let small = self.cache.join("small").join(name);
        if small.exists() {
            return Some(small);
        }
        let _one = self.drawing.lock().unwrap_or_else(PoisonError::into_inner);
        if !small.exists() {
            fs::create_dir_all(small.parent()?).ok()?;
            thumbnail::make(path, &small).ok()?;
        }
        Some(small)
    }
}

/// Everything there is; `look` first goes through the folders again.
#[tauri::command(async)]
pub fn media_library(
    app: AppHandle,
    media: State<'_, Media>,
    look: bool,
) -> CommandResult<Library> {
    let library = media.library();
    if look {
        library.look();
    }
    // The interface plays the songs itself, and shows the pictures beside the films.
    let scope = app.asset_protocol_scope();
    let library = library.library();
    let folders = library
        .sources
        .iter()
        .map(|source| source.folder.path.clone());
    for dir in folders.chain([media.cache.clone()]) {
        scope
            .allow_directory(dir, true)
            .map_err(|e| CommandError::from(e.to_string()))?;
    }
    Ok(library)
}

/// Asks the internet about the films and series not known yet; `news` each time something came.
#[tauri::command]
pub async fn media_look_up(app: AppHandle, news: Channel<()>) {
    let task = move || {
        app.state::<Media>().library().look_up(|| {
            let _ = news.send(());
        });
    };
    let _ = tauri::async_runtime::spawn_blocking(task).await;
}

#[tauri::command]
pub async fn media_thumbnail(app: AppHandle, path: PathBuf) -> Option<PathBuf> {
    tauri::async_runtime::spawn_blocking(move || app.state::<Media>().thumbnail(&path))
        .await
        .ok()
        .flatten()
}

/// The folders in `path` for the user to go through, or without it where to
/// begin: their own folders, then the disks.
#[tauri::command(async)]
pub fn media_places(app: AppHandle, kind: Kind, path: Option<PathBuf>) -> Vec<Place> {
    if let Some(path) = path {
        return folders_in(&path, kind);
    }
    let paths = app.path();
    let own = [
        (paths.video_dir(), "Videos"),
        (paths.audio_dir(), "Music"),
        (paths.download_dir(), "Downloads"),
        (paths.desktop_dir(), "Desktop"),
        (paths.document_dir(), "Documents"),
    ];
    let own = own
        .into_iter()
        .filter_map(|(path, name)| Some((path.ok()?, name.to_owned())));
    own.chain(drives::all())
        .filter(|(path, _)| path.is_dir())
        .map(|(path, name)| Place::new(path, name, kind))
        .collect()
}

#[tauri::command(async)]
pub fn media_folders_add(media: State<'_, Media>, folders: Vec<Folder>) -> CommandResult<()> {
    media
        .library()
        .add_folders(folders)
        .map_err(|e| CommandError::from(format!("could not save the folders: {e}")))
}

/// avalon no longer looks in it; the folder stays as it is.
#[tauri::command(async)]
pub fn media_folder_remove(media: State<'_, Media>, folder: Folder) -> CommandResult<()> {
    media
        .library()
        .remove_folder(&folder)
        .map_err(|e| CommandError::from(format!("could not save the folders: {e}")))
}

/// The folders it looks in.
#[tauri::command(async)]
pub fn media_sources(media: State<'_, Media>) -> Vec<Source> {
    media.library().sources()
}

/// The user does not want to see it any more; the files stay as they are.
#[tauri::command(async)]
pub fn media_hide(media: State<'_, Media>, one: Hidden) -> CommandResult<()> {
    media.library().hide(one).map_err(not_saved)
}

#[tauri::command(async)]
pub fn media_unhide(media: State<'_, Media>, one: Hidden) -> CommandResult<()> {
    media.library().unhide(&one).map_err(not_saved)
}

fn not_saved(cause: std::io::Error) -> CommandError {
    CommandError::from(format!("could not save what is hidden: {cause}"))
}

#[tauri::command(async)]
pub fn media_mark(media: State<'_, Media>, films: Vec<PathBuf>, seen: bool) {
    media.library().mark(&films, seen);
}

/// Looks for the titles of the series being watched, until they are known or the user wants something.
#[tauri::command]
pub async fn media_intros(app: AppHandle) {
    let task = move || {
        let media = app.state::<Media>();
        media.busy.store(false, Ordering::Relaxed);
        // One at a time; the last one is only just stopping.
        let mut intros = media.intros();
        if !film::listens() {
            return;
        }
        let busy = || media.busy.load(Ordering::Relaxed);
        let seasons = media.library().being_watched();
        while !busy() && intros.step(&seasons, |path| film::listen(path, &media.cache, busy)) {}
    };
    let _ = tauri::async_runtime::spawn_blocking(task).await;
}

/// The user wants something: enough for now.
#[tauri::command]
pub fn media_intros_rest(media: State<'_, Media>) {
    media.busy.store(true, Ordering::Relaxed);
}

/// Where the titles of an episode are, if they were found.
#[tauri::command(async)]
pub fn media_intro(media: State<'_, Media>, path: PathBuf) -> Option<Titles> {
    media.busy.store(true, Ordering::Relaxed);
    media.intros().of(&path)
}

/// The tickets of the films seen to their end, the last one first.
#[tauri::command(async)]
pub fn media_tickets(media: State<'_, Media>) -> Vec<Ticket> {
    media.library().tickets()
}

#[tauri::command(async)]
pub fn media_ticket_away(media: State<'_, Media>, number: u32) {
    media.library().throw_ticket_away(number);
}

/// The Home list and the user's playlists.
#[tauri::command(async)]
pub fn media_lists(media: State<'_, Media>) -> Playlists {
    playlists::read(&media.data)
}

/// The songs of a playlist, or without a name of the Home list, are these now.
#[tauri::command]
pub fn media_list_keep(
    media: State<'_, Media>,
    name: Option<String>,
    songs: Vec<PathBuf>,
) -> CommandResult<()> {
    playlists::keep(&media.data, name.as_deref(), &songs).map_err(list_not_saved)
}

/// A new playlist; answers with its name.
#[tauri::command]
pub fn media_list_make(
    media: State<'_, Media>,
    name: String,
    songs: Vec<PathBuf>,
) -> CommandResult<String> {
    playlists::make(&media.data, &name, &songs).map_err(list_not_saved)
}

/// Answers with the name it has now.
#[tauri::command]
pub fn media_list_rename(
    media: State<'_, Media>,
    name: String,
    to: String,
) -> CommandResult<String> {
    playlists::rename(&media.data, &name, &to).map_err(list_not_saved)
}

/// The songs stay as they are.
#[tauri::command]
pub fn media_list_remove(media: State<'_, Media>, name: String) -> CommandResult<()> {
    playlists::remove(&media.data, &name).map_err(list_not_saved)
}

fn list_not_saved(cause: std::io::Error) -> CommandError {
    CommandError::from(format!("could not save the list: {cause}"))
}
