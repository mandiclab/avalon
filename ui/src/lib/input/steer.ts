// Steering: the sticks and the triggers read as values, for what is moved
// through smoothly rather than stepped through (exploring the theme's scene).
// While steering is taken, directions are not actions: the left stick (arrow
// keys) moves, the right stick turns across (Q and E) and tilts up and down
// (R and F), and the triggers (+ and -) zoom. Until something is first
// steered, up and down on the D-pad are still actions: down leads back the way
// up came in, up goes on into the scene (`markSteered`).
//
// Steering what is held "in the hands" (a trophy) turns and zooms it. The D-pad
// turns it too, and every other button stays the action it is.
//
// Steering "over a page" (a manual looked at closely) only moves: the D-pad
// moves too, a tap of it a little and held on and on, and every other button
// stays the action it is. The triggers zoom a page also while the directions
// are still actions (`holdPage`).
//
// Whoever takes the sticks has them while the actions are theirs: a menu that
// opens over it is gone through as ever.

import { listener } from "./actions";

export interface Steer {
  /** Left stick: -1 (left) to 1 (right). */
  x: number;
  /** Left stick: -1 (up) to 1 (down). */
  y: number;
  /** Right trigger minus left trigger: 1 zooms in, -1 zooms out. */
  zoom: number;
  /** Right stick across: -1 turns left, 1 turns right. */
  turn: number;
  /** Right stick up and down: 1 (up) looks from higher, -1 (down) from lower. */
  tilt: number;
}

/** Below this the stick counts as resting. */
export const STICK_DEAD_ZONE = 0.16;
const TRIGGER_DEAD_ZONE = 0.06;
/** Small tilts move finely, a full tilt moves fast. */
const STICK_CURVE = 1.7;

const ZOOM_IN = new Set(["+", "=", "PageUp"]);
const ZOOM_OUT = new Set(["-", "_", "PageDown"]);
const TURN_LEFT = new Set(["q", "Q"]);
const TURN_RIGHT = new Set(["e", "E"]);
const TILT_UP = new Set(["r", "R"]);
const TILT_DOWN = new Set(["f", "F"]);
const ARROWS = new Set(["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"]);
const STEER_KEYS = new Set([...ARROWS, ...ZOOM_IN, ...ZOOM_OUT, ...TURN_LEFT, ...TURN_RIGHT, ...TILT_UP, ...TILT_DOWN]);

/** Those that zoom a page or what is in the hands: the page keys go to the next one. */
const PAGE_KEYS = new Set(["+", "=", "-", "_"]);

/** What is steered: the theme's scene, a page looked at closely, or a thing held in the hands. */
type Steered = "scene" | "page" | "hands";

let taken: { what: Steered; by: ReturnType<typeof listener> } | null = null;
// The stick that asked for steering (up, to explore) is still tilted: it only
// steers once it has been let go.
let armed = false;
/** How far fingers on a touchpad have taken it since that was last asked for. */
const drawn = { x: 0, y: 0, turn: 0, tilt: 0 };
/** Something has been steered since steering was taken. */
let moved = false;
let onMoved: (() => void) | undefined;
/** The D-pad, where it moves what is steered: -1, 0 or 1 each way. */
const cross = { x: 0, y: 0 };
const pad: Steer = { x: 0, y: 0, zoom: 0, turn: 0, tilt: 0 };
const keys = new Set<string>();

/**
 * Takes steering; `whenMoved` is told the first time something is steered.
 * Returns the function that gives it back. Taken by whoever gets the actions.
 */
export function takeSteering(what: Steered, whenMoved?: () => void): () => void {
  taken = { what, by: listener() };
  armed = false;
  moved = false;
  onMoved = whenMoved;
  dragged();
  letGo();
  Object.assign(pad, { x: 0, y: 0, zoom: 0, turn: 0, tilt: 0 });
  padCross(0, 0);
  return () => {
    taken = null;
    onMoved = undefined;
    letGo();
    Object.assign(pad, { x: 0, y: 0, zoom: 0, turn: 0, tilt: 0 });
    padCross(0, 0);
  };
}

/** The keys held count no more, but those that zoom a page: it goes on being zoomed as it comes near. */
function letGo() {
  for (const key of keys) if (!holdingPage() || !PAGE_KEYS.has(key)) keys.delete(key);
  heldSince = null;
}

export function steering(): boolean {
  return taken !== null && taken.by === listener();
}

/** The D-pad moves what is steered too: a page, or what is in the hands. */
export function steeringNear(): boolean {
  return steering() && taken?.what !== "scene";
}

let holder: ReturnType<typeof listener>;
/** How far the triggers are pulled, the right one minus the left. */
let pull = 0;

/**
 * A page is held in the hands. The left stick drags it: pushed left, what is
 * on the right comes (the D-pad and the arrows still point where to go). The
 * triggers (+ and -) zoom it: see `pulled`. For whoever gets the actions;
 * returns the function that ends it.
 */
export function holdPage(): () => void {
  holder = listener();
  pull = 0;
  keys.clear();
  return () => {
    holder = undefined;
    pull = 0;
    keys.clear();
  };
}

export function holdingPage(): boolean {
  return holder !== undefined && holder === listener();
}

/** How the page that is held is zoomed right now: 1 fully in, -1 fully out. */
export function pulled(): number {
  return holdingPage() ? clamp(pull + count(ZOOM_IN) - count(ZOOM_OUT)) : 0;
}

