// The whole controller, button by button, for what is not gone through in
// steps: a web page under a cursor, the on-screen keyboard. Whoever takes it
// has it while the actions are theirs, like steering (steer.ts): a menu that
// opens over it is gone through as ever, and it is theirs again after. Only the
// main button (Xbox, PS) and View stay avalon's: they open its menus.

import { listener } from "./actions";
import { BUTTON, holds, type Pad, type Touch } from "./pads";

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

export interface Fingers {
  /** It was pressed after a sleep: that press does nothing else but show where it is. */
  wake?: () => void;
  /** A finger went this far (1: across all of it), for what is taken along by it... */
  slide?: (x: number, y: number) => void;
  /** ...and takes a cursor this far: slowly less, quickly further... */
  point?: (x: number, y: number) => void;
  /** ...two did, and what is under them goes with them... */
  scroll: (x: number, y: number) => void;
  /** ...and one only touched it. */
  tap: () => void;
}

/** The touchpad alone, for a screen that is gone through in steps besides. */
export interface Pointing extends Fingers {
  /** The pad itself went down, and came up. */
  press: () => void;
  release?: () => void;
  /** The last finger is off it. */
  lift?: () => void;
}

/** The touchpads wherever nobody has taken them: each tells whose it is, by its controller's number. */
export interface Everywhere {
  wake: (id: number) => void;
  slide: (id: number, x: number, y: number) => void;
  point: (id: number, x: number, y: number) => void;
  scroll: (id: number, x: number, y: number) => void;
  tap: (id: number) => void;
  press: (id: number) => void;
  release: (id: number) => void;
  /** Someone else has them now. */
  leave: () => void;
}

