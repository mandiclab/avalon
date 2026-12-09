import { startGamepad } from "./gamepad";
import { startKeyboard } from "./keyboard";

export type { Action, Direction } from "./actions";
export { onAction } from "./actions";
export { input, type Device } from "./device.svelte";

/** Starts every input device; returns a function that stops them. */
export function startInput(): () => void {
  const stops = [startKeyboard(), startGamepad()];
  return () => stops.forEach((stop) => stop());
}
