// The films, series, music and videos on this computer (src-tauri/src/media.rs),
// as the Media screen shows them.

import { Channel, convertFileSrc, invoke } from "@tauri-apps/api/core";
import { lasting } from "../format";
import { say } from "../lang";
import { settings } from "../settings.svelte";
import type { Format } from "../media.svelte";
import type { Image } from "../types";
import type { Programme, Showing } from "../film/film";

/** A part of Media, each with folders of its own; "videos" are the user's own recordings. */
export type Kind = "films" | "series" | "music" | "videos";

export interface Folder {
  path: string;
  kind: Kind;
}

export interface Source extends Folder {
  /** It can be reached; otherwise its disk is not connected. */
  here: boolean;
  /** How many of its kind were found in it. */
  files: number;
  /** Those that are not, and so are not shown: episodes among films, or what is no episode among series. */
  others: number;
}

/** What the user does not want to see: by its id, a video by its path, a folder of videos by the folder's. */
export interface Hidden {
  kind: Kind;
  key: string;
  name: string;
}

/** A folder to go through while one to add is looked for. */
export interface Place {
  path: string;
  name: string;
  /** Right in it: files of the kind looked for, and folders. */
  files: number;
  folders: number;
}

export interface Song {
  path: string;
  title: string;
  artist: string | null;
  album: string | null;
  year: number | null;
  /** In seconds. */
  duration: number | null;
  format: Format | null;
  /** When its file was last changed: seconds since 1970. */
  added: number;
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
  /** Its name as it is drawn on its posters: a picture's address. */
  logo: string | null;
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
  sources: Source[];
  hidden: Hidden[];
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
let going: Promise<void> | undefined;

async function read(look: boolean): Promise<void> {
  const answer = await invoke<Library>("media_library", { look });
  // Usually nothing is new, and then nothing on the screen is touched.
  const written = JSON.stringify(answer);
  if (written === shown) return;
  shown = written;
  all = answer;
}

/** What is known at once, then what is new in the folders (`changed`: once they are others), then what the internet knows of it. */
export async function readLibrary(changed?: Promise<unknown>): Promise<void> {
  if (looking) return;
  looking = true;
  try {
    going = (async () => {
      await changed;
      if (!all) await read(false);
      await read(true);
    })();
    await going;
  } finally {
    looking = false;
  }
  // It may take minutes; nobody waits for it.
  if (settings.mediaDetails) lookUp().catch(() => {});
}

/** The folders become others: they are gone through once, after what is going on now has ended. */
async function change(command: string, args: Record<string, unknown>): Promise<void> {
  const changed = invoke(command, args);
  if (looking) {
    await changed;
    await going?.catch(() => {});
  }
  await readLibrary(changed);
}

/** What is known, without the folders being gone through: a film was watched, or marked. */
export const readAgain = () => read(false);

/** News of many films at once are shown together. */
const TOGETHER_MS = 700;
let askingNow = false;
/** More films were found meanwhile. */
let askAgain = false;

async function lookUp(): Promise<void> {
  askAgain = askingNow;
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
  if (askAgain) await lookUp();
}

/** The folders in `path`, or (null) where to begin. */
export const places = (kind: Kind, path: string | null) => invoke<Place[]>("media_places", { kind, path });

/** Media looks in them from now on, for that kind. */
export const addFolders = (kind: Kind, paths: string[]) => change("media_folders_add", { folders: paths.map((path) => ({ path, kind })) });

export const removeFolder = ({ path, kind }: Folder) => change("media_folder_remove", { folder: { path, kind } });

export async function hide(one: Hidden): Promise<void> {
  await invoke("media_hide", { one });
  await readAgain();
}

export async function unhide(one: Hidden): Promise<void> {
  await invoke("media_unhide", { one });
  await readAgain();
}

export async function mark(films: string[], seen: boolean): Promise<void> {
  await invoke("media_mark", { films, seen });
  await readAgain();
}

/** What stays of a film seen to its end. */
export interface Ticket {
  /** The first is 1. */
  number: number;
  title: string;
  year: number | null;
  poster: Image[];
  /** When it was over, in seconds since 1970. */
  at: number;
}

/** The last one first. */
export const readTickets = () => invoke<Ticket[]>("media_tickets");
export const throwTicketAway = (number: number) => invoke<void>("media_ticket_away", { number });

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
  return going ? say.time.left(lasting(going.duration - going.position)) : "";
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
    say.counted.seasons(seasons.length),
    say.counted.episodes(episodes),
    about?.genres.slice(0, 3).join(", "),
  ]);
}

export function albumLine({ artist, year, songs }: Album): string {
  return dots([artist, year, say.counted.music(songs.length)]);
}

export const seasonName = (number: number) => (number === 0 ? say.media.specials : say.media.season(number));

export const episodeName = (episode: Episode) => episode.title ?? say.media.episode(episode.number);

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
      line: dots([nameOf(series), seasonName(number), say.media.episode(episode.number)]),
    })),
  );
  return { films, at: Math.max(films.findIndex((film) => film.path === path), 0), anew };
}
