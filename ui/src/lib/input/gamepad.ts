import type { Input } from "./actions";
import { emit, isDirection } from "./actions";
import { padFamily, usedDevice } from "./device.svelte";

// Button indices of the W3C "standard" gamepad layout (Xbox naming).
const BUTTON_ACTIONS: ReadonlyArray<[number, Input]> = [
  [0, "confirm"], // A
  [1, "back"], // B
  [12, "up"], // D-pad
  [13, "down"],
  [14, "left"],
  [15, "right"],
  [16, "menu"], // Xbox / PS / Home button (the Xbox one on Windows comes from Rust, see index.ts)
];

const STICK_THRESHOLD = 0.5;
const REPEAT_DELAY_MS = 400;
const REPEAT_INTERVAL_MS = 110;

/** Polls connected gamepads every frame and emits actions on press, with repeat for held directions. */
export function startGamepad(): () => void {
  // Held actions -> time they fire next. Infinity = held, but never fires again.
  const nextFire = new Map<Input, number>();
  let frame = 0;

  const poll = (now: number) => {
    const held = heldInputs();
    // While a game (or anything else) has focus, presses are not for us. Anything
    // still held when we regain focus must be released first, so the button that
    // quit a game can never launch it again.
    const active = document.hasFocus();

    for (const action of held) {
      const due = nextFire.get(action);
      if (!active) {
        nextFire.set(action, Infinity);
      } else if (due === undefined) {
        emit(action);
        nextFire.set(action, isDirection(action) ? now + REPEAT_DELAY_MS : Infinity);
      } else if (now >= due) {
        emit(action);
        nextFire.set(action, now + REPEAT_INTERVAL_MS);
      }
    }
    for (const action of nextFire.keys()) {
      if (!held.has(action)) nextFire.delete(action);
    }
    frame = requestAnimationFrame(poll);
  };

  frame = requestAnimationFrame(poll);
  return () => cancelAnimationFrame(frame);
}

function heldInputs(): Set<Input> {
  const held = new Set<Input>();
  for (const pad of navigator.getGamepads()) {
    if (!pad) continue;
    const before = held.size;
    for (const [index, action] of BUTTON_ACTIONS) {
      if (pad.buttons[index]?.pressed) held.add(action);
    }
    const [x = 0, y = 0] = pad.axes;
    if (x <= -STICK_THRESHOLD) held.add("left");
    if (x >= STICK_THRESHOLD) held.add("right");
    if (y <= -STICK_THRESHOLD) held.add("up");
    if (y >= STICK_THRESHOLD) held.add("down");
    if (held.size > before) usedDevice(padFamily(pad));
  }
  return held;
}
