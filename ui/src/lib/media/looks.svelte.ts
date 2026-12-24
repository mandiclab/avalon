// How the user likes Media to look: what each tab shows, in what order, how
// large and in what shape, and which rows its start page has. Saved on this
// computer; what no longer makes sense falls back to how it was made.

import type { Kind } from "./library.svelte";

export type Sort = "title" | "added" | "year" | "rating" | "artist";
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

interface Looks {
  tabs: Record<Kind, Look>;
  rows: StartRow[];
  /** The chosen film's picture behind everything. */
  background: boolean;
}

export const SORTS: Record<Kind, Sort[]> = {
  films: ["title", "added", "year", "rating"],
  series: ["title", "added", "year", "rating"],
  music: ["title", "artist", "year"],
  videos: ["added", "title"],
};
export const SIZES: Size[] = ["small", "medium", "large"];
export const SHAPES: Shape[] = ["posters", "pictures"];

const look = (sort: Sort): Look => ({ show: ALL, sort, size: "medium", shape: "posters" });
const made = (): Looks => ({
  tabs: { films: look("title"), series: look("title"), music: look("title"), videos: look("added") },
  rows: OWN_ROWS.map((id) => ({ id, on: true })),
  background: true,
});

const KEY = "avalon.media";
export const looks = $state<Looks>(load());

const save = () => localStorage.setItem(KEY, JSON.stringify(looks));

export function setLook(tab: Kind, change: Partial<Look>): void {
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
    for (const tab of Object.keys(looks.tabs) as Kind[]) {
      const { show, sort, size, shape } = saved.tabs?.[tab] ?? {};
      if (typeof show === "string") looks.tabs[tab].show = show;
      if (SORTS[tab].includes(sort)) looks.tabs[tab].sort = sort;
      if (SIZES.includes(size)) looks.tabs[tab].size = size;
      if (SHAPES.includes(shape)) looks.tabs[tab].shape = shape;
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
