// The trophies of the games with every achievement, for their cabinet. Kept
// between visits: it opens with what was there, and what is new comes in. The
// player can put some away; which ones is kept on this computer.

import { api } from "./api";
import { day, hoursOf } from "./format";
import { say } from "./lang";
import type { Story } from "./trophy/engraving";
import type { Game, GameId, Trophy } from "./types";

const HIDDEN_KEY = "avalon.trophies-hidden";

class Trophies {
  /** The newest first; null until read once. */
  all = $state.raw<Trophy[] | null>(null);
  /** The games whose trophies are put away. */
  hidden = $state.raw<GameId[]>(readHidden());

  hide(game: GameId, on: boolean): void {
    const others = this.hidden.filter((id) => id !== game);
    this.hidden = on ? [...others, game] : others;
    localStorage.setItem(HIDDEN_KEY, JSON.stringify(this.hidden));
  }
}

function readHidden(): GameId[] {
  try {
    return JSON.parse(localStorage.getItem(HIDDEN_KEY) ?? "[]");
  } catch {
    return [];
  }
}

export const trophies = new Trophies();

/** `ask`: also of the network, how rare the achievements are it was never heard of. */
export async function readTrophies(ask = false): Promise<void> {
  const read = await api.trophies(ask);
  // Nothing new, as most of the time: nothing on screen is touched.
  if (JSON.stringify(read) !== JSON.stringify(trophies.all)) trophies.all = read;
}

/** What a trophy's block says; `number`: which one it was, the first is 1. */
export function storyOf(game: Game, { won, last, rarest }: Trophy, number: number): Story {
  return {
    day: won === null ? null : day(won),
    achievements: game.achievements?.total ?? 0,
    last,
    rarest: rarest && { name: rarest.name, percent: percentOf(rarest.percent) },
    played: hoursOf(game.playtime ?? 0),
    number,
  };
}

/** A share of all players: "0.4", "12". */
export const percentOf = (percent: number) => (percent < 10 ? say.decimal(Math.max(percent, 0.1), 1) : String(Math.round(percent)));
