import { setSetting, settings } from "./settings.svelte";

// avalon's music player. It only shows the music and passes on what is pressed;
// the music comes from a source (the games' music: gameMusic, the user's own
// songs: media/songs.svelte.ts, or an addon), which plays it, says what it has for each game and
// what is playing, and does what the player asks.

/** How the sound of a song is kept in its file. */
export interface Format {
  /** "FLAC", "MP3"... */
  kind: string;
  /** Nothing was left out to make it small. */
  lossless: boolean;
  /** Kilobits a second. */
  kbps: number | null;
  /** Samples a second. */
  rate: number | null;
  /** Bits in a sample. */
  bits: number | null;
}

/** What a song file says about itself (anything it does not say is left out). */
export interface Tags {
  title?: string;
  artist?: string;
  album?: string;
  track?: number;
  /** In seconds. */
  duration?: number;
  format?: Format;
  /** It carries its own cover picture. */
  picture: boolean;
}

/** One game's music: its songs, in playing order (paths within the source). */
export interface Album {
  game: string;
  files: string[];
}

/** How far into something it is. */
export interface Moment {
  /** Seconds into it, at `at`. */
  position: number;
  /** Its length in seconds; null if unknown. */
  duration: number | null;
  playing: boolean;
  /** When it was said (performance.now()). */
  at: number;
}

/** What is playing now, as the source last said. */
export interface NowPlaying extends Moment {
  file: string;
  /** What the source calls it ("Theme song"), over the song's own title. */
  title: string | null;
  /** The game the song belongs to, if any. */
  game: string | null;
  /** Continued (Y): it plays on, whatever game is chosen. */
  pinned: boolean;
}

export type Command =
  | { action: "play"; game: string; file: string }
  | { action: "pause" }
  | { action: "continue" }
  | { action: "seek"; position: number }
  | { action: "resume" }
  | { action: "next" }
  | { action: "previous" }
  | { action: "volume"; level: number }
  /** It plays on wherever the user goes, or waits if it is paused. */
  | { action: "keep" };

/** Where the music comes from. */
export interface Source {
  id: string;
  /** Shown in the player ("from Game Music"). */
  name: string;
  send(command: Command): void;
  tags(file: string): Promise<Tags>;
  /** URL of the picture inside a song (only for songs whose tags say it has one); `whole`: as large as it is. */
  picture(file: string, whole?: boolean): string;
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
  /** A skip was asked: the next song is on its way. */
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
let aside = $state<Desk | null>(null);

/** The music that waits while the user's own songs have the player. */
export const waiting = (): Pick<Desk, "source" | "now"> | null => aside;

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
}

/** The source of the user's own songs. */
export const OWN = "own";
const deskOf = (source: { id: string }): Desk => (aside && source.id !== OWN ? aside : media);

/** Playing, or about to: a skip's next song on its way counts as playing. */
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
  tagCache.clear();
  if (desk !== media) media.others = true;
  // The player's volume, which the source plays at.
  source.send({ action: "volume", level: loudness(source) });
  return desk;
}

let cueing = 0;

/** Should a skip's next song never start, the player stops waiting for it. */
const CUED_MS = 3000;

/** Asks the source to do something. After a skip the player shows the next song as playing before it is heard. */
export function command(command: Command): void {
  if (!media.source) return;
  if (command.action === "next" || command.action === "previous") {
    media.cued = true;
    const mine = ++cueing;
    setTimeout(() => mine === cueing && (media.cued = false), CUED_MS);
  } else if (command.action !== "volume" && command.action !== "seek" && command.action !== "keep") media.cued = false;
  media.source.send(command);
}

/** The user's own songs have a volume of their own: the music of a game stays behind everything. */
export type Loudness = "songs" | "player";
export const loudnessOf = (source: { id: string } | null): Loudness => (source?.id === OWN ? "songs" : "player");

/** How loud a source plays: its volume, under the total one. */
const loudness = (source: Source) => settings[loudnessOf(source)] * settings.volume;

/** Every source plays as loud as it is set, the one that waits too. */
function tellVolume(): void {
  for (const source of [media.source, aside?.source]) source?.send({ action: "volume", level: loudness(source) });
}

/** Sets a volume of the player (0 to 1) and tells the source. */
export function setVolume(which: Loudness, level: number): void {
  setSetting(which, level);
  tellVolume();
}

/** Sets the volume of everything avalon plays (0 to 1), the source's music too. */
export function setTotalVolume(level: number): void {
  setSetting("volume", level);
  tellVolume();
}

/** Seconds into it now (it moves on while playing). */
export function positionNow(now: Moment): number {
  const moved = now.playing ? (performance.now() - now.at) / 1000 : 0;
  return now.duration === null ? now.position + moved : Math.min(now.position + moved, now.duration);
}

const tagCache = new Map<string, Promise<Tags>>();

/** A song's tags, read once. */
export function tagsOf(file: string, source = media.source): Promise<Tags> {
  if (!source) return Promise.resolve({ picture: false });
  const key = `${source.id} ${file}`;
  let tags = tagCache.get(key);
  if (!tags) {
    tags = source.tags(file).catch(() => ({ picture: false }));
    tagCache.set(key, tags);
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
