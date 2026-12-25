// What avalon and a phone tell each other (src-tauri/src/phone). The pages of
// avalon say what they are at (`Shown`), the Rust side adds what it knows and
// passes it on (`Seen`); the phone answers with what was pressed.

import type { PadFamily } from "./input/pads";
import type { Language } from "./lang";

/** What is being written, on whichever page has its keyboard open. */
export interface Writing {
  /** Counts the times a keyboard was opened: another one is another text. */
  turn: number;
  /** What it is for. */
  what: string;
  /** What is written so far; null where only what it is written into knows. */
  text: string | null;
  /** What Enter does there. */
  enter: string;
}

export interface Track {
  id: number;
  name: string;
}

/** Something that plays. */
export interface Playing {
  name: string;
  title: string;
  line: string;
  picture: Picture;
  wide: boolean;
  /** Seconds into it, at `at` (the television's clock, in ms). */
  position: number;
  duration: number | null;
  playing: boolean;
  at: number;
  /** It can be gone along. */
  seeks: boolean;
  previous: boolean;
  next: boolean;
  /** A film has these too. */
  subtitles?: { chosen: number; all: Track[] };
  audio?: { chosen: number; all: Track[] };
  /** Its titles are going, and can be skipped. */
  skips?: boolean;
}

/** A page names the pictures as it would for itself; the phone gets one address in their place. */
export type Picture = { pictures: string[] } | string | null;

/** What a page of avalon's is at. */
export interface Shown {
  writing: Writing | null;
  playing: Playing | null;
  /** avalon's own: what is chosen, or where that is. */
  title?: string;
  line?: string;
  cover?: Picture;
  art?: Picture;
  /** The browser's. */
  site?: { host: string; safe: boolean; back: boolean; forward: boolean; tv: boolean } | null;
  /** The game being played or starting, by itself and all merged with it. */
  game?: { ids: string[]; title: string; art: Picture; logo: Picture } | null;
  /** The pictures of the film last put on. */
  film?: Picture;
  /** The name and the colour of every controller, by what it is known by. */
  whose?: Record<string, { name: string; colour: string }>;
  language?: Language;
}

/** What a phone is told. */
export interface Seen {
  /** Whose window is in front; "game": none, or avalon's menu over a game; "elsewhere": something that is no game. */
  place: "main" | "browser" | "film" | "game" | "elsewhere";
  page: Shown | null;
  volume: number | null;
  game: { is: Shown["game"]; since: number; mayPause: boolean; paused: boolean; mouse: boolean; manual: boolean } | null;
  film: Picture;
  pads: { key: string; name: string; family: PadFamily; percent: number | null; charging: boolean; wired: boolean }[];
  whose: Shown["whose"] | null;
  language: Language | null;
  me: { plays: boolean; key: string | null };
}

/** What a phone asks of the page in front. */
export type Ask =
  | { ask: "home" | "search" | "toggle" | "previous" | "next" | "skip" | "enter" | "close" | "back" | "forward" | "reload" | "keyboard" }
  /** The computer is this loud now. */
  | { ask: "loudness"; level: number }
  | { ask: "seek"; to: number }
  | { ask: "subtitles" | "audio"; id: number }
  /** So many letters off the end, and these after what is left. */
  | { ask: "write"; erase: number; text: string };
