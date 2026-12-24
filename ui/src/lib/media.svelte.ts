import { CHANGE } from "./changer";
import { setSetting, settings } from "./settings.svelte";

// avalon's music player. It only shows the music and passes on what is pressed;
// the music comes from a source (the games' music: gameMusic, the user's own
// songs: media/songs.svelte.ts, or an addon), which plays it, says what it has for each game and
// what is playing, and does what the player asks.

/** What a song file says about itself (anything it does not say is left out). */
export interface Tags {
  title?: string;
  artist?: string;
  album?: string;
  track?: number;
  /** In seconds. */
  duration?: number;
  /** It carries its own cover picture. */
  picture: boolean;
}

/** One game's music: its songs, in playing order (paths within the source). */
export interface Album {
  game: string;
  files: string[];
}

/** What is playing now, as the source last said. */
export interface NowPlaying {
  file: string;
  /** What the source calls it ("Theme song"), over the song's own title. */
  title: string | null;
  /** The game the song belongs to, if any. */
  game: string | null;
  /** Seconds into the song, at `at`. */
  position: number;
  /** The song's length in seconds; null if unknown. */
  duration: number | null;
  playing: boolean;
  /** Continued (Y): it plays on, whatever game is chosen. */
  pinned: boolean;
  /** When the source said it (performance.now()). */
  at: number;
}

export type Command =
  | { action: "play"; game: string; file: string }
  | { action: "pause" }
  | { action: "continue" }
  | { action: "seek"; position: number }
  | { action: "resume" }
  | { action: "next"; lands?: number }
  | { action: "previous"; lands?: number }
  | { action: "volume"; level: number };

/** Where the music comes from. */
export interface Source {
  id: string;
  /** Shown in the player ("from Game Music"). */
  name: string;
  send(command: Command): void;
  tags(file: string): Promise<Tags>;
  /** URL of the picture inside a song (only for songs whose tags say it has one). */
  picture(file: string): string;
}

/** What a source has the player show. */
interface Desk {
  source: Source | null;
  albums: Album[];
  now: NowPlaying | null;
  /** The small player in the corner is shown: the source may hide it (the View menu's player stays). */
  corner: boolean;
}

interface Media extends Desk {
  /** A skip was asked: the next song is on its way and starts as the needle lands. */
  cued: boolean;
  /** The user's own songs have the player. The other sources are silent meanwhile. */
  own: boolean;
  /** There is another source, waiting for them to end. */
  others: boolean;
}

export const media = $state<Media>({
  source: null,
  albums: [],
  now: null,
  corner: true,
  cued: false,
  own: false,
  others: false,
});

/** What the other sources say while the user's own songs have the player. */
let aside: Desk | null = null;

/** The user's own songs take the player. */
export function hold(): void {
  aside = { source: media.source, albums: media.albums, now: media.now, corner: media.corner };
  show({ source: null, albums: [], now: null, corner: true });
  media.own = true;
  media.others = aside.source !== null;
}

/** And give it back as it has become meanwhile. */
export function release(): void {
  media.own = false;
  media.others = false;
  show(aside ?? { source: null, albums: [], now: null, corner: true });
  aside = null;
}

function show(desk: Desk): void {
  Object.assign(media, desk);
  media.cued = false;
  tagCache.clear();
}

/** The source of the user's own songs. */
export const OWN = "own";
const deskOf = (source: { id: string }): Desk => (aside && source.id !== OWN ? aside : media);

/** Playing, or about to: a skip's next song waiting for the needle counts as playing. */
export function heard(now: NowPlaying | null): boolean {
  return !!now && (now.playing || media.cued);
}

/** A source tells what music it has (one source at a time: the last one to speak). */
export function offer(source: Source, albums: Album[]): void {
  take(source).albums = albums;
}

/** A source tells what is playing (null: nothing). */
export function report(source: Source, now: Omit<NowPlaying, "at"> | null): void {
  if (now === null && deskOf(source).source?.id !== source.id) return;
  const desk = take(source);
  desk.now = now && { ...now, at: performance.now() };
  if (now?.playing && desk === media) media.cued = false;
}

/** A source has gone (its addon stopped): its music with it. */
export function withdraw(id: string): void {
  const desk = deskOf({ id });
  if (desk.source?.id !== id) return;
  const nothing: Desk = { source: null, albums: [], now: null, corner: true };
  if (desk === media) return show(nothing);
  Object.assign(desk, nothing);
  media.others = false;
}

/** A source shows or hides the small player in the corner. */
export function corner(source: Source, shown: boolean): void {
  take(source).corner = shown;
}

function take(source: Source): Desk {
  const desk = deskOf(source);
  if (desk.source?.id === source.id) return desk;
  Object.assign(desk, { source, albums: [], corner: true });
  if (desk === media) tagCache.clear();
  else media.others = true;
  // The player's volume, which the source plays at.
  source.send({ action: "volume", level: loudness() });
  return desk;
}

let cueing = 0;

/**
 * Asks the source to do something. A skip tells it when the player's needle
 * will land on the next song (ms after the source tells it), so the song can
 * start right then; until it does, the player shows it as playing.
 */
export function command(command: Command): void {
  if (!media.source) return;
  if (command.action === "next" || command.action === "previous") {
    command = { ...command, lands: CHANGE.lands };
    media.cued = true;
    const mine = ++cueing;
    // Should the song never start, the player stops waiting for it.
    setTimeout(() => mine === cueing && (media.cued = false), CHANGE.lands + 2000);
  } else if (command.action !== "volume" && command.action !== "seek") media.cued = false;
  media.source.send(command);
}

/** How loud the source plays: the player's volume, under the total one. */
const loudness = () => settings.player * settings.volume;

/** Every source plays as loud as the player is, the one that waits too. */
function tellVolume(): void {
  command({ action: "volume", level: loudness() });
  aside?.source?.send({ action: "volume", level: loudness() });
}

/** Sets the player's volume (0 to 1) and tells the source. */
export function setVolume(level: number): void {
  setSetting("player", level);
  tellVolume();
}

/** Sets the volume of everything avalon plays (0 to 1), the source's music too. */
export function setTotalVolume(level: number): void {
  setSetting("volume", level);
  tellVolume();
}

/** Seconds into the song now (it moves on while playing). */
export function positionNow(now: NowPlaying): number {
  const moved = now.playing ? (performance.now() - now.at) / 1000 : 0;
  return now.duration === null ? now.position + moved : Math.min(now.position + moved, now.duration);
}

const tagCache = new Map<string, Promise<Tags>>();

/** A song's tags, read once. */
export function tagsOf(file: string): Promise<Tags> {
  const source = media.source;
  if (!source) return Promise.resolve({ picture: false });
  let tags = tagCache.get(file);
  if (!tags) {
    tags = source.tags(file).catch(() => ({ picture: false }));
    tagCache.set(file, tags);
  }
  return tags;
}

/** A song's name: its title, or its file name without the folders and the extension. */
export function songName(file: string, tags: Tags | undefined): string {
  return tags?.title ?? (file.split("/").pop() ?? file).replace(/\.[^.]+$/, "");
}

/** "3:07", "1:02:45". */
export function clock(seconds: number): string {
  const whole = Math.max(0, Math.floor(seconds));
  const h = Math.floor(whole / 3600);
  const m = Math.floor((whole % 3600) / 60);
  const s = String(whole % 60).padStart(2, "0");
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${s}` : `${m}:${s}`;
}
