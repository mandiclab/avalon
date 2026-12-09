// Typed access to the Rust commands (src-tauri/src/commands.rs).

import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { Game, GameId, Image } from "./types";

export const api = {
  allGames: () => invoke<Game[]>("all_games"),
  library: () => invoke<Game[]>("library"),
  addGame: (id: GameId) => invoke<Game[]>("add_game", { id }),
  removeGame: (id: GameId) => invoke<Game[]>("remove_game", { id }),
  reorderLibrary: (ids: GameId[]) => invoke<Game[]>("reorder_library", { ids }),
  launchGame: (id: GameId) => invoke<void>("launch_game", { id }),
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
