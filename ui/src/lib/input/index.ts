import { listen } from "@tauri-apps/api/event";
import { emit } from "./actions";
import { startGamepad } from "./gamepad";
import { startKeyboard } from "./keyboard";

export type { Action, Direction } from "./actions";
export { onAction, onContinue, onMedia, onMenu, onSearch, watchActions } from "./actions";
export { input, type Device } from "./device.svelte";
export { takePad, type PadButton, type Stick } from "./pad";
export { curve, holdPage, markSteered, pulled, steer, STICK_DEAD_ZONE, takeSteering, type Steer } from "./steer";

/** Starts every input device; returns a function that stops them. */
export function startInput(): () => void {
  const stops = [startKeyboard(), startGamepad(), startGuideButton()];
  return () => stops.forEach((stop) => stop());
}

/** The Xbox button, which only the Rust side can read on Windows (src-tauri/src/system.rs). */
function startGuideButton(): () => void {
  let stopped = false;
  let unlisten: (() => void) | undefined;
  listen("guide", () => {
    if (document.hasFocus()) emit("menu");
  }).then((stop) => (stopped ? stop() : (unlisten = stop)));
  return () => {
    stopped = true;
    unlisten?.();
  };
}
