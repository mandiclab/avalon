// The user's own lists of songs: the Home list, which songs are put on as they
// come to mind, and the playlists. A song is on a list once. They are kept by
// their files (crates/avalon-media/src/playlists.rs), so a song whose disk is
// not connected stays on its list, only unseen.

import { invoke } from "@tauri-apps/api/core";
import { library, type Song } from "../media/library.svelte";
import { followList } from "../media/songs.svelte";

/** What the list that plays is known by. */
export const HOME = "home";
export const keyOf = (playlist: string) => `playlist ${playlist}`;

interface Playlist {
  name: string;
  songs: string[];
}

let home = $state.raw<string[]>([]);
let playlists = $state.raw<Playlist[]>([]);

export const lists = {
  get home() {
    return home;
  },
  /** A to Z. */
  get playlists() {
    return playlists;
  },
};

const byPath = $derived(new Map((library.all?.albums ?? []).flatMap(({ songs }) => songs.map((song) => [song.path, song] as const))));

/** Those of them that are there. */
export const songsOf = (paths: string[]): Song[] => paths.flatMap((path) => byPath.get(path) ?? []);

let read: Promise<void> | undefined;
/** Reads them, once. */
export const readLists = (): Promise<void> =>
  (read ??= invoke<{ home: string[]; playlists: Playlist[] }>("media_lists").then((all) => void ({ home, playlists } = all)));

const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();
const inOrder = (all: Playlist[]) => [...all].sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
const of = (playlist: string | null) => (playlist === null ? home : (playlists.find(({ name }) => name === playlist)?.songs ?? []));

/** The songs of a playlist, or (null) of the Home list, are these now. */
export async function setList(playlist: string | null, songs: string[]): Promise<void> {
  await readLists();
  if (playlist === null) home = songs;
  else playlists = playlists.map((one) => (one.name === playlist ? { ...one, songs } : one));
  followList(playlist === null ? HOME : keyOf(playlist), songsOf(songs));
  await invoke("media_list_keep", { name: playlist, songs });
}

/** Puts them at its end; says how many were not on it yet. */
export async function addTo(playlist: string | null, songs: Song[]): Promise<number> {
  await readLists();
  const there = new Set(of(playlist));
  const fresh = [...new Set(songs.map(({ path }) => path))].filter((path) => !there.has(path));
  if (fresh.length > 0) await setList(playlist, [...of(playlist), ...fresh]);
  return fresh.length;
}

export async function takeOff(playlist: string | null, songs: Song[]): Promise<void> {
  const away = new Set(songs.map(({ path }) => path));
  await setList(playlist, of(playlist).filter((path) => !away.has(path)));
}

/** Says what it is called: there may already be one of that name. */
export async function makePlaylist(name: string, songs: Song[]): Promise<string> {
  await readLists();
  const paths = [...new Set(songs.map(({ path }) => path))];
  const called = await invoke<string>("media_list_make", { name, songs: paths });
  playlists = inOrder([...playlists, { name: called, songs: paths }]);
  return called;
}

export async function renamePlaylist(name: string, to: string): Promise<string> {
  const called = await invoke<string>("media_list_rename", { name, to });
  playlists = inOrder(playlists.map((one) => (one.name === name ? { ...one, name: called } : one)));
  followList(keyOf(name), songsOf(of(called)), keyOf(called), called);
  return called;
}

export async function removePlaylist(name: string): Promise<void> {
  await invoke("media_list_remove", { name });
  playlists = playlists.filter((one) => one.name !== name);
}

/** "Playlist 3", or whatever one is called, with the first number that is free. */
export function freeName(called: (n: number) => string): string {
  let n = 1;
  while (playlists.some(({ name }) => same(name, called(n)))) n++;
  return called(n);
}
