import type { Input } from "./actions";
import { stage } from "../stage.svelte";
import { emit, isDirection } from "./actions";
import { padFamily, usedDevice } from "./device.svelte";
import { usedPad } from "./haptics";
import { padOwner, readPads } from "./pad";
import { holdingPage, padCross, padPull, padSteer, steered, steering, steeringPage } from "./steer";

// Button indices of the W3C "standard" gamepad layout (Xbox naming).
const BUTTON_ACTIONS: ReadonlyArray<[number, Input]> = [
  [0, "confirm"], // A
  [1, "back"], // B
  [2, "pause"], // X
  [3, "continue"], // Y
  [4, "previous"], // LB
  [5, "next"], // RB
  [8, "media"], // View (Xbox) / Create (PlayStation)
  [9, "options"], // Menu (Xbox) / Options (PlayStation): three lines
  [12, "up"], // D-pad
  [13, "down"],
  [14, "left"],
  [15, "right"],
  [16, "menu"], // Xbox / PS / Home button (the Xbox one on Windows comes from Rust, see index.ts)
];
const LEFT_TRIGGER = 6;
const RIGHT_TRIGGER = 7;
/** The right trigger grabs once pulled past half and lets go once nearly
    released, so a resting finger never drops what it carries. */
const GRAB_PULL = 0.5;
const GRAB_LET_GO = 0.25;
/** The right stick's axes. */
const RIGHT_STICK_X = 2;
const RIGHT_STICK_Y = 3;
const [DPAD_UP, DPAD_DOWN, DPAD_LEFT, DPAD_RIGHT] = [12, 13, 14, 15];

const STICK_THRESHOLD = 0.5;
const REPEAT_DELAY_MS = 400;
const REPEAT_INTERVAL_MS = 110;

/** How often the pads are read: oftener than any screen draws. By a timer, not
    with the frames: asking for a frame has the whole page gone through again
    for each, 165 times a second on a fast screen, also when nothing moves. */
const POLL_MS = 6;
/** With no pad, or with something else in front, this is often enough: a pad that comes, and avalon coming back, are
    told of at once. */
const REST_POLL_MS = 250;

/** Polls connected gamepads and emits actions on press, with repeat for held directions. */
export function startGamepad(): () => void {
  // Held actions -> time they fire next. Infinity = held, but never fires again.
  const nextFire = new Map<Input, number>();
  // A grab that reached avalon: letting go of the trigger drops it.
  let grabbed = false;
  let wasSteering = false;
  let wasActive = true;

  let timer = 0;
  let every = 0;
  const pollEvery = (ms: number) => {
    if (ms === every) return;
    every = ms;
    clearInterval(timer);
    timer = window.setInterval(poll, ms);
  };

  const poll = () => {
    const now = performance.now();
    const held = heldInputs();
    // While a game (or anything else) has focus, presses are not for us. Anything
    // still held when we regain focus must be released first, so the button that
    // quit a game can never launch it again.
    // A game that is starting has the focus before it is seen; B still stops waiting.
    const active = document.hasFocus() || (stage.starting !== null && !document.hidden);
    // The same when steering ends: the stick still tilted does not step on.
    const stoppedSteering = wasSteering && !steering();
    wasSteering = steering();

    // Someone has the whole controller: no button of it is an action but the main one.
    const owned = padOwner() !== null;
    const inHand = readPads(active ? pads() : [], now);
    if (inHand) {
      usedDevice(padFamily(inHand));
      usedPad(inHand.index);
    }

    const usable = active && wasActive;
    wasActive = active;

    for (const action of held) {
      const due = nextFire.get(action);
      if (!usable || (owned && action !== "menu") || (stoppedSteering && due === undefined && isDirection(action))) {
        nextFire.set(action, Infinity);
      } else if (due === undefined) {
        if (action === "grab") grabbed = true;
        emit(action);
        // While steering a held direction never repeats: one press is one step.
        nextFire.set(action, isDirection(action) && !steering() ? now + REPEAT_DELAY_MS : Infinity);
      } else if (steering() && isDirection(action)) {
        nextFire.set(action, Infinity);
      } else if (now >= due) {
        emit(action);
        nextFire.set(action, now + REPEAT_INTERVAL_MS);
      }
    }
    for (const action of nextFire.keys()) {
      if (!held.has(action)) nextFire.delete(action);
    }
    if (grabbed && !held.has("grab")) {
      grabbed = false;
      emit("drop");
    }
    grabbing = grabbed;
    pollEvery(active && connected ? POLL_MS : REST_POLL_MS);
  };

  poll();
  window.addEventListener("focus", poll);
  window.addEventListener("gamepadconnected", poll);
  return () => {
    clearInterval(timer);
    window.removeEventListener("focus", poll);
    window.removeEventListener("gamepadconnected", poll);
  };
}

