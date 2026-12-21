// Puts what there is in the order the user likes, and leaves out what they do
// not want to see now.

import { nameOf, type Album, type Clip, type Film, type Series } from "./library.svelte";
import { ALL, UNSEEN, type Look, type Sort } from "./looks.svelte";

/** "The Matrix" stands under M. */
const byName = (a: string, b: string) => plain(a).localeCompare(plain(b), undefined, { numeric: true });
const plain = (title: string) => title.replace(/^(the|a|an)\s+/i, "");

const yearOf = (one: Film | Series) => one.year ?? (Number.parseInt(one.about?.years ?? "") || 0);
const ratingOf = (one: Film | Series) => Number.parseFloat(one.about?.rating ?? "") || 0;

export const isSeen = (one: Film | Series) =>
  "seasons" in one ? one.seasons.every(({ episodes }) => episodes.every(({ watched }) => watched?.seen)) : !!one.watched?.seen;

/** Films or series: those to be shown, in their order. */
export function arrange<T extends Film | Series>(all: T[], look: Look): T[] {
  const shows = shown(all, look.show);
  const some = all.filter((one) => shows === ALL || (shows === UNSEEN ? !isSeen(one) : one.about?.genres.includes(shows)));
  const orders: Partial<Record<Sort, (a: T, b: T) => number>> = {
    added: (a, b) => b.added - a.added,
    year: (a, b) => yearOf(b) - yearOf(a),
    rating: (a, b) => ratingOf(b) - ratingOf(a),
  };
  const first = orders[look.sort] ?? (() => 0);
  return some.sort((a, b) => first(a, b) || byName(nameOf(a), nameOf(b)));
}

/** What can be asked to be shown: everything, what was not seen, and each genre there is, the most common first. */
export function choices(all: (Film | Series)[]): string[] {
  const counts = new Map<string, number>();
  for (const genre of all.flatMap((one) => one.about?.genres ?? [])) counts.set(genre, (counts.get(genre) ?? 0) + 1);
  const genres = [...counts].sort(([a, x], [b, y]) => y - x || byName(a, b)).map(([genre]) => genre);
  return [ALL, UNSEEN, ...genres];
}

/** A genre of which nothing is left shows everything. */
export const shown = (all: (Film | Series)[], show: string) => (choices(all).includes(show) ? show : ALL);

export function arrangeAlbums(albums: Album[], sort: Sort): Album[] {
  const orders: Partial<Record<Sort, (a: Album, b: Album) => number>> = {
    artist: (a, b) => byName(a.artist, b.artist) || (a.year ?? 0) - (b.year ?? 0),
    year: (a, b) => (b.year ?? 0) - (a.year ?? 0),
  };
  const first = orders[sort] ?? (() => 0);
  return [...albums].sort((a, b) => first(a, b) || byName(a.title, b.title));
}

export const folderOf = (path: string) => path.replace(/[\\/][^\\/]*$/, "");

/** The videos by the folder they are in. They come newest first, and the folders by their newest. */
export function byFolder(clips: Clip[], sort: Sort): { path: string; name: string; clips: Clip[] }[] {
  const folders = new Map<string, { path: string; name: string; clips: Clip[] }>();
  for (const clip of clips) {
    const path = folderOf(clip.path);
    const folder = folders.get(path) ?? { path, name: clip.folder, clips: [] };
    folder.clips.push(clip);
    folders.set(path, folder);
  }
  const all = [...folders.values()];
  if (sort !== "title") return all;
  for (const folder of all) folder.clips.sort((a, b) => byName(a.title, b.title));
  return all.sort((a, b) => byName(a.name, b.name));
}
