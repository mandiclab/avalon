// How the user likes Media to look: what each tab shows, in what order, how
// large and in what shape, and which rows its start page has. Saved on this
// computer; what no longer makes sense falls back to how it was made.

import type { Kind } from "./library.svelte";

export type Sort = "title" | "added" | "year" | "rating";
/** The kinds shown as cards; music has a library of its own. */
export type Carded = Exclude<Kind, "music">;
export type Size = "small" | "medium" | "large";
/** Posters as on a wall, or the films' own pictures, wide. */
export type Shape = "posters" | "pictures";
export const ALL = "all";
export const UNSEEN = "unseen";

export interface Look {
  /** Everything, what was not seen yet, or a genre. */
  show: string;
  sort: Sort;
  size: Size;
  shape: Shape;
}

/** The start page's own rows. Any other is a folder the user pinned, by its path. */
export const OWN_ROWS = ["continue", "films", "series", "music", "videos"] as const;

export interface StartRow {
  id: string;
  on: boolean;
}

/** The parts of the music, and what is open in one of them. */
export type Place = "home" | "playlists" | "albums" | "artists" | "folders" | "songs" | "playlist" | "album" | "artist";
/** "own": as they are in the list, or on the album. */
export type SongSort = "own" | "title" | "artist" | "year" | "added" | "quality" | "length";
/** By how good they sound: all, High and Studio, Low, or those that say they have no loss but were made from an MP3. */
export type SongShow = "all" | "high" | "low" | "fake";

export interface SongLook {
  sort: SongSort;
  /** The last one first. */
  turned: boolean;
  show: SongShow;
}

interface Looks {
  tabs: Record<Carded, Look>;
  songs: Record<Place, SongLook>;
  rows: StartRow[];
  /** The chosen film's picture behind everything. */
  background: boolean;
}

export const SORTS: Record<Carded, Sort[]> = {
  films: ["title", "added", "year", "rating"],
  series: ["title", "added", "year", "rating"],
  videos: ["added", "title"],
};
const ANY: SongSort[] = ["title", "artist", "year", "added", "quality", "length"];
export const SONG_SORTS: Record<Place, SongSort[]> = {
  home: ["own", ...ANY],
  playlists: ["title", "added", "length"],
  albums: ANY,
  artists: ["title", "added", "quality", "length"],
  folders: ANY,
  songs: ANY,
  playlist: ["own", ...ANY],
  album: ["own", ...ANY],
  artist: ["own", ...ANY],
};
export const SONG_SHOWS: SongShow[] = ["all", "high", "low", "fake"];
export const SIZES: Size[] = ["small", "medium", "large"];
export const SHAPES: Shape[] = ["posters", "pictures"];

const look = (sort: Sort): Look => ({ show: ALL, sort, size: "medium", shape: "posters" });
const made = (): Looks => ({
  tabs: { films: look("title"), series: look("title"), videos: look("added") },
  songs: Object.fromEntries(Object.entries(SONG_SORTS).map(([place, [sort]]) => [place, { sort, turned: false, show: "all" }])) as Looks["songs"],
  rows: OWN_ROWS.map((id) => ({ id, on: true })),
  background: true,
});

const KEY = "avalon.media";
export const looks = $state<Looks>(load());

const save = () => localStorage.setItem(KEY, JSON.stringify(looks));

export function setSongLook(place: Place, change: Partial<SongLook>): void {
  Object.assign(looks.songs[place], change);
  save();
}

export function setLook(tab: Carded, change: Partial<Look>): void {
  Object.assign(looks.tabs[tab], change);
  save();
}

export function setBackground(on: boolean): void {
  looks.background = on;
  save();
}

export function setRows(rows: StartRow[]): void {
  looks.rows = rows;
  save();
}

export const isPinned = (folder: string) => looks.rows.some((row) => row.id === folder);

/** A folder of videos as a row of the start page, or no longer. */
export function pin(folder: string, on: boolean): void {
  const others = looks.rows.filter((row) => row.id !== folder);
  setRows(on ? [...others, { id: folder, on: true }] : others);
}

function load(): Looks {
  const looks = made();
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    for (const tab of Object.keys(looks.tabs) as Carded[]) {
      const { show, sort, size, shape } = saved.tabs?.[tab] ?? {};
      if (typeof show === "string") looks.tabs[tab].show = show;
      if (SORTS[tab].includes(sort)) looks.tabs[tab].sort = sort;
      if (SIZES.includes(size)) looks.tabs[tab].size = size;
      if (SHAPES.includes(shape)) looks.tabs[tab].shape = shape;
    }
    for (const place of Object.keys(looks.songs) as Place[]) {
      const { sort, turned, show } = saved.songs?.[place] ?? {};
      if (SONG_SORTS[place].includes(sort)) looks.songs[place].sort = sort;
      if (typeof turned === "boolean") looks.songs[place].turned = turned;
      if (SONG_SHOWS.includes(show)) looks.songs[place].show = show;
    }
    if (typeof saved.background === "boolean") looks.background = saved.background;
    if (Array.isArray(saved.rows)) {
      const rows: StartRow[] = saved.rows.filter((row: StartRow) => typeof row?.id === "string");
      const missing = looks.rows.filter(({ id }) => !rows.some((row) => row.id === id));
      looks.rows = [...rows.map(({ id, on }) => ({ id, on: on !== false })), ...missing];
    }
  } catch {
    // Not readable: as it was made.
  }
  return looks;
}