// Whether there is any pad at all.
let connected = false;

// Whether the trigger is holding something (it lets go at a lighter pull).
let grabbing = false;

const pads = () => navigator.getGamepads().filter((pad) => pad !== null);

function heldInputs(): Set<Input> {
  const held = new Set<Input>();
  const steers = steering();
  let x = 0;
  let y = 0;
  let left = 0;
  let right = 0;
  let turnX = 0;
  let turnY = 0;
  // Until something is steered, up and down on the D-pad are still actions.
  const page = steeringPage();
  const freeDpad = steers && !page && !steered();
  const holds = holdingPage();
  const cross = { x: 0, y: 0 };
  connected = false;
  for (const pad of pads()) {
    connected = true;
    const before = held.size;
    for (const [index, action] of BUTTON_ACTIONS) {
      // While steering, the D-pad is no action (but those up and down).
      if (steers && isDirection(action) && !(freeDpad && (action === "up" || action === "down"))) continue;
      if (pad.buttons[index]?.pressed) held.add(action);
    }
    // While steering, and on a page that is held, the triggers zoom instead.
    const leftTrigger = pad.buttons[LEFT_TRIGGER]?.value ?? 0;
    const rightTrigger = pad.buttons[RIGHT_TRIGGER]?.value ?? 0;
    if (steers || holds) {
      left = Math.max(left, leftTrigger);
      right = Math.max(right, rightTrigger);
    } else if (rightTrigger > (grabbing ? GRAB_LET_GO : GRAB_PULL)) held.add("grab");
    const [stickX = 0, stickY = 0] = pad.axes;
    let inUse = (steers || holds) && Math.max(leftTrigger, rightTrigger) > STICK_THRESHOLD;
    if (steers) {
      // The pad tilted or pulled furthest steers.
      const pressed = (index: number) => (page && pad.buttons[index]?.pressed ? 1 : 0);
      const crossX = pressed(DPAD_RIGHT) - pressed(DPAD_LEFT);
      const crossY = pressed(DPAD_DOWN) - pressed(DPAD_UP);
      if (crossX || crossY) Object.assign(cross, { x: crossX, y: crossY });
      const tilt = Math.hypot(stickX, stickY);
      const rightX = pad.axes[RIGHT_STICK_X] ?? 0;
      const rightY = pad.axes[RIGHT_STICK_Y] ?? 0;
      if (tilt > Math.hypot(x, y)) [x, y] = [stickX, stickY];
      if (Math.hypot(rightX, rightY) > Math.hypot(turnX, turnY)) [turnX, turnY] = [rightX, rightY];
      inUse ||= Math.max(tilt, Math.hypot(rightX, rightY), Math.hypot(crossX, crossY)) > STICK_THRESHOLD;
    } else {
      if (stickX <= -STICK_THRESHOLD) held.add(holds ? "right" : "left");
      if (stickX >= STICK_THRESHOLD) held.add(holds ? "left" : "right");
      if (stickY <= -STICK_THRESHOLD) held.add("up");
      if (stickY >= STICK_THRESHOLD) held.add("down");
    }
    if (held.size > before || inUse) {
      usedDevice(padFamily(pad));
      usedPad(pad.index);
    }
  }
  if (steers) {
    padSteer(x, y, left, right, turnX, turnY);
    padCross(cross.x, cross.y);
  }
  if (holds) padPull(left, right);
  return held;
}
