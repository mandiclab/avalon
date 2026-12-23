// A game's achievements in order, and what is said about one, the same on the
// game's page and in the overlay.

import { day } from "./format";
import { say } from "./lang";
import type { Achievement } from "./types";

/** How the achievements are put in order. */
export const SORTS = ["recent", "rare", "common", "name"] as const;
export type Sort = (typeof SORTS)[number];
export const SORT_NAMES: Record<Sort, string> = {
  recent: say.achievements.recent,
  rare: say.achievements.rare,
  common: say.achievements.common,
  name: say.common.aToZ,
};

/** Which of them are shown. */
export const SHOWS = ["all", "unlocked", "locked"] as const;
export type Show = (typeof SHOWS)[number];
export const SHOW_NAMES: Record<Show, string> = { all: say.achievements.all, unlocked: say.achievements.unlocked, locked: say.achievements.locked };

/** The orders that mean something for what is shown: nothing locked is newer than the rest. */
export function sortsFor(show: Show): readonly Sort[] {
  return show === "locked" ? SORTS.filter((sort) => sort !== "recent") : SORTS;
}

export function shownOf(list: Achievement[], show: Show): Achievement[] {
  return show === "all" ? list : list.filter((a) => (a.unlockedAt !== null) === (show === "unlocked"));
}

/** An achievement fewer players than this (in percent) have is a rare one. */
const RARE = 10;

/** Unlocked first, then locked, each in the chosen order (locked ones by
    "Newest" go most common first: the nearest to reach). */
export function inOrder(list: Achievement[], sort: Sort = "recent"): Achievement[] {
  const rarity = (a: Achievement) => a.rarity ?? 101;
  const common = (a: Achievement, b: Achievement) => (b.rarity ?? -1) - (a.rarity ?? -1);
  const by: Record<Sort, (a: Achievement, b: Achievement) => number> = {
    recent: (a, b) => (b.unlockedAt ?? 0) - (a.unlockedAt ?? 0) || common(a, b),
    rare: (a, b) => rarity(a) - rarity(b),
    common,
    name: (a, b) => a.name.localeCompare(b.name),
  };
  return [
    ...list.filter((a) => a.unlockedAt !== null).sort(by[sort]),
    ...list.filter((a) => a.unlockedAt === null).sort(sort === "recent" ? common : by[sort]),
  ];
}

export function isRare(a: Achievement): boolean {
  return a.rarity !== null && a.rarity < RARE;
}

/** Its name and everything else about it in one line; what a hidden one is stays secret until unlocked. */
export function described(a: Achievement): { name: string; line: string } {
  const secret = a.hidden && a.unlockedAt === null;
  const when = a.unlockedAt === null ? say.achievements.locked : a.unlockedAt > 0 ? say.achievements.unlockedOn(day(a.unlockedAt)) : say.achievements.unlocked;
  const share = a.rarity === null ? null : say.achievements.share(say.decimal(a.rarity, a.rarity < 10 ? 1 : 0));
  return {
    name: secret ? say.achievements.hidden : a.name,
    line: [secret ? say.achievements.hiddenLine : a.description, when, share].filter(Boolean).join(" · "),
  };
}
