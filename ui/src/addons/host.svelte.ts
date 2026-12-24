// Runs the switched-on addons. Each one lives in its own unseen, sandboxed
// frame (no access to avalon or the disk) and talks to avalon only through
// messages, which `addon-api.js` wraps as `window.avalon` inside the frame.

import { api } from "../lib/api";
import * as media from "../lib/media.svelte";
import { bringThemes, type ShelfTheme } from "../lib/shelfThemes.svelte";
import { web } from "../lib/browser/playing.svelte";
import { stage } from "../lib/stage.svelte";
import { addonPage, addonUrl, addons, type Addon } from "./api";

interface Running {
  addon: Addon;
  frame: HTMLIFrameElement;
  /** Events it listens to. */
  events: Set<string>;
  /** As a source of music for the player. */
  source: media.Source;
}

const running = new Map<string, Running>();

/** The addons whose shelf themes avalon has. */
let themed: string[] = [];

let container: HTMLElement | null = null;
let front = document.hasFocus();
/** avalon is in front, no game is starting or played, and neither the user's own music nor a site is heard: an addon may play. */
const isActive = () => front && !stage.quiet && !media.media.own && !web.now?.playing;
let active = isActive();

/** Events an addon can listen to, and their current value for that addon. */
const current: Record<string, (addon: Running) => unknown> = {
  game: () => (stage.game ? { id: stage.game.id, title: stage.game.title } : null),
  active: () => active,
  settings: ({ addon }) => addon.values,
};
/** Events that only happen, with nothing to tell right away. */
const momentary = new Set(["media"]);

/** Starts the switched-on addons; returns a function that stops them all. */
export function startAddons(): () => void {
  container = document.createElement("div");
  // Unseen, but within the screen: the browser lets the timers of a frame that
  // is not displayed, clipped away or off the screen run only once a second,
  // which turns an addon's fades into jumps and starts its songs late.
  container.style.cssText = "position: fixed; top: 0; left: 0; opacity: 0; pointer-events: none";
  container.inert = true;
  document.body.append(container);

  window.addEventListener("message", answer);
  const onFocus = () => setFront(true);
  const onBlur = () => setFront(false);
  window.addEventListener("focus", onFocus);
  window.addEventListener("blur", onBlur);
  const stopWatching = $effect.root(() => {
    $effect(() => {
      void stage.game;
      send("game");
    });
    $effect(() => {
      void stage.quiet;
      void media.media.own;
      void web.now?.playing;
      updateActive();
    });
  });

  refreshAddons();
  return () => {
    stopWatching();
    window.removeEventListener("message", answer);
    window.removeEventListener("focus", onFocus);
    window.removeEventListener("blur", onBlur);
    for (const id of [...running.keys()]) stop(id);
    container?.remove();
    container = null;
  };
}

/** Brings the running addons in line with what is installed and switched on. */
export async function refreshAddons(): Promise<void> {
  const list = await addons.list();
  const on = list.filter((addon) => addon.enabled);
  for (const id of themed) if (!on.some((addon) => addon.id === id)) bringThemes(id, []);
  themed = on.map((addon) => addon.id);
  for (const addon of on) bringThemes(addon.id, addon.shelfThemes.map((theme) => themeFrom(addon, theme)));
  const wanted = new Map(on.filter((addon) => addon.runs).map((addon) => [addon.id, addon]));
  for (const id of [...running.keys()]) if (!wanted.has(id)) stop(id);
  for (const addon of wanted.values()) {
    const live = running.get(addon.id);
    if (!live) start(addon);
    else if (JSON.stringify(live.addon.values) !== JSON.stringify(addon.values)) {
      // A setting changed: the addon hears it at once, without restarting.
      live.addon = addon;
      if (live.events.has("settings")) post(live, { type: "event", name: "settings", data: addon.values });
    }
  }
}

/** A theme as avalon uses it: its id unique among all addons, its files as URLs. */
function themeFrom(addon: Addon, theme: ShelfTheme): ShelfTheme {
  const url = (file: string | null) => file && addonUrl(addon.id, file);
  const box = theme.case;
  return {
    ...theme,
    id: `${addon.id}/${theme.id}`,
    scene: url(theme.scene),
    mark: url(theme.mark),
    case: box && {
      ...box,
      front: url(box.front),
      spine: url(box.spine),
      lid: url(box.lid),
      tray: url(box.tray),
      disc: box.disc && { ...box.disc, face: url(box.disc.face) },
    },
  };
}