/** From the gamepad poll: the raw triggers, while a page is held. */
export function padPull(left: number, right: number): void {
  pull = pullOf(left, right);
}

const pullOf = (left: number, right: number) =>
  (Math.max(right - TRIGGER_DEAD_ZONE, 0) - Math.max(left - TRIGGER_DEAD_ZONE, 0)) / (1 - TRIGGER_DEAD_ZONE);

const count = (set: Set<string>) => [...keys].filter((name) => set.has(name)).length;

// The D-pad and the arrows know no small tilt. Near by they start gently, so
// a tap is a small step, and grow to a full tilt while they are held.
const TAP = 0.4;
const FULL_AFTER_MS = 450;
let heldSince: number | null = null;

function gently(x: number, y: number): { x: number; y: number } {
  const length = Math.hypot(x, y);
  if (length === 0) {
    heldSince = null;
    return { x, y };
  }
  const now = performance.now();
  heldSince ??= now;
  const grown = Math.min((now - heldSince) / FULL_AFTER_MS, 1);
  const speed = (TAP + (1 - TAP) * grown * grown) / length;
  return { x: x * speed, y: y * speed };
}

/** Steering is taken and something has been steered since. */
export function steered(): boolean {
  return steering() && moved;
}

/** What the player is steering right now: the gamepad and the keyboard together. */
export function steer(): Steer {
  if (!steering()) return { x: 0, y: 0, zoom: 0, turn: 0, tilt: 0 };
  const key = (name: string) => (keys.has(name) ? 1 : 0);
  let x = clamp(cross.x + key("ArrowRight") - key("ArrowLeft"));
  let y = clamp(cross.y + key("ArrowDown") - key("ArrowUp"));
  if (steeringNear()) ({ x, y } = gently(x, y));
  return {
    x: clamp(pad.x + x),
    y: clamp(pad.y + y),
    zoom: clamp(pad.zoom + count(ZOOM_IN) - count(ZOOM_OUT)),
    turn: clamp(pad.turn + count(TURN_RIGHT) - count(TURN_LEFT)),
    tilt: clamp(pad.tilt + count(TILT_UP) - count(TILT_DOWN)),
  };
}

/** From a touchpad: one finger takes what is steered along (`x`, `y`), two turn and tilt it; in screen heights. */
export function touchSteer(by: Partial<typeof drawn>): void {
  if (!steering()) return;
  for (const way of Object.keys(by) as (keyof typeof drawn)[]) drawn[way] += by[way]!;
  markSteered();
}

/** How far fingers have taken it since this was last asked. */
export function dragged(): typeof drawn {
  const by = { ...drawn };
  Object.assign(drawn, { x: 0, y: 0, turn: 0, tilt: 0 });
  return by;
}

/** From the gamepad poll: the raw sticks and triggers. Returns whether they are in use. */
export function padSteer(stickX: number, stickY: number, left: number, right: number, turnX: number, turnY: number): boolean {
  const lean = Math.hypot(stickX, stickY);
  if (lean < STICK_DEAD_ZONE) armed = true;
  const scale = armed && lean >= STICK_DEAD_ZONE ? curve(lean) / lean : 0;
  const zoom = pullOf(left, right);
  // The right stick: across turns, up and down tilts, each on its own.
  const axis = (value: number) => (Math.abs(value) >= STICK_DEAD_ZONE ? Math.sign(value) * curve(Math.abs(value)) : 0);
  const turn = axis(turnX);
  const tilt = -axis(turnY);
  Object.assign(pad, { x: stickX * scale, y: stickY * scale, zoom, turn, tilt });
  const using = scale > 0 || zoom !== 0 || turn !== 0 || tilt !== 0;
  if (using) markSteered();
  return using;
}

/** From the gamepad poll: the D-pad, where it moves what is steered. */
export function padCross(x: number, y: number): void {
  Object.assign(cross, { x, y });
}

/**
 * From the keyboard: a key going down or up. Returns whether the key steers
 * (it is then not an action). Keys already held when steering was taken only
 * steer once pressed again.
 */
export function keySteer(event: KeyboardEvent, down: boolean): boolean {
  const page = holdingPage();
  const steers = page
    ? PAGE_KEYS.has(event.key) || (steering() && ARROWS.has(event.key))
    : STEER_KEYS.has(event.key) && !(taken?.what === "hands" && event.key.startsWith("Page"));
  if (!steers) {
    // One let go after what it moved has ended.
    if (!down) keys.delete(event.key);
    return false;
  }
  // Before anything is steered, the down arrow leads back.
  if (down && !moved && taken?.what === "scene" && event.key === "ArrowDown") return false;
  if (!down) keys.delete(event.key);
  else if (!event.repeat) {
    keys.add(event.key);
    markSteered();
  }
  return true;
}

/** Everything let go at once (the window lost focus, so key releases are missed). */
export function releaseKeys(): void {
  keys.clear();
}

/** Counts as steered from now on (as if the scene had been moved). */
export function markSteered(): void {
  if (moved) return;
  moved = true;
  onMoved?.();
}

/** A tilt past the dead zone, from 0 to 1: small tilts fine, a full tilt fast. */
export function curve(tilt: number): number {
  return Math.min((tilt - STICK_DEAD_ZONE) / (1 - STICK_DEAD_ZONE), 1) ** STICK_CURVE;
}

const clamp = (value: number) => Math.max(-1, Math.min(1, value));
