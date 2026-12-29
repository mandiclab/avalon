// What avalon has the page do (src-tauri/src/browser/mod.rs), and what it hears of it.

import type { Way } from "./swipe";
import { invoke } from "@tauri-apps/api/core";

/** The page on top. */
export interface PageState {
  url: string;
  title: string;
  icon: string;
  loading: boolean;
  /** It could not be reached. */
  failed: boolean;
  canGoBack: boolean;
  canGoForward: boolean;
  /** A film has the whole screen. */
  fullscreen: boolean;
  /** It is made for a television, and gone through with a remote. */
  tv: boolean;
}

/** Where the browser is opened: at an address, or at a tab again as it was left. */
export interface Target {
  url: string;
  tab: number | null;
}

export interface Choice {
  label: string;
  off: boolean;
}

/** What the script in the page tells (page.js). */
export type Told =
  | { kind: "field"; lines: boolean }
  | { kind: "noField" }
  | { kind: "noSearch" }
  | { kind: "list"; options: Choice[]; chosen: number }
  | { kind: "cursor"; shape: string }
  | { kind: "across"; way: Way; free: boolean }
  | { kind: "close" };

export interface Mouse {
  kind: "move" | "press" | "release" | "scroll";
  x: number;
  y: number;
  held?: boolean;
  clicks?: number;
  scrollX?: number;
  scrollY?: number;
}

/** How the pages are left: the one in front done with (only music plays on), gone away from (what plays, plays on), or kept for later as it is. */
export type Leave = "close" | "away" | "keep";

type Task = { task: "pick"; index: number } | { task: "seek"; by: number } | { task: "volume"; level: number } | { task: "search" | "unfocus" | "reveal" | "toggle" | "pause" | "next" | "previous" | "fill" | "shrink" };

/** The keys that are pressed for what they do, with their codes. */
const CODES = { Backspace: 8, Enter: 13, Escape: 27, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, F24: 135, MediaPlayPause: 179 };
export type NamedKey = keyof typeof CODES;

const MODIFIERS = { alt: 1, ctrl: 2, meta: 4, shift: 8 };

export const page = {
  /** What avalon's window was asked to open, if it was not told yet. */
  asked: () => invoke<Target | null>("browser_asked"),
  begin: (target: Target, top: number) => invoke<boolean>("browser_begin", { target, top }),
  layout: (top: number, bottom: number) => invoke<void>("browser_layout", { top, bottom }),
  visit: (url: string) => invoke<void>("browser_visit", { url }),
  /** False when there is nowhere to go. */
  go: (to: "back" | "forward" | "reload") => invoke<boolean>("browser_go", { to }),
  mouse: (mouse: Mouse) => invoke<void>("browser_mouse", { mouse }),
  tell: (task: Task) => invoke<void>("browser_tell", { task }),
  zoom: (factor: number) => invoke<void>("browser_zoom", { factor }),
  answer: (yes: boolean) => invoke<void>("browser_answer", { yes }),
  /** `music`: the sites that play on however they are left. */
  end: (how: Leave, music: string[]) => invoke<void>("browser_end", { how, music }),
  hide: () => invoke<void>("browser_hide"),

  key(key: NamedKey, down: boolean): void {
    const text = key === "Enter" ? "\r" : null;
    send({ key, code: key, keyCode: CODES[key], text, modifiers: 0, down });
  },
  /** Presses a key and lets it go. */
  tap(key: NamedKey): void {
    page.key(key, true);
    page.key(key, false);
  },
  /** The film on the page has the whole screen, or no longer. */
  fill(): void {
    // A page may only fill the screen right after something was pressed in it: a key that does nothing.
    page.tap("F24");
    page.tell({ task: "fill" });
  },
  /** Writes into what has the page's focus, a key for each letter. */
  type(text: string): void {
    for (const letter of text) {
      const keyCode = /^[a-z0-9 ]$/i.test(letter) ? letter.toUpperCase().charCodeAt(0) : 0;
      const key = { key: letter, code: "", keyCode, modifiers: 0 };
      send({ ...key, text: letter, down: true });
      send({ ...key, text: null, down: false });
    }
  },
  /** A key of the real keyboard, as it was pressed. */
  pass(event: KeyboardEvent, down: boolean): void {
    const modifiers =
      (event.altKey ? MODIFIERS.alt : 0) | (event.ctrlKey ? MODIFIERS.ctrl : 0) | (event.metaKey ? MODIFIERS.meta : 0) | (event.shiftKey ? MODIFIERS.shift : 0);
    // Ctrl and Alt together are AltGr, which writes.
    const writes = event.key.length === 1 && event.ctrlKey === event.altKey;
    const text = event.key === "Enter" ? "\r" : writes ? event.key : null;
    send({ key: event.key, code: event.code, keyCode: event.keyCode, text, modifiers: writes ? modifiers & MODIFIERS.shift : modifiers, down });
  },
};

function send(key: { key: string; code: string; keyCode: number; text: string | null; modifiers: number; down: boolean }): void {
  invoke("browser_key", { key });
}
