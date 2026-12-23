import { startGamepad } from "./gamepad";
import { startKeyboard } from "./keyboard";

export type { Action, Direction } from "./actions";
export { onAction, onContinue, onMedia, onMenu, onSearch, watchActions } from "./actions";
export { input, type Device } from "./device.svelte";
export { takePad, type PadButton, type Stick } from "./pad";
export { curve, holdPage, markSteered, pulled, steer, STICK_DEAD_ZONE, takeSteering, type Steer } from "./steer";

/** Starts every input device; returns a function that stops them. */
export function startInput(): () => void {
  const stops = [startKeyboard(), startGamepad()];
  return () => stops.forEach((stop) => stop());
}
