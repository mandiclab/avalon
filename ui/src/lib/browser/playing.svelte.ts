// What stays of the browser once that was left (src-tauri/src/browser): the tabs,
// and what plays in one of them, a film on YouTube, a song on YouTube Music. avalon
// shows it, pauses it, goes back to it and closes it. While the browser itself is in front there is
// nothing here: the page is seen then.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { api } from "../api";
import { APPS, isMusic } from "./apps";
import { gainOf, levelOf } from "../loudness";
import { hostOf } from "./sites.svelte";
import { keepTabs, tabsBefore } from "./tabs";

/** As the page last said. */
interface Told {
  /** The page's own number. */
  id: number;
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
  /** How loud the page has it, 0 to 1: the gain it says, and what is played has avalon's volume of that (loudness.ts). */
  volume: number;
  canNext: boolean;
  canPrevious: boolean;
}

export interface WebPlaying extends Told {
  /** What the site is called: "YouTube", or its address. */
  site: string;
  /** When it was said (performance.now()). */
  at: number;
}

/** A page out of sight. One from before avalon was closed has a number below 0: only its address is there until it is opened. */
export interface Tab extends WebPlaying {
  /** It has something to play; else only its page is known. */
  media: boolean;
}

type Order = { kind: "play" | "pause" | "next" | "previous" | "close" } | { kind: "volume" | "seek"; value: number };

/** `now` is null when nothing plays out of sight; `tabs` are all that are there, the last one left first. */
export const web = $state<{ now: WebPlaying | null; tabs: Tab[] }>({ now: null, tabs: [] });

const order = (order: Order) => invoke<void>("browser_order", { order }).catch(() => {});

export const playWeb = () => order({ kind: "play" });
export const pauseWeb = () => order({ kind: "pause" });
export const toggleWeb = () => (web.now?.playing ? pauseWeb() : playWeb());
export const nextWeb = () => order({ kind: "next" });
export const previousWeb = () => order({ kind: "previous" });
/** Its own volume, which its page has too; nothing else is louder or quieter for it. */
export const setWebVolume = (level: number) => {
  if (web.now) web.now = turned(web.now, level);
  return order({ kind: "volume", value: gainOf(level) });
};
/** To this second of it. */
export const seekWeb = (to: number) => {
  if (web.now) web.now = { ...web.now, position: to, at: performance.now() };
  return order({ kind: "seek", value: to });
};
/** Ends it, its page too. */
export const closeWeb = () => order({ kind: "close" });
/** Back to its page, as it was left. */
export const openWeb = async (): Promise<void> => {
  if (web.now) await api.browserOpen(web.now.url, web.now.id);
};
export function closeTab(tab: Tab): void {
  if (tab.id >= 0) return void invoke<void>("browser_close", { tab: tab.id }).catch(() => {});
  before = before.filter(({ id }) => id !== tab.id);
  showTabs();
}

/** Back to a tab, as it was left. One from before comes anew: where in it one was, only YouTube takes. */
export function openTab({ id, url, position }: Tab): Promise<void> {
  if (id >= 0) return api.browserOpen(url, id);
  opened = id;
  const at = new URL(url);
  if (position >= 1 && isTimed(at)) at.searchParams.set("t", `${Math.floor(position)}s`);
  return api.browserOpen(at.href);
}
const isTimed = ({ hostname, pathname }: URL) => hostname === "www.youtube.com" && pathname === "/watch";

/** The browser's data was forgotten, and these with it. */
export function forgetTabs(): void {
  before = [];
  showTabs();
}
/** Silent while a game is starting; avalon's stepping aside and a film are seen to in Rust. */
export const hushWeb = (on: boolean) => invoke<void>("browser_hush", { on }).catch(() => {});

function siteOf({ url }: Told): string {
  const host = hostOf(url);
  return APPS.find((app) => hostOf(app.url) === host)?.name ?? host;
}

