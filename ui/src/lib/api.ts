// Typed access to the Rust commands (src-tauri/src/commands.rs).

import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { Game, GameId, Image } from "./types";

export const api = {
  installedGames: () => invoke<Game[]>("installed_games"),
  library: () => invoke<Game[]>("library"),
  addGame: (id: GameId) => invoke<Game[]>("add_game", { id }),
  removeGame: (id: GameId) => invoke<Game[]>("remove_game", { id }),
  launchGame: (id: GameId) => invoke<void>("launch_game", { id }),
};

/** A URL the webview can load for `image`. */
export function imageSrc(image: Image | null): string | undefined {
  if (!image) return undefined;
  return image.kind === "file" ? convertFileSrc(image.value) : image.value;
}
