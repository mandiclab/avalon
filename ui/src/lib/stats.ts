// Figures over every game you own.

import type { SceneGame } from "./stage.svelte";
import type { Game } from "./types";

/** Hours played over all of them (a merged game's hours count once, in the game it joined), whole hours. */
export function totalHours(owned: Game[]): number {
  const absorbed = new Set(owned.flatMap((game) => game.merged));
  const minutes = owned.reduce((sum, game) => sum + (absorbed.has(game.id) ? 0 : (game.playtime ?? 0)), 0);
  return Math.round(minutes / 60);
}

/** Every achievement of it is unlocked (and it has some). */
export const isPerfect = ({ achievements }: Game): boolean => achievements !== null && achievements.total > 0 && achievements.unlocked >= achievements.total;

/** What a shelf's scene is told of a game. */
export const sceneGame = (game: Game): SceneGame => ({ hours: (game.playtime ?? 0) / 60, perfect: isPerfect(game) });

/**
 * Games with every achievement unlocked: each is a trophy. A game merged into
 * another counts once, as the game it joined.
 */
export function perfectGames(owned: Game[]): Game[] {
  const absorbed = new Set(owned.flatMap((game) => game.merged));
  return owned.filter((game) => !absorbed.has(game.id) && isPerfect(game));
}
