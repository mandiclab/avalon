// Finding one of the user's own things by its name: a game, a film, a series, an
// album, a song, a video. The names are made ready once, as the search opens
// (there can be thousands of songs), and each letter only goes through them.

import type { Clip, Film, Library, Series, Album, Song } from "./media/library.svelte";
import { nameOf } from "./media/library.svelte";
import type { Game } from "./types";

export type Thing =
  | { kind: "game"; game: Game }
  | { kind: "film"; film: Film }
  | { kind: "series"; series: Series }
  | { kind: "album"; album: Album }
  | { kind: "song"; song: Song; album: Album }
  | { kind: "video"; clip: Clip };

interface Entry {
  thing: Thing;
  /** Its name as it is compared, with a space before each word. */
  name: string;
  /** Who made it. */
  by: string;
  /** Of two that fit as well, the one with more goes first. */
  weight: number;
}

const KINDS: Thing["kind"][] = ["game", "film", "series", "album", "song", "video"];
/** So many of a kind at most, while there are others. */
const OF_A_KIND = 3;

/** Small letters, without accents and signs: "Pokémon: Ž" is "pokemon z". */
export function plain(text: string): string {
  let small = text.toLowerCase();
  // Most names have only plain letters, and are done with sooner.
  if (/[^\x00-\x7f]/.test(small)) small = small.normalize("NFD").replace(/\p{M}|’/gu, "").replace(/đ/g, "d");
  return small
    .replace(/['`]/g, "")
    .replace(/[^\p{L}\p{N}]+/gu, " ")
    .trim();
}

function entry(thing: Thing, title: string, by = "", weight = 0): Entry {
  return { thing, name: ` ${plain(title)}`, by: by && plain(by), weight };
}

/** The first letters of its words: "gta". */
const initials = (name: string) => name.replace(/ (.)[^ ]*/g, "$1");

export function prepare(games: Game[], library: Library | null): Entry[] {
  return [
    ...games.map((game) => entry({ kind: "game", game }, game.title, "", game.playtime ?? 0)),
    ...(library?.films ?? []).map((film) => entry({ kind: "film", film }, nameOf(film), "", film.added)),
    ...(library?.series ?? []).map((series) => entry({ kind: "series", series }, nameOf(series), "", series.added)),
    ...(library?.albums ?? []).flatMap((album) => [
      entry({ kind: "album", album }, album.title, album.artist),
      ...album.songs.map((song) => entry({ kind: "song", song, album }, song.title, song.artist ?? album.artist)),
    ]),
    ...(library?.clips ?? []).map((clip) => entry({ kind: "video", clip }, clip.title, "", clip.added)),
  ];
}

/** How well it fits, 0 the best; -1: not at all. */
function fit({ name, by }: Entry, written: string, parts: string[]): number {
  if (name.startsWith(written, 1)) return name.length === written.length + 1 ? 0 : 1;
  if (parts.every((part) => name.includes(` ${part}`))) return 2;
  // One letter finds only what begins with it.
  if (written.length === 1) return -1;
  if (parts.every((part) => name.includes(part))) return 3;
  if (by && parts.every((part) => name.includes(part) || by.includes(part))) return 4;
  const letters = initials(name);
  return parts.every((part) => name.includes(` ${part}`) || (part.length > 1 && letters.startsWith(part))) ? 2 : -1;
}

/** The best of them for what is written. */
export function find(entries: Entry[], text: string, most: number): Thing[] {
  const written = plain(text);
  if (!written) return [];
  const parts = written.split(" ");
  const fitting = entries
    .map((entry) => ({ entry, fits: fit(entry, written, parts) }))
    .filter(({ fits }) => fits >= 0)
    .sort(
      (a, b) =>
        a.fits - b.fits ||
        KINDS.indexOf(a.entry.thing.kind) - KINDS.indexOf(b.entry.thing.kind) ||
        b.entry.weight - a.entry.weight,
    );
  const count: Partial<Record<Thing["kind"], number>> = {};
  const [first, rest]: (typeof fitting)[] = [[], []];
  for (const one of fitting) {
    const { kind } = one.entry.thing;
    count[kind] = (count[kind] ?? 0) + 1;
    (count[kind] <= OF_A_KIND ? first : rest).push(one);
  }
  const chosen = new Set([...first, ...rest].slice(0, most));
  return fitting.filter((one) => chosen.has(one)).map(({ entry }) => entry.thing);
}
