// Figures over every game you own.

import type { Game } from "./types";

/**
 * Games with every achievement unlocked: each is a diamond, like a platinum
 * trophy. A game merged into another counts once, as the game it joined.
 */
export function perfectGames(owned: Game[]): number {
  const absorbed = new Set(owned.flatMap((game) => game.merged));
  return owned.filter((game) => {
    const record = game.achievements;
    return !absorbed.has(game.id) && record !== null && record.total > 0 && record.unlocked >= record.total;
  }).length;
}
