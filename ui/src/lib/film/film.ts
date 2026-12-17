// What avalon has the film do (src-tauri/src/film/mod.rs), and what it hears of it.

import { invoke } from "@tauri-apps/api/core";

/** One film, or one episode. */
export interface Showing {
  path: string;
  title: string;
  /** Under the title: the year, or which episode it is. */
  line: string;
}

/** What is shown one after another, from the `at`th. */
export interface Programme {
  films: Showing[];
  at: number;
  /** From the beginning, wherever it was left. */
  anew: boolean;
}

export interface Tracks {
  /** -1: none. */
  chosen: number;
  all: { id: number; name: string }[];
}

export interface FilmState {
  path: string;
  phase: "opening" | "playing" | "paused" | "ended" | "failed";
  /** In seconds. */
  position: number;
  /** 0 while not known. */
  duration: number;
  audio: Tracks;
  subtitles: Tracks;
}

type Control =
  | { kind: "pause"; value: boolean }
  | { kind: "seek" | "volume" | "audio" | "subtitles" | "subtitleDelay"; value: number };

export const film = {
  /** What the window was asked to show, if it was not told yet. */
  asked: () => invoke<Programme | null>("film_asked"),
  begin: (path: string, anew: boolean, volume: number) => invoke<void>("film_begin", { path, anew, volume }),
  control: (control: Control) => invoke<void>("film_control", { control }),
  end: () => invoke<void>("film_end"),
  hide: () => invoke<void>("film_hide"),
};

/** A track as it is called, without the engine's own "Track 1 - [English]". */
export function trackName(name: string): string {
  const [, before, language] = name.match(/^(.*?)(?:\s+-\s+)?\[(.+)\]$/) ?? [];
  if (!language) return name;
  return /^(Track \d+)?$/.test(before) ? language : `${before} (${language})`;
}
