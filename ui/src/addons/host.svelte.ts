// Runs the switched-on addons. Each one lives in its own hidden, sandboxed
// frame (no access to avalon or the disk) and talks to avalon only through
// messages, which `addon-api.js` wraps as `window.avalon` inside the frame.

import { api } from "../lib/api";
import { stage } from "../lib/stage.svelte";
import { addonUrl, addons, type Addon } from "./api";

interface Running {
  addon: Addon;
  frame: HTMLIFrameElement;
  /** Events it listens to. */
  events: Set<string>;
}

const running = new Map<string, Running>();

/** What is installed, switched on or not: the home row's Addons tile counts it. */
export const installed = $state({ count: 0 });
let container: HTMLElement | null = null;
let active = document.hasFocus();

/** Events an addon can listen to, and their current value for that addon. */
const current: Record<string, (addon: Running) => unknown> = {
  game: () => (stage.game ? { id: stage.game.id, title: stage.game.title } : null),
  active: () => active,
  settings: ({ addon }) => addon.values,
};

/** Starts the switched-on addons; returns a function that stops them all. */
export function startAddons(): () => void {
  container = document.createElement("div");
  container.hidden = true;
  document.body.append(container);

  window.addEventListener("message", answer);
  const onFocus = () => setActive(true);
  const onBlur = () => setActive(false);
  window.addEventListener("focus", onFocus);
  window.addEventListener("blur", onBlur);
  const stopWatching = $effect.root(() => {
    $effect(() => {
      void stage.game;
      send("game");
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
  installed.count = list.length;
  const wanted = new Map(list.filter((addon) => addon.enabled).map((addon) => [addon.id, addon]));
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

function start(addon: Addon) {
  if (!container) return;
  const frame = document.createElement("iframe");
  // Scripts only: a unique origin, no access to avalon, its storage or Tauri.
  frame.sandbox.add("allow-scripts");
  frame.allow = "autoplay";
  frame.src = addonUrl(addon.id);
  container.append(frame);
  running.set(addon.id, { addon, frame, events: new Set() });
}

function stop(id: string) {
  running.get(id)?.frame.remove();
  running.delete(id);
}

function setActive(value: boolean) {
  active = value;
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
    default:
      throw new Error(`unknown method "${method}"`);
  }
}