/** YouTube's own channels for songs, not videos: their pictures are album covers with something put at their sides. */
const TOPIC = / - Topic$/;

/** Which pictures are wide, once they were seen. */
const wide = $state<Record<string, boolean>>({});
/** A picture this much wider than high is a video's, not an album's. */
const WIDE = 1.2;

export function sawPicture(address: string, { naturalWidth, naturalHeight }: HTMLImageElement): void {
  if (naturalHeight) wide[address] = naturalWidth / naturalHeight > WIDE;
}

/** Whether what plays is a video, shown by a wide picture, or a song with the square cover of its album. The picture itself tells; until it is there, the site does. */
export function isVideo({ url, artist, picture }: Told): boolean {
  if (!picture || TOPIC.test(artist)) return false;
  return wide[picture] ?? !isMusic(hostOf(url));
}

/** Who it is by; "" when the page does not say. */
export const artistOf = ({ artist }: Told) => artist.replace(TOPIC, "");

/** Turned louder or quieter, it is shown so at once; what the page says meanwhile may be from before. */
const TURNING_MS = 600;
let turning: { level: number; until: number } | null = null;
export function turned(now: WebPlaying, level: number): WebPlaying {
  turning = { level, until: performance.now() + TURNING_MS };
  return { ...now, volume: level };
}

function received(told: Told | null): WebPlaying | null {
  if (!told) return null;
  // A page rounds it: said back, it is still what was asked.
  const same = turning && Math.round(gainOf(turning.level) * 100) === Math.round(told.volume * 100);
  const volume = turning && (same || performance.now() < turning.until) ? turning.level : levelOf(told.volume);
  return { ...told, volume, site: siteOf(told), at: performance.now() };
}
const take = (told: Told | null) => (web.now = received(told));
const told = <T extends Told>(tab: T) => ({ ...tab, site: siteOf(tab), at: performance.now() });

/** Those there are, and those from before avalon was closed that were not opened since. */
let live: Tab[] = [];
let before: Tab[] = [];
/** The one of those that was opened last: it is a page now, for as long as that stays. */
let opened: number | null = null;
/** As many as are kept (src-tauri/src/browser/pages.rs). */
const MOST = 5;

function showTabs(): void {
  before = before.slice(0, Math.max(0, MOST - live.length));
  web.tabs = [...live, ...before];
  keepTabs(web.tabs);
}

function takeTabs(tabs: (Told & { media: boolean })[]): void {
  live = tabs.map(told);
  before = before.filter(({ id, url }) => id !== opened && !live.some((tab) => tab.url === url));
  opened = null;
  showTabs();
}

/** For the window over the pages: what the one in front plays. Returns what ends it. */
export function watchFront(told: (now: WebPlaying | null) => void): () => void {
  const stop = listen<Told | null>("browser-front", ({ payload }) => told(received(payload)));
  return () => void stop.then((unlisten) => unlisten());
}

export const readFront = async () => received(await invoke<Told | null>("browser_front").catch(() => null));

/** For as long as avalon runs; returns what ends it. */
export function watchWeb(): () => void {
  before = tabsBefore().map((tab, i) => told({ ...tab, id: -1 - i, playing: false, volume: 1, canNext: false, canPrevious: false, media: isTimed(new URL(tab.url)) && tab.duration > 0 }));
  web.tabs = before;
  const stops = [
    listen<Told | null>("browser-playing", ({ payload }) => take(payload)),
    listen<Tab[]>("browser-tabs", ({ payload }) => takeTabs(payload)),
  ];
  // avalon's page may have been made anew meanwhile.
  invoke<Told | null>("browser_playing")
    .then((told) => told && !web.now && take(told))
    .catch(() => {});
  invoke<Tab[]>("browser_tabs")
    .then((tabs) => live.length === 0 && tabs.length > 0 && takeTabs(tabs))
    .catch(() => {});
  return () => stops.forEach((stop) => void stop.then((unlisten) => unlisten()));
}
