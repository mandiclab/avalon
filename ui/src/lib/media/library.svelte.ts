// The films, series, music and videos on this computer (src-tauri/src/media.rs),
// as the Media screen shows them.

import { Channel, convertFileSrc, invoke } from "@tauri-apps/api/core";
import { lasting } from "../format";
import { settings } from "../settings.svelte";
import type { Image } from "../types";
import type { Programme, Showing } from "../film/film";

export interface Folder {
  path: string;
  kind: "music" | "videos";
}

export interface Song {
  path: string;
  title: string;
  artist: string | null;
  album: string | null;
  /** In seconds. */
  duration: number | null;
  /** A picture on this computer. */
  cover: string | null;
}

export interface Album {
  id: string;
  title: string;
  artist: string;
  year: number | null;
  cover: string | null;
  songs: Song[];
}

export interface Watched {
  /** Seconds into it; 0 when there is nothing to go on from. */
  position: number;
  duration: number;
  seen: boolean;
  /** Seconds since 1970. */
  at: number;
}

export interface About {
  title: string;
  years: string;
  description: string;
  genres: string[];
  runtime: string;
  rating: string;
  cast: string[];
}

export interface Film {
  id: string;
  path: string;
  title: string;
  year: number | null;
  poster: Image[];
  background: Image[];
  added: number;
  about: About | null;
  watched: Watched | null;
}

export interface Episode {
  path: string;
  number: number;
  title: string | null;
  description: string | null;
  picture: Image[];
  watched: Watched | null;
}

export interface Season {
  number: number;
  episodes: Episode[];
}

export interface Series {
  id: string;
  title: string;
  year: number | null;
  poster: Image[];
  background: Image[];
  added: number;
  about: About | null;
  seasons: Season[];
}

export interface Clip {
  path: string;
  title: string;
  folder: string;
  added: number;
  watched: Watched | null;
}

export interface Library {
  folders: Folder[];
  albums: Album[];
  films: Film[];
  series: Series[];
  clips: Clip[];
}

let all = $state.raw<Library | null>(null);
let looking = $state(false);

export const library = {
  /** Null until it was read. */
  get all() {
    return all;
  },
  /** The folders are being gone through. */
  get looking() {
    return looking;
  },
};

let shown = "";

async function read(look: boolean): Promise<void> {
  const answer = await invoke<Library>("media_library", { look });
  // Usually nothing is new, and then nothing on the screen is touched.
  const written = JSON.stringify(answer);
  if (written === shown) return;
  shown = written;
  all = answer;
}

/** What is known at once, then what is new in the folders, then what the internet knows of it. */
export async function readLibrary(): Promise<void> {
  if (looking) return;
  looking = true;
  try {
    if (!all) await read(false);
    await read(true);
  } finally {
    looking = false;
  }
  if (settings.mediaDetails) await lookUp();
}

/** What is known, without the folders being gone through: a film was watched, or marked. */
export const readAgain = () => read(false);

/** News of many films at once are shown together. */
const TOGETHER_MS = 700;
let askingNow = false;

async function lookUp(): Promise<void> {
  if (askingNow) return;
  askingNow = true;
  let soon = 0;
  const news = new Channel<null>(() => {
    soon ||= window.setTimeout(() => {
      soon = 0;
      readAgain();
    }, TOGETHER_MS);
  });
  await invoke("media_look_up", { news }).finally(() => (askingNow = false));
}

export const folders = () => invoke<Folder[]>("media_folders");
/** Asks for a folder to look in too; false when none was picked. */
export const addFolder = (kind: Folder["kind"]) => invoke<boolean>("media_folder_add", { kind });
export const removeFolder = (folder: Folder) => invoke<void>("media_folder_remove", { folder });

export async function mark(films: string[], seen: boolean): Promise<void> {
  await invoke("media_mark", { films, seen });
  await readAgain();
}

/** False: there is no VLC on this computer to play it with. */
export const showFilm = (programme: Programme) => invoke<boolean>("film_open", { programme });
export const getPlayer = () => invoke<void>("film_get_player");

// Small pictures: of the videos, and of covers too large to show by the dozen.
const small = new Map<string, Promise<string | null>>();
const made = new Map<string, string>();

