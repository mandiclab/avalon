//! The user's own music, films and series: the commands around `avalon-media`.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock, PoisonError},
};

use avalon_media::{Folder, Kind, Library, MediaLibrary};
use tauri::{AppHandle, Manager, State, ipc::Channel};

use crate::{
    commands::{CommandError, CommandResult},
    remote_images::cache_file_name,
    thumbnail,
};

/// The library, read from the disk only once it is asked for.
pub struct Media {
    data: PathBuf,
    cache: PathBuf,
    /// Where it looks until the user says otherwise.
    usual: Vec<Folder>,
    library: OnceLock<MediaLibrary>,
    /// One small picture is made at a time.
    drawing: Mutex<()>,
}

impl Media {
    pub fn new(app: &AppHandle) -> tauri::Result<Self> {
        let paths = app.path();
        let usual = [
            (paths.audio_dir(), Kind::Music),
            (paths.video_dir(), Kind::Videos),
        ];
        Ok(Self {
            data: paths.app_data_dir()?.join("media"),
            cache: paths.app_cache_dir()?.join("media"),
            usual: usual
                .into_iter()
                .filter_map(|(path, kind)| {
                    Some(Folder {
                        path: path.ok()?,
                        kind,
                    })
                })
                .collect(),
            library: OnceLock::new(),
            drawing: Mutex::default(),
        })
    }

    pub fn library(&self) -> &MediaLibrary {
        self.library
            .get_or_init(|| MediaLibrary::open(&self.data, &self.cache, self.usual.clone()))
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
    let folders = library.folders().into_iter().map(|folder| folder.path);
    for dir in folders.chain([media.cache.clone()]) {
        scope
            .allow_directory(dir, true)
            .map_err(|e| CommandError::from(e.to_string()))?;
    }
    Ok(library.library())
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

/// Lets the user pick a folder to look in too. False if they cancel.
#[tauri::command(async)]
pub fn media_folder_add(media: State<'_, Media>, kind: Kind) -> CommandResult<bool> {
    let title = match kind {
        Kind::Music => "Choose a folder with music",
        Kind::Videos => "Choose a folder with films and series",
    };
    let Some(path) = rfd::FileDialog::new().set_title(title).pick_folder() else {
        return Ok(false);
    };
    media
        .library()
        .add_folder(Folder { path, kind })
        .map_err(|e| CommandError::from(format!("could not save the folder: {e}")))?;
    Ok(true)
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
pub fn media_folders(media: State<'_, Media>) -> Vec<Folder> {
    media.library().folders()
}

#[tauri::command(async)]
pub fn media_mark(media: State<'_, Media>, films: Vec<PathBuf>, seen: bool) {
    media.library().mark(&films, seen);
}