function start(addon: Addon) {
  if (!container) return;
  const frame = document.createElement("iframe");
  // Scripts only: a unique origin, no access to avalon, its storage or Tauri.
  frame.sandbox.add("allow-scripts");
  frame.allow = "autoplay";
  frame.style.cssText = "position: absolute; top: 0; left: 0; width: 1px; height: 1px; border: 0";
  frame.src = addonPage(addon.id);
  container.append(frame);
  const events = new Set<string>();
  const source: media.Source = {
    id: addon.id,
    name: addon.name,
    send: (command) => {
      if (events.has("media")) post(live, { type: "event", name: "media", data: command });
    },
    tags: (file) => addons.tags(addon.id, file),
    picture: (file) => `${addonUrl(addon.id, file)}?picture`,
  };
  const live: Running = { addon, frame, events, source };
  running.set(addon.id, live);
}

function stop(id: string) {
  running.get(id)?.frame.remove();
  running.delete(id);
  media.withdraw(id);
}

function setFront(value: boolean) {
  front = value;
  updateActive();
}

function updateActive() {
  if (active === isActive()) return;
  active = isActive();
  send("active");
}

/** Tells every addon listening to `name` its current value. */
function send(name: string) {
  for (const addon of running.values()) {
    if (addon.events.has(name)) post(addon, { type: "event", name, data: current[name](addon) });
  }
}

function post(addon: Running, message: unknown) {
  addon.frame.contentWindow?.postMessage(message, "*");
}

interface Call {
  type: "call";
  id: number;
  method: string;
  args: unknown[];
}

async function answer(event: MessageEvent) {
  const addon = [...running.values()].find((each) => each.frame.contentWindow === event.source);
  const message = event.data as Call;
  if (!addon || message?.type !== "call") return;
  try {
    const result = await call(addon, message.method, message.args);
    post(addon, { type: "reply", id: message.id, result });
  } catch (error) {
    post(addon, { type: "reply", id: message.id, error: String(error) });
  }
}

/** What an addon may ask of avalon. */
async function call(addon: Running, method: string, args: unknown[]): Promise<unknown> {
  switch (method) {
    case "subscribe": {
      const name = String(args[0]);
      if (momentary.has(name)) {
        addon.events.add(name);
        return null;
      }
      if (!(name in current)) throw new Error(`unknown event "${name}"`);
      addon.events.add(name);
      // The current value right away, so the addon never has to ask.
      post(addon, { type: "event", name, data: current[name](addon) });
      return null;
    }
    case "files":
      return addons.files(addon.addon.id, String(args[0] ?? ""));
    case "folders":
      return addons.folders(addon.addon.id, String(args[0] ?? ""));
    case "makeFolder":
      return addons.makeFolder(addon.addon.id, String(args[0] ?? ""));
    case "games": {
      // Every game in the library (the hidden ones left out): only what an addon needs to know.
      const games = await api.allGames();
      return games.map(({ id, title, installed }) => ({ id, title, installed }));
    }
    case "mediaAlbums":
      media.offer(addon.source, albumsFrom(args[0]));
      return null;
    case "mediaPlaying":
      media.report(addon.source, nowFrom(args[0]));
      return null;
    case "mediaCorner":
      media.corner(addon.source, args[0] !== false);
      return null;
    default:
      throw new Error(`unknown method "${method}"`);
  }
}

// What an addon says about its music comes from a sandbox: only what is
// expected is kept, of the right kind.

const text = (value: unknown): string | null => (typeof value === "string" && value !== "" ? value : null);
const seconds = (value: unknown): number | null =>
  typeof value === "number" && Number.isFinite(value) && value >= 0 ? value : null;

function albumsFrom(value: unknown): media.Album[] {
  if (!Array.isArray(value)) throw new Error("albums must be a list");
  return value.flatMap((album) => {
    const game = text(album?.game);
    const files = Array.isArray(album?.files) ? album.files.map(text).filter((file: string | null) => file !== null) : [];
    return game && files.length > 0 ? [{ game, files }] : [];
  });
}

function nowFrom(value: unknown): Omit<media.NowPlaying, "at"> | null {
  if (value === null || value === undefined) return null;
  const now = value as Record<string, unknown>;
  const file = text(now.file);
  if (!file) throw new Error("what is playing needs its file");
  return {
    file,
    title: text(now.title),
    game: text(now.game),
    position: seconds(now.position) ?? 0,
    duration: seconds(now.duration),
    playing: now.playing !== false,
    pinned: now.pinned === true,
  };
}
