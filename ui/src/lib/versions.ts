import type { Game, Version } from "./types";

/**
 * What Play starts for a game: itself, or the game merged into it that the
 * user chose to play in its place (the original is shown, its remaster starts).
 * Whether it can be played or is downloading is about this one.
 */
export function played(game: Game): Version {
  return game.versions.find((version) => version.id === game.plays) ?? game;
}
