// Typed access to the Rust commands (src-tauri/src/commands.rs).

import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { Achievement, Friend, GameDetails, Download, Game, GameId, Image, Profile, Shelf } from "./types";

export const api = {
  allGames: () => invoke<Game[]>("all_games"),
  library: () => invoke<Game[]>("library"),
  hiddenGames: () => invoke<Game[]>("hidden_games"),
  /** Returns the home row, which may have lost the game. */
  hideGame: (id: GameId) => invoke<Game[]>("hide_game", { id }),
  /** Returns the games still hidden. */
  unhideGame: (id: GameId) => invoke<Game[]>("unhide_game", { id }),
  shelves: () => invoke<Shelf[]>("shelves"),
  reorderShelves: (ids: string[]) => invoke<Shelf[]>("reorder_shelves", { ids }),
  setShelfHidden: (id: string, hidden: boolean) => invoke<Shelf[]>("set_shelf_hidden", { id, hidden }),
  setShelfPinned: (id: string, pinned: boolean) => invoke<Shelf[]>("set_shelf_pinned", { id, pinned }),
  reorderShelf: (id: string, games: GameId[]) => invoke<Shelf[]>("reorder_shelf", { id, games }),
  profile: () => invoke<Profile | null>("profile"),
  /** Opens Steam's store in Big Picture; avalon hides until Big Picture closes. */
  openStore: () => invoke<void>("open_store"),
  /** Whether a Steam Web API key is saved (for friends). */
  steamKeySaved: () => invoke<boolean>("steam_key_saved"),
  /** Opens Steam's page where a key is made, in the browser. */
  steamKeyPage: () => invoke<void>("steam_key_page"),
  /** Saves the key in `text` (pasted), or on the clipboard when null, once Steam accepts it. */
  steamKeySave: (text: string | null) => invoke<void>("steam_key_save", { text }),
  steamKeyRemove: () => invoke<void>("steam_key_remove"),
  /** The friends, in a game first; null without a key. */
  friends: () => invoke<Friend[] | null>("friends"),
  /** More about a game: its description and who made it. */
  gameDetails: (ids: GameId[]) => invoke<GameDetails | null>("game_details", { ids }),
  achievements: (ids: GameId[]) => invoke<Achievement[]>("achievements", { ids }),
  addGame: (id: GameId) => invoke<Game[]>("add_game", { id }),
  removeGame: (id: GameId) => invoke<Game[]>("remove_game", { id }),
  reorderLibrary: (ids: GameId[]) => invoke<Game[]>("reorder_library", { ids }),
  mergeStats: (main: GameId, other: GameId) => invoke<Game[]>("merge_stats", { main, other }),
  unmergeStats: (main: GameId) => invoke<Game[]>("unmerge_stats", { main }),
  /** Starts a game or, if it is not installed, opens Steam's install dialog. */
  launchGame: (id: GameId) => invoke<void>("launch_game", { id }),
  /** Starts an installed game with avalon in front until it runs (src-tauri/src/play.rs). */
  startGame: (id: GameId) => invoke<void>("start_game", { id }),
  /** Stops waiting for the game to start: avalon lets go of the front. */
  stopWaiting: () => invoke<void>("stop_waiting"),
  downloads: () => invoke<Download[]>("downloads"),
  exitApp: () => invoke<void>("exit_app"),
  shutDown: () => invoke<void>("shut_down"),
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