/** The address of a small picture of a file; null when there is none to be had. */
export function smallPicture(path: string): Promise<string | null> {
  let picture = small.get(path);
  if (!picture) {
    picture = invoke<string | null>("media_thumbnail", { path }).then(
      (file) => {
        const url = file && convertFileSrc(file);
        if (url) made.set(path, url);
        return url;
      },
      () => null,
    );
    small.set(path, picture);
  }
  return picture;
}

/** A cover's address right away: the small one if it was made. */
export const coverUrl = (path: string) => made.get(path) ?? convertFileSrc(path);

// What is said of them.

const dots = (parts: (string | number | null | undefined | false)[]) => parts.filter(Boolean).join(" · ");

export const nameOf = (one: Film | Series) => one.about?.title || one.title;

/** Left in the middle: what is known of that, or null. */
export const begun = (watched: Watched | null) => (watched && watched.position > 0 ? watched : null);

/** How much there is left of one left in the middle; "" of any other. */
export function left(watched: Watched | null): string {
  const going = begun(watched);
  return going ? `${lasting(going.duration - going.position)} left` : "";
}

/** How much of it was watched, 0 to 1, if it was left in the middle. */
export function progress(watched: Watched | null): number | undefined {
  const going = begun(watched);
  return going && going.duration > 0 ? going.position / going.duration : undefined;
}

export function filmLine({ about, year, watched }: Film): string {
  return dots([about?.years || year, about?.runtime, about?.genres.slice(0, 3).join(", "), left(watched)]);
}

export function seriesLine({ about, year, seasons }: Series): string {
  const episodes = seasons.reduce((sum, season) => sum + season.episodes.length, 0);
  return dots([
    about?.years || year,
    `${seasons.length} ${seasons.length === 1 ? "season" : "seasons"}`,
    `${episodes} ${episodes === 1 ? "episode" : "episodes"}`,
    about?.genres.slice(0, 3).join(", "),
  ]);
}

export function albumLine({ artist, year, songs }: Album): string {
  return dots([artist, year, `${songs.length} ${songs.length === 1 ? "song" : "songs"}`]);
}

export const seasonName = (number: number) => (number === 0 ? "Specials" : `Season ${number}`);

export const episodeName = (episode: Episode) => episode.title ?? `Episode ${episode.number}`;

/** The last of them watched, in seconds since 1970; 0 for none. */
export const lastWatched = ({ seasons }: Series) => Math.max(0, ...seasons.flatMap(({ episodes }) => episodes.map(({ watched }) => watched?.at ?? 0)));

/** Where a series goes on: the episode left in the middle, or the one after the last seen, or the first. */
export function upNext({ seasons }: Series): { season: number; episode: number } {
  const all = seasons.flatMap(({ episodes }, season) => episodes.map((one, episode) => ({ season, episode, watched: one.watched })));
  const last = all.reduce((best, one) => ((one.watched?.at ?? 0) > (best.watched?.at ?? 0) ? one : best), all[0]);
  if (!last.watched || begun(last.watched)) return last;
  return all[all.indexOf(last) + 1] ?? all[0];
}

/** Some of it was watched, and there is more to see. */
export function inProgress(series: Series): boolean {
  const { season, episode } = upNext(series);
  const next = series.seasons[season].episodes[episode];
  return lastWatched(series) > 0 && !(next.watched?.seen && !begun(next.watched));
}

const one = (showing: Showing, anew: boolean): Programme => ({ films: [showing], at: 0, anew });

export const filmProgramme = (film: Film, anew = false) => one({ path: film.path, title: nameOf(film), line: String(film.about?.years || film.year || "") }, anew);

export const clipProgramme = (clip: Clip, anew = false) => one({ path: clip.path, title: clip.title, line: clip.folder }, anew);

/** A series from this episode on, one after another. */
export function seriesProgramme(series: Series, path: string, anew = false): Programme {
  const films = series.seasons.flatMap(({ number, episodes }) =>
    episodes.map((episode) => ({
      path: episode.path,
      title: episodeName(episode),
      line: dots([nameOf(series), seasonName(number), `Episode ${episode.number}`]),
    })),
  );
  return { films, at: Math.max(films.findIndex((film) => film.path === path), 0), anew };
}
