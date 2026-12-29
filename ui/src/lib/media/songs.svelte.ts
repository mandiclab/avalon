// The user's own music, played by avalon itself: a source of the music player
// like any other (media.svelte.ts). While it is on it has the player to itself;
// put aside for something else, it waits where it was left.

import { convertFileSrc } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { untrack } from "svelte";
import { hearFrom } from "../../savers/music/sound";
import { pauseWeb, web } from "../browser/playing.svelte";
import { say } from "../lang";
import { command, hold, media, OWN, release, report, type Command, type NowPlaying, type Source } from "../media.svelte";
import { stage } from "../stage.svelte";
import { coverUrl, smallPicture, type Song } from "./library.svelte";

/** This far into a song, "previous" goes back to its beginning. */
const RESTART_S = 4;

let queue = $state.raw<Song[]>([]);
let at = $state(0);
let now = $state.raw<NowPlaying | null>(null);
let audio: HTMLAudioElement | null = null;
/** It is to be heard: not paused by the user. */
let wanted = false;
/** Songs in a row that did not play. */
let broken = 0;

const songOf = (file: string) => queue.find((song) => song.path === file);

export const songs = {
  /** The song on now, or the one it was left on; null when there is none. */
  get now() {
    return now;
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
  picture: (file) => coverUrl(songOf(file)?.cover ?? ""),
};

/** The path of the song on now, if it is the user's own. */
export const songOn = () => (media.own ? (now?.file ?? null) : null);

/** Plays these songs from the `first`th. */
export function playSongs(songs: Song[], first = 0): void {
  if (songs.length === 0) return;
  queue = songs;
  at = first;
  broken = 0;
  if (!media.own) hold();
  start();
}

/** In no order, and all of them before any again. */
export function shuffle(songs: Song[]): void {
  const mixed = [...songs];
  for (let i = mixed.length - 1; i > 0; i--) {
    const other = Math.floor(Math.random() * (i + 1));
    [mixed[i], mixed[other]] = [mixed[other], mixed[i]];
  }
  playSongs(mixed);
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
  queue = [];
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
  at = (to + queue.length) % queue.length;
  start();
}

/** The `at`th song, from its beginning. */
function start(): void {
  load();
  wanted = true;
  play();
  // The next one's cover is ready by then.
  const next = queue[(at + 1) % queue.length];
  if (next.cover) void smallPicture(next.cover);
}

function load(): void {
  const audio = player();
  audio.pause();
  audio.src = convertFileSrc(queue[at].path);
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
  const song = queue[at];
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
  // Without it their picture could not hear them (savers/music/sound.ts).
  audio.crossOrigin = "anonymous";
  hearFrom(audio);
  audio.addEventListener("playing", () => {
    broken = 0;
    tell();
  });
  audio.addEventListener("ended", () => {
    if (at + 1 < queue.length) command({ action: "next" });
    else over();
  });
  audio.addEventListener("error", () => {
    if (!media.own || !wanted) return;
    if (++broken >= queue.length) drop();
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
