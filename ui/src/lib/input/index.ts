import { listen } from "@tauri-apps/api/event";
import { emit } from "./actions";
import { startGamepad } from "./gamepad";
import { startKeyboard } from "./keyboard";

export type { Action, Direction } from "./actions";
export { onAction, onMenu } from "./actions";
export { input, type Device } from "./device.svelte";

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
