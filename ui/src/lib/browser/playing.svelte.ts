// What plays in the browser once that was left (src-tauri/src/browser): a film on
// YouTube, a song on YouTube Music, whatever a page has. avalon shows it, pauses
// it, goes back to it and closes it. While the browser itself is in front there is
// nothing here: the page is seen then.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { api } from "../api";
import { APPS } from "./apps";
import { hostOf } from "./sites.svelte";

/** As the page last said. */
interface Told {
  /** Where the page is, what it is called, its icon ("" for none). */
  url: string;
  page: string;
  icon: string;
  title: string;
  /** "" when the page does not say. */
  artist: string;
  /** The address of its picture; "" for none. */
  picture: string;
  /** False: paused, and still there. */
  playing: boolean;
  /** Seconds into it, at `at`. */
  position: number;
  /** In seconds; 0 when unknown, or for a broadcast. */
  duration: number;
  canNext: boolean;
  canPrevious: boolean;
}

export interface WebPlaying extends Told {
  /** What the site is called: "YouTube", or its address. */
  site: string;
  /** When it was said (performance.now()). */
  at: number;
}

type Order = { kind: "play" | "pause" | "next" | "previous" | "close" } | { kind: "seek"; value: number };

/** `now` is null when nothing plays out of sight. */
export const web = $state<{ now: WebPlaying | null }>({ now: null });

const order = (order: Order) => invoke<void>("browser_order", { order }).catch(() => {});

export const playWeb = () => order({ kind: "play" });
export const pauseWeb = () => order({ kind: "pause" });
export const toggleWeb = () => (web.now?.playing ? pauseWeb() : playWeb());
export const nextWeb = () => order({ kind: "next" });
export const previousWeb = () => order({ kind: "previous" });
/** To this second. */
export const seekWeb = (value: number) => order({ kind: "seek", value });
/** Ends it, its page too. */
export const closeWeb = () => order({ kind: "close" });
/** Back to its page, as it was left. */
export const openWeb = async () => {
  if (web.now) await api.browserOpen(web.now.url);
};
/** Silent while a game is starting; avalon's stepping aside and a film are seen to in Rust. */
export const hushWeb = (on: boolean) => invoke<void>("browser_hush", { on }).catch(() => {});

/** Seconds into it now (it moves on while playing). */
export function webPosition(now: WebPlaying): number {
  const position = now.position + (now.playing ? (performance.now() - now.at) / 1000 : 0);
  return now.duration > 0 ? Math.min(position, now.duration) : position;
}

function siteOf({ url }: Told): string {
  const host = hostOf(url);
  return APPS.find((app) => hostOf(app.url) === host)?.name ?? host;
}

const take = (told: Told | null) => (web.now = told && { ...told, site: siteOf(told), at: performance.now() });

/** For as long as avalon runs; returns what ends it. */
export function watchWeb(): () => void {
  const stop = listen<Told | null>("browser-playing", ({ payload }) => take(payload));
  // avalon's page may have been made anew meanwhile.
  invoke<Told | null>("browser_playing")
    .then((told) => told && !web.now && take(told))
    .catch(() => {});
  return () => void stop.then((unlisten) => unlisten());
}
