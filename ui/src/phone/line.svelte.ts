// The phone's line to the television: what it is told, and what it says. The
// key came with the code, after the # of the address, and is kept on the phone.
// Broken, the line is made again by itself, for as long as the page is seen.

import { isLanguage, language } from "../lib/lang";
import type { Ask, Seen } from "../lib/phoneTalk";

const KEY = "avalon.phone.key";
const ID = "avalon.phone.id";
const SETTINGS = "avalon.settings";

const HERE_EVERY_MS = 4000;
/** Without an answer for so long the line is dead, whatever the phone thinks of it. */
const SILENT_MS = 9000;
const [AGAIN_MS, AGAIN_AT_MOST_MS] = [400, 3000];
/** So many times without the television before it is said that it does not answer. */
const TRIES = 3;

export const tv = $state<{
  seen: Seen | null;
  /** "stranger": the code is no longer good. */
  line: "connecting" | "on" | "lost" | "stranger";
  /** Something the television could not do. */
  failed: string | null;
  /** The manual it was asked for: where its pages are. */
  manual: { pages: string[]; pdf: boolean } | null;
}>({ seen: null, line: "connecting", failed: null, manual: null });

/** What the television's clock shows more than the phone's, in ms. */
let ahead = 0;
/** The television's time now. */
export const tvNow = () => Date.now() + ahead;

function kept(name: string, made: () => string): string {
  try {
    const saved = localStorage.getItem(name) || made();
    localStorage.setItem(name, saved);
    return saved;
  } catch {
    return made();
  }
}

const inCode = location.hash.slice(1);
if (inCode) {
  try {
    localStorage.setItem(KEY, inCode);
  } catch {
    // Not kept: it is in the address all the same.
  }
}
const key = inCode || kept(KEY, () => "");
const id = kept(ID, () => [...crypto.getRandomValues(new Uint8Array(8))].map((byte) => byte.toString(16).padStart(2, "0")).join(""));

/** What this phone is, as far as it says so. */
function name(): string {
  const { userAgent } = navigator;
  if (/iPhone/.test(userAgent)) return "iPhone";
  if (/iPad/.test(userAgent)) return "iPad";
  // Browsers that keep the model to themselves say "K".
  const model = userAgent.match(/Android [\d.]+; ([^;)]+?)(?: Build|\))/)?.[1];
  return model && model !== "K" && model !== "Mobile" ? model : /Android/.test(userAgent) ? "Android" : "Phone";
}

/** What the phone asks of the television itself; the rest goes to the page in front. */
type Say =
  | { do: "hold"; keys: number; on: boolean; slid: [number, number]; scrolled: [number, number]; taps: number }
  | { do: "play" | "pause"; on: boolean }
  | { do: "volume"; level: number }
  | { do: "quit" | "home" | "manual" | "here" }
  | { do: "page"; ask: Ask };

let socket: WebSocket | null = null;
let tries = 0;
let again = 0;
let heardAt = 0;

export function tell(what: Say): void {
  if (socket?.readyState === WebSocket.OPEN) socket.send(JSON.stringify(what));
}

/** Of the page in front. */
export const ask = (what: Ask) => tell({ do: "page", ask: what });

interface Told {
  state?: Seen;
  now?: number;
  stranger?: true;
  buzz?: number;
  manual?: string[];
  pdf?: boolean;
  failed?: string;
}

function hear(told: Told): void {
  if (told.stranger) tv.line = "stranger";
  if (told.now) ahead = told.now - Date.now();
  if (told.buzz) navigator.vibrate?.(Math.min(told.buzz, 60));
  if (told.manual) tv.manual = { pages: told.manual, pdf: told.pdf ?? false };
  if (told.failed) tv.failed = told.failed;
  if (!told.state) return;
  speak(told.state.language);
  tv.seen = told.state;
  tv.line = "on";
  tries = 0;
}

/** The language of the television is this page's too: it starts anew in it. */
function speak(theirs: Seen["language"]): void {
  if (!isLanguage(theirs) || theirs === language) return;
  try {
    localStorage.setItem(SETTINGS, JSON.stringify({ language: theirs }));
    if (JSON.parse(localStorage.getItem(SETTINGS) ?? "{}").language === theirs) location.reload();
  } catch {
    // Where nothing is kept it stays as it is.
  }
}

function connect(): void {
  clearTimeout(again);
  if (!key) return void (tv.line = "stranger");
  if (document.hidden || (socket && socket.readyState <= WebSocket.OPEN)) return;
  const mine = new WebSocket(`ws://${location.host}/line`);
  socket = mine;
  heardAt = Date.now();
  mine.onopen = () => mine.send(JSON.stringify({ key, id, name: name() }));
  mine.onmessage = ({ data }) => {
    heardAt = Date.now();
    hear(JSON.parse(data));
  };
  mine.onclose = () => {
    if (socket !== mine) return;
    socket = null;
    if (tv.line === "stranger") return;
    tries++;
    tv.line = tries > TRIES ? "lost" : "connecting";
    again = window.setTimeout(connect, Math.min(AGAIN_MS * tries, AGAIN_AT_MOST_MS));
  };
}

/** Returns what ends it. */
export function startLine(): () => void {
  const beat = setInterval(() => {
    if (document.hidden) return;
    if (socket && Date.now() - heardAt > SILENT_MS) {
      const dead = socket;
      dead.close();
      // One that is dead may take long to say that it has closed.
      dead.onclose?.(new CloseEvent("close"));
    }
    tell({ do: "here" });
  }, HERE_EVERY_MS);
  // The phone was asleep: whatever there was is over.
  const wake = () => {
    if (document.hidden) return;
    tries = 0;
    tell({ do: "here" });
    connect();
  };
  document.addEventListener("visibilitychange", wake);
  addEventListener("online", wake);
  connect();
  return () => {
    clearInterval(beat);
    document.removeEventListener("visibilitychange", wake);
    removeEventListener("online", wake);
  };
}
