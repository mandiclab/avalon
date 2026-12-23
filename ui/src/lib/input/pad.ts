// The whole controller, button by button, for what is not gone through in
// steps: a web page under a cursor, the on-screen keyboard. Whoever takes it
// has it while the actions are theirs, like steering (steer.ts): a menu that
// opens over it is gone through as ever, and it is theirs again after. Only the
// main button (Xbox, PS) stays avalon's.

import { listener } from "./actions";
import { BUTTON, holds, type Pad } from "./pads";

export type PadButton =
  | "a"
  | "b"
  | "x"
  | "y"
  | "lb"
  | "rb"
  | "lt"
  | "rt"
  | "view"
  | "menu"
  | "leftStick"
  | "rightStick"
  | "up"
  | "down"
  | "left"
  | "right";

export interface Stick {
  x: number;
  y: number;
}

export interface Hands {
  /** A button went down; `again`: it is held, and fires over and over. */
  press: (button: PadButton, again: boolean) => void;
  release?: (button: PadButton) => void;
  /** Both sticks as they stand, at every reading; `seconds` since the one before. */
  sticks: (left: Stick, right: Stick, seconds: number) => void;
  /** A finger went this far on the touchpad (1: across all of it). Whoever wants it has the touchpad pressed as A, too. */
  slide?: (x: number, y: number) => void;
  /** A key of the keyboard; true: it was taken, and is no action. */
  key?: (event: KeyboardEvent, down: boolean) => boolean;
}

const BUTTONS = (Object.keys(BUTTON) as (keyof typeof BUTTON)[]).filter((name) => name !== "main" && name !== "touchpad");
const TRIGGER_PULL = 0.4;
const REPEAT_DELAY_MS = 420;
const REPEAT_INTERVAL_MS = 70;
/** A reading that came late (avalon was away) moves nothing far. */
const LONGEST_STEP_S = 0.05;

const taken: { hands: Hands; by: ReturnType<typeof listener> }[] = [];
/** When each button held fires again; Infinity: it was held before, and must be let go first. */
const due = new Map<PadButton, number>();
/** Where the finger was, and on which controller. */
let finger: { id: number; at: [number, number] } | null = null;
let owner: Hands | null = null;
let last = 0;

/** Takes the controller; returns the function that gives it back. Taken by whoever gets the actions. */
export function takePad(hands: Hands): () => void {
  const entry = { hands, by: listener() };
  taken.push(entry);
  return () => {
    const index = taken.indexOf(entry);
    if (index !== -1) taken.splice(index, 1);
  };
}

/** Who has the controller now. */
export function padOwner(): Hands | null {
  const by = listener();
  return taken.findLast((entry) => entry.by === by)?.hands ?? null;
}

/** From the gamepad poll, at every reading: `pads` are the ones that count (none while avalon is not in front); `first`: what is held was pressed for someone else. Returns the pad in use. */
export function readPads(pads: readonly Pad[], now: number, first: boolean): Pad | null {
  const next = padOwner();
  const held = new Set<PadButton>();
  let used: Pad | null = null;
  const left = { x: 0, y: 0 };
  const right = { x: 0, y: 0 };
  for (const pad of next ? pads : []) {
    const before = held.size;
    for (const button of BUTTONS) {
      const pulled = button === "lt" ? pad.triggers[0] : button === "rt" ? pad.triggers[1] : null;
      if (pulled === null ? holds(pad, BUTTON[button]) : pulled > TRIGGER_PULL) held.add(button);
    }
    if (next?.slide && holds(pad, BUTTON.touchpad)) held.add("a");
    const [lx, ly, rx, ry] = pad.axes;
    if (Math.hypot(lx, ly) > Math.hypot(left.x, left.y)) Object.assign(left, { x: lx, y: ly });
    if (Math.hypot(rx, ry) > Math.hypot(right.x, right.y)) Object.assign(right, { x: rx, y: ry });
    if (held.size > before || (next?.slide && pad.finger) || Math.max(Math.hypot(lx, ly), Math.hypot(rx, ry)) > 0.5) used = pad;
  }

  if (next !== owner || first) {
    // What is held was pressed for someone else.
    for (const button of due.keys()) owner?.release?.(button);
    due.clear();
    for (const button of held) due.set(button, Infinity);
    owner = next;
  }
  if (!owner) return null;
  const mine = owner;
  for (const button of [...due.keys()]) {
    if (held.has(button)) continue;
    due.delete(button);
    mine.release?.(button);
  }
  for (const button of held) {
    const at = due.get(button);
    if (at !== undefined && now < at) continue;
    due.set(button, now + (at === undefined ? REPEAT_DELAY_MS : REPEAT_INTERVAL_MS));
    mine.press(button, at !== undefined);
  }
  const touched = pads.find((pad) => pad.finger);
  if (mine.slide && finger && touched?.finger && touched.id === finger.id) {
    const [x, y] = [touched.finger[0] - finger.at[0], touched.finger[1] - finger.at[1]];
    if (x || y) mine.slide(x, y);
  }
  finger = touched?.finger ? { id: touched.id, at: touched.finger } : null;
  mine.sticks(left, right, Math.min((now - last) / 1000, LONGEST_STEP_S));
  last = now;
  return used;
}
