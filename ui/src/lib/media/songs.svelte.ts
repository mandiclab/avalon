// The user's own music, played by avalon itself: a source of the music player
// like any other (media.svelte.ts). While it is on it has the player to itself.

import { convertFileSrc } from "@tauri-apps/api/core";
import { untrack } from "svelte";
import { pauseWeb, web } from "../browser/playing.svelte";
import { say } from "../lang";
import { command, hold, media, OWN, release, report, type Command, type Source } from "../media.svelte";
import { stage } from "../stage.svelte";
import { coverUrl, smallPicture, type Song } from "./library.svelte";

/** This far into a song, "previous" goes back to its beginning. */
const RESTART_S = 4;

let queue: Song[] = [];
let at = 0;
let audio: HTMLAudioElement | null = null;
/** It is to be heard: not paused by the user. */
let wanted = false;
/** A song waits for the player's needle. */
let landing = 0;
/** Songs in a row that did not play. */
let broken = 0;

const songOf = (file: string) => queue.find((song) => song.path === file);

const source: Source = {
  id: OWN,
  name: say.viewMenu.yourMusic,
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
export const songOn = () => (media.own ? (media.now?.file ?? null) : null);

/** Plays these songs from the `first`th. */
export function playSongs(songs: Song[], first = 0): void {
  if (songs.length === 0) return;
  queue = songs;
  at = first;
  broken = 0;
  if (!media.own) hold();
  start(0);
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

/** Ends it: the player is the others' again. */
export function stopSongs(): void {
  if (!media.own) return;
  wanted = false;
  clearTimeout(landing);
  if (audio) {
    audio.pause();
    audio.removeAttribute("src");
    audio.load();
  }
  queue = [];
  release();
}

function send(order: Command): void {
  if (!audio && order.action !== "volume") return;
  switch (order.action) {
    case "volume":
      player().volume = order.level;
      return;
    case "pause":
      wanted = false;
      clearTimeout(landing);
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
      return go(at + 1, order.lands ?? 0);
    case "previous":
      if (audio!.currentTime > RESTART_S) {
        audio!.currentTime = 0;
        wanted = true;
        return play();
      }
      return go(at - 1, order.lands ?? 0);
  }
}

function go(to: number, lands: number): void {
  at = (to + queue.length) % queue.length;
  start(lands);
}

/** The `at`th song: told at once, heard `lands` ms later. */
function start(lands: number): void {
  const song = queue[at];
  wanted = true;
  clearTimeout(landing);
  const audio = player();
  audio.pause();
  audio.src = convertFileSrc(song.path);
  tell();
  landing = window.setTimeout(play, lands);
  // The next one's sleeve is ready by then.
  const next = queue[(at + 1) % queue.length];
  if (next.cover) void smallPicture(next.cover);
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
  if (!media.own || !song || !audio) return;
  report(source, {
    file: song.path,
    title: null,
    game: null,
    position: audio.currentTime,
    duration: Number.isFinite(audio.duration) ? audio.duration : song.duration,
    playing: !audio.paused && !audio.ended,
    pinned: true,
  });
}

function player(): HTMLAudioElement {
  if (audio) return audio;
  audio = new Audio();
  audio.addEventListener("playing", () => {
    broken = 0;
    tell();
  });
  audio.addEventListener("ended", () => {
    if (at + 1 < queue.length) command({ action: "next" });
    else stopSongs();
  });
  audio.addEventListener("error", () => {
    if (!media.own || !wanted) return;
    if (++broken >= queue.length) stopSongs();
    else command({ action: "next" });
  });
  return audio;
}

/** Keeps it out of a game's way (and a film's), for as long as avalon runs; returns what ends that. */
export function watchSongs(): () => void {
  return $effect.root(() => {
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
      const now = web.now?.playing ?? false;
      if (now === plays) return;
      plays = now;
      if (now && media.own && audio) untrack(() => send({ action: "pause" }));
    });
    // Paused, it makes way for the music of the next game chosen, if something plays that.
    let game = stage.game?.id;
    $effect(() => {
      const chosen = stage.game?.id;
      if (chosen === game) return;
      game = chosen;
      if (chosen && media.own && !wanted && media.others) stopSongs();
    });
  });
}
