import type { Input } from "./actions";
import { act, seePads } from "../cursors.svelte";
import { buttoned } from "../pointer.svelte";
import { stage } from "../stage.svelte";
import { emit, isDirection, pressed, released } from "./actions";
import { padDevice, usedDevice } from "./device.svelte";
import { usedPad } from "./haptics";
import { touch } from "./idle";
import { padOwner, readPads } from "./pad";
import { BUTTON, follow, holds, inUse, onPads, pads, type Pad } from "./pads";
import { holdingPage, padCross, padPull, padSteer, steered, steering, steeringNear } from "./steer";

const BUTTON_ACTIONS: ReadonlyArray<[number, Input]> = [
  [BUTTON.a, "confirm"],
  [BUTTON.b, "back"],
  [BUTTON.x, "pause"],
  [BUTTON.y, "continue"],
  [BUTTON.lb, "previous"],
  [BUTTON.rb, "next"],
  [BUTTON.view, "media"], // View (Xbox) / Create (PlayStation)
  [BUTTON.menu, "options"], // Menu (Xbox) / Options (PlayStation): three lines
  [BUTTON.up, "up"], // D-pad
  [BUTTON.down, "down"],
  [BUTTON.left, "left"],
  [BUTTON.right, "right"],
  [BUTTON.main, "menu"], // Xbox / PS / Steam
];
/** The right trigger grabs once pulled past half and lets go once nearly
    released, so a resting finger never drops what it carries. */
const GRAB_PULL = 0.5;
const GRAB_LET_GO = 0.25;

const STICK_THRESHOLD = 0.5;
const REPEAT_DELAY_MS = 400;
const REPEAT_INTERVAL_MS = 110;

/** A change is answered as it is told of. What goes on while something is held
    (repeating, moving) is looked at this often: oftener than any screen draws.
    By a timer, not with the frames: asking for a frame has the whole page gone
    through again for each, 165 times a second on a fast screen. */
const POLL_MS = 6;
/** With nothing held there is only this to look at: whether avalon is in front. */
const REST_POLL_MS = 250;
/** What was moved comes to rest by itself (the keyboard's thumbs): it is followed this much longer. */
const COMES_TO_REST_MS = 600;

/** Follows the controllers and emits actions on press, with repeat for held directions.
    Each is followed on its own: they may have cursors of their own (cursors.svelte.ts). */
export function startGamepad(): () => void {
  // What each holds -> the time it fires next. Infinity = held, but never fires again.
  const holding = new Map<number, Map<Input, number>>();
  // Whose grab reached avalon: letting go of the trigger drops it.
  let grabbed: number | null = null;
  let wasSteering = false;
  /** When something was last held or pushed. */
  let lastUsed = -Infinity;

  let timer = 0;
  let every = 0;
  const pollEvery = (ms: number) => {
    if (ms === every) return;
    every = ms;
    clearInterval(timer);
    timer = window.setInterval(look, ms);
  };

  /** `began`: the first that is heard since avalon is in front. */
  const look = (began = false) => {
    const now = performance.now();
    // While a game (or anything else) has focus, presses are not for us. Anything
    // still held when we regain focus must be released first, so the button that
    // quit a game can never launch it again.
    // A game that is starting has the focus before it is seen; B still stops waiting.
    // The keyboard over a game writes into it, so the game keeps the focus.
    const active = document.hasFocus() || ((stage.starting !== null || stage.unfocused === true) && !document.hidden);
    follow(active);
    // The press that woke avalon was for nothing else.
    const used = pads().some(inUse);
    const first = (used && touch()) || began;
    seePads(pads(), now);
    const steered = steering();
    if (steered || holdingPage()) readSteer();
    const held = new Map(pads().map((pad) => [pad.id, heldInputs(pad)]));
    // The same when steering ends: the stick still tilted does not step on.
    const stoppedSteering = wasSteering && !steered;
    wasSteering = steered;

    // Someone has the whole controller: no button of it is an action but those of avalon's own menus.
    const owned = padOwner() !== null;
    const inHand = readPads(pads(), now, first);
    if (inHand) {
      usedDevice(padDevice(inHand));
      usedPad(inHand.id);
    }

    const freed = new Set<Input>();
    for (const [id, actions] of held) {
      const nextFire = holding.get(id) ?? new Map<Input, number>();
      holding.set(id, nextFire);
      for (const action of actions) {
        const due = nextFire.get(action);
        if (first || (owned && action !== "menu" && action !== "media") || (stoppedSteering && due === undefined && isDirection(action))) {
          nextFire.set(action, Infinity);
        } else if (due === undefined) {
          if (action === "grab") {
            if (grabbed !== null) continue;
            grabbed = grabbing = id;
          }
          buttoned(id, action);
          pressed(action);
          act(id, action);
          // While steering a held direction never repeats: one press is one step.
          nextFire.set(action, isDirection(action) && !steering() ? now + REPEAT_DELAY_MS : Infinity);
        } else if (steering() && isDirection(action)) {
          nextFire.set(action, Infinity);
        } else if (now >= due) {
          act(id, action);
          nextFire.set(action, now + REPEAT_INTERVAL_MS);
        }
      }
      for (const action of nextFire.keys()) {
        if (actions.has(action)) continue;
        nextFire.delete(action);
        freed.add(action);
      }
    }
    for (const [id, actions] of holding) {
      if (held.has(id)) continue;
      holding.delete(id);
      for (const action of actions.keys()) freed.add(action);
    }
    // Another may still hold the same.
    for (const action of freed) if (![...holding.values()].some((actions) => actions.has(action))) released(action);
    if (grabbed !== null && !held.get(grabbed)?.has("grab")) {
      grabbed = grabbing = null;
      emit("drop");
    }
    if (used) lastUsed = now;
    pollEvery(now - lastUsed < COMES_TO_REST_MS ? POLL_MS : REST_POLL_MS);
  };

  const onFront = () => look();
  // Hidden, it was followed no longer, and may not have heard of it.
  const onVisible = () => {
    if (!document.hidden) follow(document.hasFocus() || stage.unfocused === true, true);
    look();
  };
  const stopPads = onPads(look);
  look();
  window.addEventListener("focus", onFront);
  window.addEventListener("blur", onFront);
  document.addEventListener("visibilitychange", onVisible);
  return () => {
    clearInterval(timer);
    stopPads();
    window.removeEventListener("focus", onFront);
    window.removeEventListener("blur", onFront);
    document.removeEventListener("visibilitychange", onVisible);
  };
}

