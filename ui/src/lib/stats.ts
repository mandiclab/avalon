// Figures over every game you own.

import type { Game } from "./types";

/** Hours played over all of them (a merged game's hours count once, in the game it joined), whole hours. */
export function totalHours(owned: Game[]): number {
  const absorbed = new Set(owned.flatMap((game) => game.merged));
  const minutes = owned.reduce((sum, game) => sum + (absorbed.has(game.id) ? 0 : (game.playtime ?? 0)), 0);
  return Math.round(minutes / 60);
}

/** Every achievement of it is unlocked (and it has some). */
export const isPerfect = ({ achievements }: Game): boolean => achievements !== null && achievements.total > 0 && achievements.unlocked >= achievements.total;

/**
 * Games with every achievement unlocked: each is a diamond, like a platinum
 * trophy. A game merged into another counts once, as the game it joined.
 */
export function perfectGames(owned: Game[]): number {
  const absorbed = new Set(owned.flatMap((game) => game.merged));
  return owned.filter((game) => !absorbed.has(game.id) && isPerfect(game)).length;
}
