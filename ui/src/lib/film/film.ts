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

/** How a picture of another shape than the screen is put on it. */
export type Picture = "whole" | "fill" | "stretch";

type Control =
  | { kind: "pause"; value: boolean }
  | { kind: "picture"; value: Picture }
  | { kind: "seek" | "volume" | "audio" | "subtitles" | "subtitleDelay" | "audioDelay" | "speed"; value: number };

export interface Start {
  anew: boolean;
  /** Seconds into it to begin at, wherever it was left. */
  from: number | null;
  volume: number;
  /** In percent, and whether they stand on a dark ground. */
  subtitles: { size: number; ground: boolean };
}

export const film = {
  /** What the window was asked to show, if it was not told yet. */
  asked: () => invoke<Programme | null>("film_asked"),
  begin: (path: string, start: Start) => invoke<void>("film_begin", { path, start }),
  control: (control: Control) => invoke<void>("film_control", { control }),
  /** Where the titles of an episode are, in seconds, if they were found. */
  titles: (path: string) => invoke<{ from: number; to: number } | null>("media_intro", { path }),
  end: () => invoke<void>("film_end"),
  hide: () => invoke<void>("film_hide"),
};

/** Which language a track is in, if it says so: "Track 1 - [English]". */
export const languageOf = (name: string): string | null => name.match(/\[(.+)\]$/)?.[1] ?? null;

/** A track as it is called, without the engine's own "Track 1 - [English]". */
export function trackName(name: string): string {
  const [, before, language] = name.match(/^(.*?)(?:\s+-\s+)?\[(.+)\]$/) ?? [];
  if (!language) return name;
  return /^(Track \d+)?$/.test(before) ? language : `${before} (${language})`;
}
