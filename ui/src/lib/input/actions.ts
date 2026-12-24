// Every input device is translated into these few actions. Views only ever
// react to actions, so they work the same with a gamepad, keyboard or remote.

import { withSound, type Sound } from "../audio";
import { onBeat } from "../pace";

export type Direction = "up" | "down" | "left" | "right";
/** "options": the controller's menu / options button (three lines), for what is in focus.
    "grab" / "drop": the right trigger (Shift on a keyboard) pulled and let go,
    to carry what is in focus while it is held.
    "pause": X (Space), "previous" / "next": the bumpers (Page Up / Page Down),
    for the music player. X is also the second thing to do with what is in
    focus, where a hint says so (the wishlist, on the Store cube). */
export type Action = Direction | "confirm" | "back" | "options" | "grab" | "drop" | "pause" | "previous" | "next";
/** What devices send: the actions, plus those that never reach a view: "menu"
    (the controller's main button, Xbox, PS, ...) for the system menu, "media"
    (View, M) for the View menu, "continue" (Y, C) for the music, "search" (F), "louder" and "quieter"
    (the right stick up and down, + and -) for how loud it is. */
export type Input = Action | Global;
type Global = "menu" | "media" | "continue" | "search" | "louder" | "quieter";

/** Held, it goes on and on. */
export const repeats = (input: Input) => isDirection(input) || input === "louder" || input === "quieter";

export function isDirection(action: Input): action is Direction {
  return action === "up" || action === "down" || action === "left" || action === "right";
}

type Handler = (action: Action) => void;

// A stack: only the most recently subscribed handler receives actions. A view
// that is still animating out has subscribed earlier, so it can never react
// to input meant for the view that replaced it. Same for future overlays.
const handlers: Handler[] = [];

/** Who gets the actions now: changes when something opens over it. */
export function listener(): Handler | undefined {
  return handlers.at(-1);
}

/** Subscribes to actions; returns the unsubscribe function. */
export function onAction(handler: Handler): () => void {
  handlers.push(handler);
  return () => {
    const index = handlers.lastIndexOf(handler);
    if (index !== -1) handlers.splice(index, 1);
  };
}

// The main button and View are not for the views: they always reach the
// system menu and the music player, which open or close themselves.
// Of several who answer one, the last that asked for it does.
const globals = new Map<Global, (() => void)[]>();
let lastMenu = 0;
// A press that shakes is one press.
const MENU_DEBOUNCE_MS = 250;

function onGlobal(input: Global, handler: () => void): () => void {
  globals.set(input, [...(globals.get(input) ?? []), handler]);
  return () => void globals.set(input, (globals.get(input) ?? []).filter((one) => one !== handler));
}

/** Sets who answers the main button; returns the unsubscribe function. */
export const onMenu = (handler: () => void) => onGlobal("menu", handler);

/** Sets who answers View (M); returns the unsubscribe function. */
export const onMedia = (handler: () => void) => onGlobal("media", handler);

/** Sets who answers Y (C); returns the unsubscribe function. */
export const onContinue = (handler: () => void) => onGlobal("continue", handler);

/** Sets who answers F, the search; returns the unsubscribe function. */
export const onSearch = (handler: () => void) => onGlobal("search", handler);

/** Sets who answers the right stick up (1) and down (-1), a step for each; returns the unsubscribe function. */
export function onLoudness(handler: (by: 1 | -1) => void): () => void {
  const stops = [onGlobal("louder", () => handler(1)), onGlobal("quieter", () => handler(-1))];
  return () => stops.forEach((stop) => stop());
}

export function emit(action: Input): void {
  onBeat(() => deliver(action));
}

const isGlobal = (input: Input): input is Global => !(input in DEFAULT_SOUND);

function deliver(action: Input): void {
  if (action === "menu") {
    const now = performance.now();
    if (now - lastMenu < MENU_DEBOUNCE_MS) return;
    lastMenu = now;
  }
  if (isGlobal(action)) {
    globals.get(action)?.at(-1)?.();
    return;
  }
  // Every action sounds; the view may pick a different sound (or none) with `cue`.
  const handler = handlers.at(-1);
  withSound(DEFAULT_SOUND[action], () => handler?.(action));
  for (const watcher of watchers) watcher(action);
}

// Things that only react to input (the theme stirring as you move) and never
// take it: every action reaches them, after the view has handled it.
const watchers = new Set<Handler>();

/** Hears every action without taking it; returns the unsubscribe function. */
export function watchActions(watcher: Handler): () => void {
  watchers.add(watcher);
  return () => watchers.delete(watcher);
}

const DEFAULT_SOUND: Record<Action, Sound | null> = {
  up: "move",
  down: "move",
  left: "move",
  right: "move",
  confirm: "confirm",
  back: "back",
  // Silent unless something has options: the view then cues the menu opening.
  options: null,
  // Silent unless something is picked up or put down: the view cues it.
  grab: null,
  drop: null,
  // The music player cues its own.
  pause: null,
  previous: null,
  next: null,
};
