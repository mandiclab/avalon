// Steering: the sticks and the triggers read as values, for what is moved
// through smoothly rather than stepped through (exploring the theme's scene).
// While steering is taken, directions are not actions: the left stick (arrow
// keys) moves, the right stick turns across (Q and E) and tilts up and down
// (R and F), and the triggers (+ and -) zoom. Until something is first
// steered, up and down on the D-pad are still actions: down leads back the way
// up came in, up goes on into the scene (`markSteered`).
//
// Steering "over a page" (a manual looked at closely) only moves: the D-pad
// moves too, and every other button stays the action it is.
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

/** What is steered: the theme's scene, or a page looked at closely. */
type Steered = "scene" | "page";

let taken: { what: Steered; by: ReturnType<typeof listener> } | null = null;
// The stick that asked for steering (up, to explore) is still tilted: it only
// steers once it has been let go.
let armed = false;
/** Something has been steered since steering was taken. */
let moved = false;
let onMoved: (() => void) | undefined;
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
  keys.clear();
  Object.assign(pad, { x: 0, y: 0, zoom: 0, turn: 0, tilt: 0 });
  return () => {
    taken = null;
    onMoved = undefined;
    keys.clear();
    Object.assign(pad, { x: 0, y: 0, zoom: 0, turn: 0, tilt: 0 });
  };
}

export function steering(): boolean {
  return taken !== null && taken.by === listener();
}

/** Only a page is moved: no turning, no zooming. */
export function steeringPage(): boolean {
  return steering() && taken?.what === "page";
}

let dragging: ReturnType<typeof listener>;

/**
 * The left stick takes what is on the screen by the hand: pushed left, what is
 * on the right comes (the D-pad and the arrows still point where to go). For
 * whoever gets the actions; returns the function that ends it.
 */
export function dragWithStick(): () => void {
  dragging = listener();
  return () => (dragging = undefined);
}

export function stickDrags(): boolean {
  return dragging !== undefined && dragging === listener();
}

/** Steering is taken and something has been steered since. */
export function steered(): boolean {
  return steering() && moved;
}

/** What the player is steering right now: the gamepad and the keyboard together. */
export function steer(): Steer {
  if (!steering()) return { x: 0, y: 0, zoom: 0, turn: 0, tilt: 0 };
  const key = (name: string) => (keys.has(name) ? 1 : 0);
  const count = (set: Set<string>) => [...keys].filter((name) => set.has(name)).length;
  return {
    x: clamp(pad.x + key("ArrowRight") - key("ArrowLeft")),
    y: clamp(pad.y + key("ArrowDown") - key("ArrowUp")),
    zoom: clamp(pad.zoom + count(ZOOM_IN) - count(ZOOM_OUT)),
    turn: clamp(pad.turn + count(TURN_RIGHT) - count(TURN_LEFT)),
    tilt: clamp(pad.tilt + count(TILT_UP) - count(TILT_DOWN)),
  };
}

/** From the gamepad poll: the raw sticks and triggers. Returns whether they are in use. */
export function padSteer(stickX: number, stickY: number, left: number, right: number, turnX: number, turnY: number): boolean {
  const lean = Math.hypot(stickX, stickY);
  if (lean < STICK_DEAD_ZONE) armed = true;
  const scale = armed && lean >= STICK_DEAD_ZONE ? curve(lean) / lean : 0;
  const zoom = (Math.max(right - TRIGGER_DEAD_ZONE, 0) - Math.max(left - TRIGGER_DEAD_ZONE, 0)) / (1 - TRIGGER_DEAD_ZONE);
  // The right stick: across turns, up and down tilts, each on its own.
  const axis = (value: number) => (Math.abs(value) >= STICK_DEAD_ZONE ? Math.sign(value) * curve(Math.abs(value)) : 0);
  const turn = axis(turnX);
  const tilt = -axis(turnY);
  Object.assign(pad, { x: stickX * scale, y: stickY * scale, zoom, turn, tilt });
  const using = scale > 0 || zoom !== 0 || turn !== 0 || tilt !== 0;
  if (using) markSteered();
  return using;
}

/**
 * From the keyboard: a key going down or up. Returns whether the key steers
 * (it is then not an action). Keys already held when steering was taken only
 * steer once pressed again.
 */
export function keySteer(event: KeyboardEvent, down: boolean): boolean {
  if (!(taken?.what === "page" ? ARROWS : STEER_KEYS).has(event.key)) return false;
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
function curve(tilt: number): number {
  return Math.min((tilt - STICK_DEAD_ZONE) / (1 - STICK_DEAD_ZONE), 1) ** STICK_CURVE;
}

const clamp = (value: number) => Math.max(-1, Math.min(1, value));
