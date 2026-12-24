// What plays the user's songs: avalon's own engine (crates/avalon-audio), which
// goes from one to the next without a gap and leaves every sample as it is. The
// few files it cannot read, the web view plays in its place.

import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

/** How far the song on it is. */
export interface Going {
  /** Which playing of which song it is, as `play` and `next` said. */
  key: number;
  position: number;
  duration: number | null;
  playing: boolean;
}

export interface Listener {
  going(now: Going): void;
  /** It was heard to its end, and nothing was to come after it. */
  ended(key: number): void;
  /** Neither can play it. */
  failed(key: number): void;
  /** There is nothing to play on. */
  silent(key: number): void;
}

interface Cue {
  key: number;
  file: string;
}

type Told =
  | ({ what: "on" } & Going)
  | { what: "failed"; key: number }
  | { what: "silent"; key: number }
  | { what: "ended"; key: number };

let listener: Listener | null = null;
/** The song on now. */
let cue: Cue | null = null;
/** It is to be heard: not paused. */
let wanted = false;
/** The web view plays the song on now. */
let web = false;
let audio: HTMLAudioElement | null = null;
let level = 1;

export const orderDeck = (what: Record<string, unknown>) => void invoke("song_order", { order: what }).catch(() => {});

/** Begins to listen to both; returns what ends that. */
export function watchDeck(to: Listener): () => void {
  listener = to;
  // One left over from before the page was loaded again.
  orderDeck({ action: "stop" });
  const told = listen<Told>("song-told", ({ payload }) => hear(payload));
  return () => {
    listener = null;
    stopDeck();
    void told.then((unlisten) => unlisten());
  };
}

function hear(told: Told): void {
  if (told.what === "failed") {
    if (told.key === cue?.key) playOnWeb(cue);
  } else if (told.what === "on") {
    if (!web) listener?.going(told);
  } else if (told.what === "ended" && !web) listener?.ended(told.key);
  else if (told.what === "silent") listener?.silent(told.key);
}

/** Plays it now, from `at` seconds on. */
export function playOn(song: Cue, at = 0): void {
  cue = song;
  wanted = true;
  leaveWeb();
  orderDeck({ action: "play", song, at });
}

/** What comes after the one on now; null: nothing. */
export function followOn(song: Cue | null): void {
  if (!web) orderDeck({ action: "next", song });
}

/** The engine went on to the one that was to come. */
export function wentOn(song: Cue): void {
  cue = song;
}

export function pauseDeck(): void {
  wanted = false;
  if (web) audio!.pause();
  else orderDeck({ action: "pause" });
}

export function resumeDeck(): void {
  wanted = true;
  if (web) void audio!.play().catch(() => {});
  else orderDeck({ action: "resume" });
}

export function seekDeck(at: number): void {
  if (web) audio!.currentTime = at;
  else orderDeck({ action: "seek", at });
}

/** 0 to 1, as the user sets it: half of it sounds half as loud. */
export function setDeckVolume(to: number): void {
  level = to ** 2;
  if (audio) audio.volume = level;
  orderDeck({ action: "volume", level });
}

/** Forgets the song. */
export function stopDeck(): void {
  cue = null;
  wanted = false;
  leaveWeb();
  orderDeck({ action: "stop" });
}

function leaveWeb(): void {
  if (!web) return;
  web = false;
  audio!.pause();
  audio!.removeAttribute("src");
  audio!.load();
}

function playOnWeb(song: Cue): void {
  web = true;
  const player = element();
  player.src = convertFileSrc(song.file);
  if (wanted) void player.play().catch(() => {});
}

function element(): HTMLAudioElement {
  if (audio) return audio;
  const player = new Audio();
  audio = player;
  player.volume = level;
  const tell = () => {
    if (!web || !cue) return;
    const duration = Number.isFinite(player.duration) ? player.duration : null;
    listener?.going({ key: cue.key, position: player.currentTime, duration, playing: !player.paused && !player.ended });
  };
  for (const event of ["playing", "pause", "seeked", "loadedmetadata"]) player.addEventListener(event, tell);
  player.addEventListener("ended", () => web && cue && listener?.ended(cue.key));
  player.addEventListener("error", () => web && cue && listener?.failed(cue.key));
  return player;
}
