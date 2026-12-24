// The user's own music, played by avalon itself: a source of the music player
// like any other (media.svelte.ts). While it is on it has the player to itself;
// put aside for something else, it waits where it was left.

import { convertFileSrc } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { untrack } from "svelte";
import { pauseWeb, web } from "../browser/playing.svelte";
import { say } from "../lang";
import { command, hold, media, OWN, release, report, type Command, type NowPlaying, type Source } from "../media.svelte";
import { stage } from "../stage.svelte";
import { coverUrl, smallPicture, type Song } from "./library.svelte";

/** This far into a song, "previous" goes back to its beginning. */
const RESTART_S = 4;

/** After the last song: nothing, the first one again, or the same one over and over. */
export type Repeat = "off" | "all" | "one";

/** As the user sees them. */
let list = $state.raw<Song[]>([]);
let name = $state("");
/** The user's list it is (player/lists.svelte.ts), which it follows as that one changes; null: it is only what was put on. */
let from: string | null = null;
/** Their places in the list, in the order they are played. */
let order = $state.raw<number[]>([]);
/** Which of that order is on. */
let at = $state(0);
let shuffled = $state(false);
let repeat = $state<Repeat>("off");
let now = $state.raw<NowPlaying | null>(null);
let audio: HTMLAudioElement | null = null;
/** It is to be heard: not paused by the user. */
let wanted = false;
/** Songs in a row that did not play. */
let broken = 0;

const songOf = (file: string) => (list[order[at]]?.path === file ? list[order[at]] : list.find((song) => song.path === file));
const inTurn = (count: number) => Array.from({ length: count }, (_, i) => i);

export const songs = {
  /** The song on now, or the one it was left on; null when there is none. */
  get now() {
    return now;
  },
  get list() {
    return list;
  },
  /** What the list is called: an album, a playlist... */
  get name() {
    return name;
  },
  /** The place of the song on now in the list. */
  get at() {
    return order[at] ?? 0;
  },
  get shuffled() {
    return shuffled;
  },
  get repeat() {
    return repeat;
  },
};

export const songSource: Source = {
  id: OWN,
  name: say.viewMenu.music,
  send,
  tags: async (file) => {
    const song = songOf(file);
    if (song?.cover) await smallPicture(song.cover);
    return {
      title: song?.title,
      artist: song?.artist ?? undefined,
      album: song?.album ?? undefined,
      picture: !!song?.cover,
    };
  },
  picture: (file, whole) => {
    const cover = songOf(file)?.cover ?? "";
    return whole ? convertFileSrc(cover) : coverUrl(cover);
  },
};

/** The path of the song on now, if it is the user's own. */
export const songOn = () => (media.own ? (now?.file ?? null) : null);

/** Plays these songs from the `first`th. */
export function playSongs(songs: Song[], first: number, called: string, of: string | null = null): void {
  if (songs.length === 0) return;
  shuffled = false;
  begin(songs, inTurn(songs.length), first, called, of);
}

/** In no order, and all of them before any again. */
export function shuffle(songs: Song[], called: string, of: string | null = null): void {
  if (songs.length === 0) return;
  shuffled = true;
  begin(songs, mixed(inTurn(songs.length)), 0, called, of);
}

function begin(songs: Song[], turns: number[], first: number, called: string, of: string | null): void {
  [list, order, at, name, from] = [songs, turns, first, called, of];
  broken = 0;
  if (!media.own) hold();
  start();
}

/** After the song on now, whatever comes then; with none on, at once. */
export function playNext(songs: Song[], called: string): void {
  if (!now || list.length === 0) return playSongs(songs, 0, called);
  const place = order[at] + 1;
  // No longer the user's list, which stays as it was.
  from = null;
  list = [...list.slice(0, place), ...songs, ...list.slice(place)];
  const turns = order.map((i) => (i >= place ? i + songs.length : i));
  order = [...turns.slice(0, at + 1), ...songs.map((_, i) => place + i), ...turns.slice(at + 1)];
}

/** The user's list that plays has other songs now, or another name (`called`): the one on now plays on. */
export function followList(of: string, songs: Song[], is = of, called = name): void {
  if (from !== of) return;
  [from, name] = [is, called];
  const on = list[order[at]];
  const place = songs.findIndex(({ path }) => path === on?.path);
  // It was taken off: what was put on is played to its end.
  if (place < 0) return void (from = null);
  const places = new Map(songs.map(({ path }, i) => [path, i]));
  const kept = order.flatMap((i) => places.get(list[i].path) ?? []);
  const turns = shuffled ? [...kept, ...inTurn(songs.length).filter((i) => !kept.includes(i))] : inTurn(songs.length);
  [list, order, at] = [songs, turns, turns.indexOf(place)];
}

/** Plays the `i`th of the list there is. */
export function playAt(i: number): void {
  if (!list[i]) return;
  broken = 0;
  if (!media.own) hold();
  at = order.indexOf(i);
  start();
}

