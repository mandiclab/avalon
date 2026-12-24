// The user's music as its library shows it: its parts, and what is open in one
// of them, as songs, folders or covers, in the order the user likes.

import { byName } from "../media/arrange";
import type { Album, Song } from "../media/library.svelte";
import type { Place, SongLook, SongSort } from "../media/looks.svelte";
import { say } from "../lang";
import { cliffOf } from "./cliffs.svelte";
import { gradeOf, isFake, type Grade } from "./quality";

export type Part = "home" | "playlists" | "albums" | "artists" | "folders" | "songs";
export const PARTS: Part[] = ["home", "playlists", "albums", "artists", "folders", "songs"];

/** A cover with all that is behind it, or a folder. */
export interface Group {
  /** What it is opened by: a playlist's or an artist's name, an album's id, a folder's path. */
  key: string;
  name: string;
  line: string;
  songs: Song[];
}

const grade = (song: Song): Grade | 0 => (song.format ? gradeOf(song.format, cliffOf(song.path)) : 0);
const total = (songs: Song[], of: (song: Song) => number) => songs.reduce((sum, song) => sum + of(song), 0);
const most = (songs: Song[], of: (song: Song) => number) => songs.reduce((best, song) => Math.max(best, of(song)), 0);

const isShown = ({ show }: SongLook) => (song: Song) => show === "all" || (show === "high" ? grade(song) >= 3 : show === "low" ? grade(song) === 1 : !!song.format && isFake(song.format, cliffOf(song.path)));

type Order<T> = Partial<Record<SongSort, (a: T, b: T) => number>>;

const SONGS: Order<Song> = {
  title: () => 0,
  artist: (a, b) => byName(a.artist ?? "", b.artist ?? "") || byName(a.album ?? "", b.album ?? ""),
  year: (a, b) => (b.year ?? 0) - (a.year ?? 0),
  added: (a, b) => b.added - a.added,
  quality: (a, b) => grade(b) - grade(a),
  length: (a, b) => (b.duration ?? 0) - (a.duration ?? 0),
};

const GROUPS: Order<Group> = {
  title: () => 0,
  artist: (a, b) => byName(a.line, b.line) || most(a.songs, (song) => song.year ?? 0) - most(b.songs, (song) => song.year ?? 0),
  year: (a, b) => most(b.songs, (song) => song.year ?? 0) - most(a.songs, (song) => song.year ?? 0),
  added: (a, b) => most(b.songs, ({ added }) => added) - most(a.songs, ({ added }) => added),
  quality: (a, b) => most(b.songs, grade) - most(a.songs, grade),
  length: (a, b) => total(b.songs, (song) => song.duration ?? 0) - total(a.songs, (song) => song.duration ?? 0),
};

/** Those the look shows, in its order. */
export function arrangeSongs(songs: Song[], look: SongLook): Song[] {
  const some = songs.filter(isShown(look));
  const first = SONGS[look.sort];
  if (first) some.sort((a, b) => first(a, b) || byName(a.title, b.title));
  return look.turned ? some.reverse() : some;
}

/** With only the songs the look shows, and without those that have none (`empty`: with them, while all is shown). */
export function arrangeGroups(groups: Group[], look: SongLook, empty = false): Group[] {
  const some = groups.map((group) => ({ ...group, songs: group.songs.filter(isShown(look)) })).filter(({ songs }) => songs.length > 0 || (empty && look.show === "all"));
  const first = GROUPS[look.sort] ?? (() => 0);
  some.sort((a, b) => first(a, b) || byName(a.name, b.name));
  return look.turned ? some.reverse() : some;
}

export const albumGroup = ({ id, title, artist, songs }: Album): Group => ({ key: id, name: title, line: artist, songs });

/** The songs of each artist, album after album. */
export function byArtist(albums: Album[]): Group[] {
  const artists = new Map<string, Song[]>();
  for (const song of albums.flatMap(({ songs }) => songs)) {
    const name = song.artist ?? "";
    artists.set(name, [...(artists.get(name) ?? []), song]);
  }
  return [...artists].map(([key, songs]) => ({ key, name: key || say.player.unknownArtist, line: say.counted.music(songs.length), songs }));
}

const SEPARATOR = /[\\/]/;
const nameOf = (folder: string) => folder.split(SEPARATOR).filter(Boolean).at(-1) ?? folder;
export const within = (folder: string, path: string) => path.startsWith(folder) && (SEPARATOR.test(folder.slice(-1)) || SEPARATOR.test(path.charAt(folder.length)));

/** What is in a folder: the folders right in it, and the songs. */
export function inFolder(folder: string, songs: Song[]): { folders: Group[]; songs: Song[] } {
  const folders = new Map<string, Song[]>();
  const right: Song[] = [];
  const start = SEPARATOR.test(folder.slice(-1)) ? folder.length : folder.length + 1;
  for (const song of songs) {
    if (!within(folder, song.path)) continue;
    const next = song.path.slice(start).search(SEPARATOR);
    if (next < 0) {
      right.push(song);
      continue;
    }
    const path = song.path.slice(0, start + next);
    const known = folders.get(path);
    if (known) known.push(song);
    else folders.set(path, [song]);
  }
  return { folders: [...folders].map(([path, songs]) => folderGroup(path, songs)), songs: right };
}

export const folderGroup = (path: string, songs: Song[]): Group => ({ key: path, name: nameOf(path), line: say.counted.music(songs.length), songs });

/** Whose looks what is open in a part has. */
export const placeOf = (part: Part, open: string | null): Place => (open === null ? part : ({ playlists: "playlist", albums: "album", artists: "artist" } as Partial<Record<Part, Place>>)[part] ?? part);
