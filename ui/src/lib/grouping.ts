import type { Game } from "./types";

export interface Section {
  letter: string;
  games: Game[];
}

const OTHER = "#";

/** Groups games (already sorted by title) under their first letter; digits and symbols go under "#" first. */
export function byFirstLetter(games: Game[]): Section[] {
  const sections = new Map<string, Game[]>();
  for (const game of games) {
    const letter = firstLetter(game.title);
    const section = sections.get(letter);
    if (section) section.push(game);
    else sections.set(letter, [game]);
  }
  return [...sections]
    .map(([letter, games]) => ({ letter, games }))
    .sort((a, b) => (a.letter === OTHER ? -1 : b.letter === OTHER ? 1 : a.letter.localeCompare(b.letter)));
}

function firstLetter(title: string): string {
  const letter = title.normalize("NFD").replace(/\p{M}/gu, "").charAt(0).toUpperCase();
  return /[A-Z]/.test(letter) ? letter : OTHER;
}