// Whose trigger is holding something (it lets go at a lighter pull).
let grabbing: number | null = null;

/** The actions one of them holds down. */
function heldInputs(pad: Pad): Set<Input> {
  const held = new Set<Input>();
  const steers = steering();
  const onPage = holdingPage();
  // Until something is steered, up and down on the D-pad are still actions.
  const freeDpad = steers && !steeringNear() && !steered();
  for (const [index, action] of BUTTON_ACTIONS) {
    // While steering, the D-pad is no action (but those up and down).
    if (steers && isDirection(action) && !(freeDpad && (action === "up" || action === "down"))) continue;
    if (holds(pad, index)) held.add(action);
  }
  // While steering, and on a page that is held, the triggers zoom instead.
  if (!steers && !onPage && pad.triggers[1] > (grabbing === pad.id ? GRAB_LET_GO : GRAB_PULL)) held.add("grab");
  if (!steers) {
    const [stickX, stickY] = pad.axes;
    if (stickX <= -STICK_THRESHOLD) held.add(onPage ? "right" : "left");
    if (stickX >= STICK_THRESHOLD) held.add(onPage ? "left" : "right");
    if (stickY <= -STICK_THRESHOLD) held.add("up");
    if (stickY >= STICK_THRESHOLD) held.add("down");
  }
  if (held.size > 0) use(pad);
  return held;
}

function use(pad: Pad): void {
  usedDevice(padDevice(pad));
  usedPad(pad.id);
}

/** What is steered, or held as a page, goes by all of them together. */
function readSteer(): void {
  const steers = steering();
  const near = steeringNear();
  const onPage = holdingPage();
  let [x, y, left, right, turnX, turnY] = [0, 0, 0, 0, 0, 0];
  const cross = { x: 0, y: 0 };
  for (const pad of pads()) {
    const [leftTrigger, rightTrigger] = pad.triggers;
    const [stickX, stickY, rightX, rightY] = pad.axes;
    left = Math.max(left, leftTrigger);
    right = Math.max(right, rightTrigger);
    let moved = Math.max(leftTrigger, rightTrigger) > STICK_THRESHOLD;
    if (steers) {
      // The pad tilted or pulled furthest steers.
      const pressed = (index: number) => (near && holds(pad, index) ? 1 : 0);
      const crossX = pressed(BUTTON.right) - pressed(BUTTON.left);
      const crossY = pressed(BUTTON.down) - pressed(BUTTON.up);
      if (crossX || crossY) Object.assign(cross, { x: crossX, y: crossY });
      const tilt = Math.hypot(stickX, stickY);
      if (tilt > Math.hypot(x, y)) [x, y] = [stickX, stickY];
      if (Math.hypot(rightX, rightY) > Math.hypot(turnX, turnY)) [turnX, turnY] = [rightX, rightY];
      moved ||= Math.max(tilt, Math.hypot(rightX, rightY), Math.hypot(crossX, crossY)) > STICK_THRESHOLD;
    }
    if (moved) use(pad);
  }
  if (steers) {
    padSteer(x, y, left, right, turnX, turnY);
    padCross(cross.x, cross.y);
  }
  if (onPage) padPull(left, right);
}
