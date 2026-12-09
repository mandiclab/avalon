// Typed access to the Rust commands (src-tauri/src/commands.rs).

import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { Game, GameId, Image } from "./types";

export const api = {
  allGames: () => invoke<Game[]>("all_games"),
  library: () => invoke<Game[]>("library"),
  addGame: (id: GameId) => invoke<Game[]>("add_game", { id }),
  removeGame: (id: GameId) => invoke<Game[]>("remove_game", { id }),
  launchGame: (id: GameId) => invoke<void>("launch_game", { id }),
  /** Extra backdrop images; asked once per game per session. */
  gameBackgrounds: (id: GameId) => memo(backgrounds, id, () => invoke<Image[]>("game_backgrounds", { id })),
};

const backgrounds = new Map<GameId, Promise<Image[]>>();

function memo<T>(cache: Map<GameId, Promise<T>>, id: GameId, load: () => Promise<T>): Promise<T> {
  let pending = cache.get(id);
  if (!pending) {
    pending = load();
    cache.set(id, pending);
  }
  return pending;
}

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