export interface Hands {
  /** A button went down; `again`: it is held, and fires over and over. */
  press: (button: PadButton, again: boolean) => void;
  release?: (button: PadButton) => void;
  /** Both sticks as they stand, at every reading; `seconds` since the one before. */
  sticks: (left: Stick, right: Stick, seconds: number) => void;
  /** The touchpad, for whoever has a cursor. Pressed down it is A, too. */
  touch?: Fingers;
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
/** How the touchpads stood at the reading before, by their controllers. */
let touches = new Map<number, Touch>();
let owner: Hands | null = null;
let last = 0;

const pointing: { hands: Pointing; by: ReturnType<typeof listener> }[] = [];
/** Whose the touchpad was, and whether it was held down and touched. */
let pointer: Pointing | null = null;
let pushed = false;
let fingered = false;

let everywhere: Everywhere | null = null;
/** Who had the actions when the touchpads were last read for `everywhere`; null: they were not. */
let under: { by: ReturnType<typeof listener> } | null = null;
/** The pads held down; false: pressed for someone else. */
const pressed = new Map<number, boolean>();

/** Sets who answers the touchpads nobody takes; returns the function that ends it. */
export function answerTouch(hands: Everywhere): () => void {
  everywhere = hands;
  under = null;
  return () => {
    if (everywhere === hands) everywhere = null;
  };
}

function put<T>(list: T[], entry: T): () => void {
  list.push(entry);
  return () => {
    const index = list.indexOf(entry);
    if (index !== -1) list.splice(index, 1);
  };
}

/** Takes the controller; returns the function that gives it back. Taken by whoever gets the actions. */
export const takePad = (hands: Hands): (() => void) => put(taken, { hands, by: listener() });

/** Takes only the touchpad, in the same way: the buttons are actions as ever. */
export const takeTouch = (hands: Pointing): (() => void) => put(pointing, { hands, by: listener() });

/** Who has the controller now. */
export function padOwner(): Hands | null {
  const by = listener();
  return taken.findLast((entry) => entry.by === by)?.hands ?? null;
}

interface Done {
  id: number;
  now: Touch;
  was: Touch;
}

/** What was done on the touchpads since the reading before. */
function readTouches(pads: readonly Pad[], first: boolean): Done[] {
  const before = touches;
  touches = new Map(pads.map((pad) => [pad.id, pad.touch]));
  return first ? [] : pads.flatMap(({ id, touch: now }) => ((was) => (was ? [{ id, now, was }] : []))(before.get(id)));
}

function move(fingers: Fingers, done: Done[]): void {
  for (const { now, was } of done) {
    // By a press; where it never sleeps nobody has touched it yet.
    if (now.awake && !was.awake && now.on) fingers.wake?.();
    const slid = [now.slid[0] - was.slid[0], now.slid[1] - was.slid[1]] as const;
    const moved = [now.moved[0] - was.moved[0], now.moved[1] - was.moved[1]] as const;
    const scrolled = [now.scrolled[0] - was.scrolled[0], now.scrolled[1] - was.scrolled[1]] as const;
    if (slid[0] || slid[1]) fingers.slide?.(...slid);
    if (moved[0] || moved[1]) fingers.point?.(...moved);
    if (scrolled[0] || scrolled[1]) fingers.scroll(...scrolled);
  }
}

function tap(fingers: Fingers, done: Done[]): void {
  for (const { now, was } of done) if (now.taps !== was.taps) fingers.tap();
}

/** For who has the touchpad alone. Returns the pad whose it is, if it is in use. */
function readPointing(pads: readonly Pad[], done: Done[], first: boolean): Pad | null {
  const by = listener();
  const next = pointing.findLast((entry) => entry.by === by)?.hands ?? null;
  const down = pads.some((pad) => holds(pad, BUTTON.touchpad));
  const on = pads.some((pad) => pad.touch.on);
  if (next !== pointer || first) {
    // What is held was pressed for someone else.
    if (pushed) pointer?.release?.();
    if (fingered) pointer?.lift?.();
    pointer = next;
    pushed = down;
    fingered = on;
    return null;
  }
  if (!pointer) return null;
  move(pointer, done);
  if (down !== pushed) {
    pushed = down;
    if (down) pointer.press();
    else pointer.release?.();
  }
  tap(pointer, done);
  if (fingered && !on) pointer.lift?.();
  fingered = on;
  return pads.find((pad) => pad.touch.on || holds(pad, BUTTON.touchpad)) ?? null;
}

/** For whoever answers them where nobody has taken them, each on its own. Returns the pad in use. */
function readEverywhere(pads: readonly Pad[], done: Done[], first: boolean): Pad | null {
  const hands = everywhere;
  if (!hands) return null;
  const by = listener();
  if (pointing.some((entry) => entry.by === by) || padOwner()?.touch) {
    if (under) hands.leave();
    under = null;
    return null;
  }
  const anew = first || under?.by !== by;
  under = { by };
  for (const [id, mine] of pressed) {
    if (!anew && pads.some((pad) => pad.id === id && holds(pad, BUTTON.touchpad))) continue;
    if (mine) hands.release(id);
    pressed.delete(id);
  }
  if (first) {
    for (const pad of pads) if (holds(pad, BUTTON.touchpad)) pressed.set(pad.id, false);
    return null;
  }
  // Something opened: what is held was pressed for what is under it.
  if (anew) for (const pad of pads) if (holds(pad, BUTTON.touchpad) && done.length > 0) pressed.set(pad.id, false);
  for (const one of done) {
    const { id } = one;
    move({ wake: () => hands.wake(id), slide: (x, y) => hands.slide(id, x, y), point: (x, y) => hands.point(id, x, y), scroll: (x, y) => hands.scroll(id, x, y), tap: () => {} }, [one]);
    const pad = pads.find((pad) => pad.id === id)!;
    if (holds(pad, BUTTON.touchpad) && !pressed.has(id)) {
      pressed.set(id, true);
      hands.press(id);
    }
    if (one.now.taps !== one.was.taps) hands.tap(id);
  }
  return pads.find((pad) => pad.touch.on || holds(pad, BUTTON.touchpad)) ?? null;
}

/** From the gamepad poll, at every reading: `pads` are the ones that count (none while avalon is not in front); `first`: what is held was pressed for someone else. Returns the pad in use. */
export function readPads(pads: readonly Pad[], now: number, first: boolean): Pad | null {
  const next = padOwner();
  const held = new Set<PadButton>();
  let used: Pad | null = null;
  const left = { x: 0, y: 0 };
  const right = { x: 0, y: 0 };
  const done = readTouches(pads, first);
  const pointed = readPointing(pads, done, first) ?? readEverywhere(pads, done, first);
  for (const pad of next ? pads : []) {
    const already = held.size;
    for (const button of BUTTONS) {
      const pulled = button === "lt" ? pad.triggers[0] : button === "rt" ? pad.triggers[1] : null;
      if (pulled === null ? holds(pad, BUTTON[button]) : pulled > TRIGGER_PULL) held.add(button);
    }
    if (next?.touch && holds(pad, BUTTON.touchpad)) held.add("a");
    const [lx, ly, rx, ry] = pad.axes;
    if (Math.hypot(lx, ly) > Math.hypot(left.x, left.y)) Object.assign(left, { x: lx, y: ly });
    if (Math.hypot(rx, ry) > Math.hypot(right.x, right.y)) Object.assign(right, { x: rx, y: ry });
    if (held.size > already || (next?.touch && pad.touch.on) || Math.max(Math.hypot(lx, ly), Math.hypot(rx, ry)) > 0.5) used = pad;
  }

  if (next !== owner || first) {
    // What is held was pressed for someone else.
    for (const button of due.keys()) owner?.release?.(button);
    due.clear();
    for (const button of held) due.set(button, Infinity);
    owner = next;
  }
  if (!owner) return pointed;
  const mine = owner;
  for (const button of [...due.keys()]) {
    if (held.has(button)) continue;
    due.delete(button);
    mine.release?.(button);
  }
  // Before what is pressed: pushing the pad down rolls the finger, and that is taken back.
  if (mine.touch) move(mine.touch, done);
  for (const button of held) {
    const at = due.get(button);
    if (at !== undefined && now < at) continue;
    due.set(button, now + (at === undefined ? REPEAT_DELAY_MS : REPEAT_INTERVAL_MS));
    mine.press(button, at !== undefined);
  }
  if (mine.touch) tap(mine.touch, done);
  mine.sticks(left, right, Math.min((now - last) / 1000, LONGEST_STEP_S));
  last = now;
  return used;
}
