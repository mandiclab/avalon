// Typed access to the Rust commands (src-tauri/src/commands.rs).

import { Channel, convertFileSrc, invoke } from "@tauri-apps/api/core";
import { say } from "./lang";
import type {
  Achievement,
  ArtworkKind,
  Download,
  FeedCard,
  GalleryPicture,
  Game,
  GameDetails,
  GameId,
  Image,
  Manage,
  Manual,
  PatchNotes,
  Playing,
  Profile,
  Room,
  Screen,
  GameBoxes,
  Shelf,
  Sound,
  StorePage,
  Trophy,
  Wished,
} from "./types";

interface Feed {
  cards: FeedCard[];
  wishes: number | null;
}

/** Minutes the time here is ahead of UTC. */
const hourOffset = () => -new Date().getTimezoneOffset();

export const api = {
  allGames: () => invoke<Game[]>("all_games"),
  library: () => invoke<Game[]>("library"),
  hiddenGames: () => invoke<Game[]>("hidden_games"),
  /** Returns the home row, which may have lost the game. */
  hideGame: (id: GameId) => invoke<Game[]>("hide_game", { id }),
  /** Returns the games still hidden. */
  unhideGame: (id: GameId) => invoke<Game[]>("unhide_game", { id }),
  /** Another name for it, in avalon only; an empty one gives it back the source's. */
  renameGame: (id: GameId, name: string) => invoke<void>("rename_game", { id, name }),
  shelves: () => invoke<Shelf[]>("shelves"),
  reorderShelves: (ids: string[]) => invoke<Shelf[]>("reorder_shelves", { ids }),
  setShelfHidden: (id: string, hidden: boolean) => invoke<Shelf[]>("set_shelf_hidden", { id, hidden }),
  setShelfPinned: (id: string, pinned: boolean) => invoke<Shelf[]>("set_shelf_pinned", { id, pinned }),
  /** null: plain covers. */
  setShelfTheme: (id: string, theme: string | null) => invoke<Shelf[]>("set_shelf_theme", { id, theme }),
  /** The games with a box of their own, each with the shelf theme it is from. */
  gameBoxes: () => invoke<GameBoxes>("game_boxes"),
  /** null: what its shelf wears. */
  setGameBox: (id: GameId, theme: string | null) => invoke<GameBoxes>("set_game_box", { id, theme }),
  reorderShelf: (id: string, games: GameId[]) => invoke<Shelf[]>("reorder_shelf", { id, games }),
  /** Puts a game on a shelf, or takes it off, in avalon only: Steam's collection stays as it is. */
  putOnShelf: (shelf: string, game: GameId, on: boolean) => invoke<Shelf[]>("put_on_shelf", { shelf, game, on }),
  profile: () => invoke<Profile | null>("profile"),
  /** Opens Steam's store in Big Picture, on a game's page if one is given; avalon hides until Big Picture closes. */
  openStore: (id: GameId | null = null) => invoke<void>("open_store", { id }),
  /** The feed as it was last made (at once), without the kinds in `off`; `wishes`: how many games are on the wishlist, once read. */
  feed: (off: string[]) => invoke<Feed>("feed", { offset: hourOffset(), off }),
  /** Made anew; may take as long as the network does. */
  feedRenew: (off: string[]) => invoke<Feed>("feed_renew", { offset: hourOffset(), off }),
  /** The whole wishlist, as the player ordered it, without the games they have by now; null when it cannot be read. */
  wishlist: () => invoke<Wished[] | null>("wishlist"),
  /** A card was under the cursor: seen on three days, it goes. */
  feedSaw: (key: string) => invoke<void>("feed_saw", { offset: hourOffset(), key }),
  /** More about a game, read from this computer. */
  gameDetails: (id: GameId) => invoke<GameDetails | null>("game_details", { id }),
  /** A trophy for every game with all its achievements, the newest first. `ask`: how rare they are is asked of the network where it is not known. */
  trophies: (ask: boolean) => invoke<Trophy[]>("trophies", { ask }),
  /** What its public store page says (kept on disk; asked of the network now and then). */
  storePage: (id: GameId) => invoke<StorePage | null>("store_page", { id }),
  /** What changed in its latest update, if its makers wrote it down. */
  patchNotes: (id: GameId) => invoke<PatchNotes | null>("patch_notes", { id }),
  /** Opens Steam's own window for the game. */
  manageGame: (id: GameId, action: Manage) => invoke<void>("manage_game", { id, action }),
  /** Asks for a picture from this computer for the game; false when none was picked. */
  artworkChoose: (id: GameId, kind: ArtworkKind) => invoke<boolean>("artwork_choose", { id, kind, title: say.files[kind], files: say.files.pictures }),
  /** Back to Steam's own art. */
  /** Art others made (SteamGridDB): whether there is a key for it, and one to try and keep (empty: forgotten). */
  galleryReady: () => invoke<boolean>("gallery_ready"),
  galleryKey: (key: string) => invoke<void>("gallery_key", { key }),
  galleryPictures: (id: GameId, kind: ArtworkKind, page: number) =>
    invoke<{ pictures: GalleryPicture[]; more: boolean }>("gallery_pictures", { id, kind, page }),
  /** Makes one of them the game's art. */
  galleryTake: (id: GameId, kind: ArtworkKind, url: string) => invoke<void>("gallery_take", { id, kind, url }),
  artworkReset: (id: GameId) => invoke<void>("artwork_reset", { id }),
  /** The manual of a game (`ids`: it and the ones merged into it); null when it has none. */
  manual: (ids: GameId[]) => invoke<Manual | null>("manual", { ids }),
  /** Its files on this computer: one PDF, or a picture a page. Downloaded first if need be (`progress`, 0 to 1). */
  manualFiles: (ids: GameId[], progress: (done: number) => void) =>
    invoke<Image[]>("manual_files", { ids, progress: new Channel<number>(progress) }),
  /** Asks for a PDF or pictures from this computer for the game's manual; false when none was picked. */
  manualChoose: (id: GameId) => invoke<boolean>("manual_choose", { id, title: say.files.manual, files: say.files.manualKinds }),
  /** Removes the user's own: back to Steam's, if it has one. */
  manualRemove: (ids: GameId[]) => invoke<void>("manual_remove", { ids }),
  achievements: (ids: GameId[]) => invoke<Achievement[]>("achievements", { ids }),
  addGame: (id: GameId) => invoke<Game[]>("add_game", { id }),
  removeGame: (id: GameId) => invoke<Game[]>("remove_game", { id }),
  reorderLibrary: (ids: GameId[]) => invoke<Game[]>("reorder_library", { ids }),
  mergeStats: (main: GameId, other: GameId) => invoke<Game[]>("merge_stats", { main, other }),
  unmergeStats: (main: GameId) => invoke<Game[]>("unmerge_stats", { main }),
  /** Play on `main` starts `version`: a game merged into it, or itself. */
  setPlayedVersion: (main: GameId, version: GameId) => invoke<Game[]>("set_played_version", { main, version }),
  /** Starts a game or, if it is not installed, opens Steam's install dialog. */
  launchGame: (id: GameId) => invoke<void>("launch_game", { id }),
  /** Starts an installed game with avalon in front until it runs (src-tauri/src/play.rs). */
  startGame: (id: GameId) => invoke<void>("start_game", { id }),
  /** Stops waiting for the game to start: avalon lets go of the front. */
  stopWaiting: () => invoke<void>("stop_waiting"),
  /** The game being played behind avalon, if one is. */
  playing: () => invoke<Playing | null>("overlay_playing"),
  /** Back into that game: avalon steps aside for it again. */
  resumeGame: () => invoke<void>("resume_game"),
  /** Asks that game to close. */
  quitGame: () => invoke<void>("quit_game"),
  /** The disks games are on, and what each game takes up. */
  storage: () => invoke<Room>("storage"),
  downloads: () => invoke<Download[]>("downloads"),
  /** The screens connected, and the one chosen for avalon (null: the main one). */
  screens: () => invoke<{ connected: Screen[]; chosen: Screen | null }>("screens"),
  /** Goes to a screen (null: the main one); kept only once `screenKeep` says so. */
  screenTry: (screen: Screen | null) => invoke<void>("screen_try", { screen }),
  screenKeep: () => invoke<void>("screen_keep"),
  /** How loud the computer is, and what its sound comes out of. */
  sound: () => invoke<Sound>("sound"),
  soundVolume: (level: number) => invoke<void>("sound_volume", { level }),
  soundOutput: (id: string) => invoke<Sound>("sound_output", { id }),
  /** Looks for the titles of the series, until all are known or it is told to rest. */
  mediaIntros: () => invoke<void>("media_intros"),
  mediaIntrosRest: () => invoke<void>("media_intros_rest"),
  /** Opens a web page in avalon's browser (src-tauri/src/browser), or goes back to a tab there. */
  browserOpen: (url: string, tab?: number) => invoke<void>("browser_open", { url, tab }),
  /** Forgets every page visited, with its cookies and sign-ins. */
  browserForget: () => invoke<void>("browser_forget"),
  exitApp: () => invoke<void>("exit_app"),
  shutDown: () => invoke<void>("shut_down"),
  restart: () => invoke<void>("restart"),
  /** The computer sleeps; it wakes with avalon as it was left. */
  sleep: () => invoke<void>("sleep"),
};

/**
 * URLs the webview can load for `images`. Local files go through Tauri's asset
 * protocol; remote images through the `remote` protocol, which caches them on
 * disk (src-tauri/src/remote_images.rs).
 */
export function imageSources(images: Image[]): string[] {
  return images.map((image) =>
    image.kind === "file" ? convertFileSrc(image.value) : convertFileSrc(image.value, "remote"),
  );
}
