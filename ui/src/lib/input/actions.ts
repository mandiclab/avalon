// Every input device is translated into these few actions. Views only ever
// react to actions, so they work the same with a gamepad, keyboard or remote.

import { withSound, type Sound } from "../audio";

export type Direction = "up" | "down" | "left" | "right";
/** "options": the controller's menu / options button (three lines), for what is in focus.
    "grab" / "drop": the right trigger (Shift on a keyboard) pulled and let go,
    to carry what is in focus while it is held. */
export type Action = Direction | "confirm" | "back" | "options" | "grab" | "drop";
/** What devices send: the actions, plus "menu" (the controller's main button,
    Xbox, PS, ...), which goes to the system menu and never to a view. */
export type Input = Action | "menu";

export function isDirection(action: Input): action is Direction {
  return action === "up" || action === "down" || action === "left" || action === "right";
}

type Handler = (action: Action) => void;

// A stack: only the most recently subscribed handler receives actions. A view
// that is still animating out has subscribed earlier, so it can never react
// to input meant for the view that replaced it. Same for future overlays.
const handlers: Handler[] = [];

/** Subscribes to actions; returns the unsubscribe function. */
export function onAction(handler: Handler): () => void {
  handlers.push(handler);
  return () => {
    const index = handlers.lastIndexOf(handler);
    if (index !== -1) handlers.splice(index, 1);
  };
}

// The main button is not for the views: it always reaches the system menu,
// which opens or closes itself.
let menuHandler: (() => void) | null = null;
let lastMenu = 0;
// One press can arrive twice (the browser and the Xbox button watcher).
const MENU_DEBOUNCE_MS = 250;

/** Sets who answers the main button; returns the unsubscribe function. */
export function onMenu(handler: () => void): () => void {
  menuHandler = handler;
  return () => {
    if (menuHandler === handler) menuHandler = null;
  };
}

export function emit(action: Input): void {
  if (action === "menu") {
    const now = performance.now();
    if (now - lastMenu < MENU_DEBOUNCE_MS) return;
    lastMenu = now;
    menuHandler?.();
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
};