/** The song on now plays on; those after it are mixed, or in the list's own order again. */
export function setShuffled(on: boolean): void {
  const i = order[at];
  shuffled = on;
  const all = inTurn(list.length);
  [order, at] = on ? [[i, ...mixed(all.filter((other) => other !== i))], 0] : [all, i];
}

export function setRepeat(to: Repeat): void {
  repeat = to;
}

function mixed(turns: number[]): number[] {
  const out = [...turns];
  for (let i = out.length - 1; i > 0; i--) {
    const other = Math.floor(Math.random() * (i + 1));
    [out[i], out[other]] = [out[other], out[i]];
  }
  return out;
}

/** They go on where they were left. */
export function resumeSongs(): void {
  if (!now) return;
  if (!media.own) {
    hold();
    tell();
  }
  command({ action: "resume" });
}

/** They wait where they are: the player is the others' again. */
export function parkSongs(): void {
  if (!media.own) return;
  wanted = false;
  audio?.pause();
  tell();
  release();
}

/** None of them can be played: they are forgotten. */
function drop(): void {
  parkSongs();
  if (audio) {
    audio.removeAttribute("src");
    audio.load();
  }
  [list, order, at] = [[], [], 0];
  now = null;
}

function send(order: Command): void {
  if (!audio && order.action !== "volume") return;
  switch (order.action) {
    case "volume":
      player().volume = order.level;
      return;
    case "pause":
      wanted = false;
      audio!.pause();
      return tell();
    case "resume":
    case "continue":
      wanted = true;
      return play();
    case "seek":
      audio!.currentTime = order.position;
      return tell();
    case "next":
      return go(at + 1);
    case "previous":
      if (audio!.currentTime > RESTART_S) {
        audio!.currentTime = 0;
        wanted = true;
        return play();
      }
      return go(at - 1);
  }
}

function go(to: number): void {
  at = (to + order.length) % order.length;
  start();
}

/** The `at`th song, from its beginning. */
function start(): void {
  load();
  wanted = true;
  play();
  // The next one's cover is ready by then.
  const next = list[order[(at + 1) % order.length]];
  if (next.cover) void smallPicture(next.cover);
}

function load(): void {
  const audio = player();
  audio.pause();
  audio.src = convertFileSrc(list[order[at]].path);
  tell();
}

function play(): void {
  if (!wanted || stage.quiet) return;
  // The last to begin is heard, here or in the browser.
  if (web.now?.playing) pauseWeb();
  // Not played because another was asked for meanwhile, or because it cannot be: then "error" says so.
  player().play().catch(() => {});
}

function tell(): void {
  const song = list[order[at]];
  if (!song || !audio) return;
  const told = {
    file: song.path,
    title: null,
    game: null,
    position: audio.currentTime,
    duration: Number.isFinite(audio.duration) ? audio.duration : song.duration,
    playing: !audio.paused && !audio.ended,
    pinned: true,
  };
  now = { ...told, at: performance.now() };
  if (media.own) report(songSource, told);
}

/** All of them were heard: the first one waits. */
function over(): void {
  at = 0;
  load();
  parkSongs();
}

function player(): HTMLAudioElement {
  if (audio) return audio;
  audio = new Audio();
  audio.addEventListener("playing", () => {
    broken = 0;
    tell();
  });
  audio.addEventListener("ended", () => {
    if (repeat === "one") start();
    else if (repeat === "all" || at + 1 < order.length) command({ action: "next" });
    else over();
  });
  audio.addEventListener("error", () => {
    if (!media.own || !wanted) return;
    if (++broken >= order.length) drop();
    else command({ action: "next" });
  });
  return audio;
}

/** Keeps it out of a game's way (and a film's), for as long as avalon runs; returns what ends that. */
export function watchSongs(): () => void {
  const pause = () => media.own && audio && send({ action: "pause" });
  // A page in front of avalon began to play.
  const began = listen("browser-began", pause);
  const stop = $effect.root(() => {
    $effect(() => {
      if (!media.own || !audio) return;
      if (stage.quiet) {
        audio.pause();
        tell();
      } else untrack(() => !web.now?.playing && play());
    });
    // A site that plays out of sight pauses it, as if by hand.
    let plays = false;
    $effect(() => {
      const heard = web.now?.playing ?? false;
      if (heard === plays) return;
      plays = heard;
      if (heard) untrack(pause);
    });
    // Paused, it makes way for the music of the next game chosen, if something plays that.
    let game = stage.game?.id;
    $effect(() => {
      const chosen = stage.game?.id;
      if (chosen === game) return;
      game = chosen;
      if (chosen && media.own && !wanted && media.others) untrack(parkSongs);
    });
  });
  return () => {
    stop();
    void began.then((unlisten) => unlisten());
  };
}
