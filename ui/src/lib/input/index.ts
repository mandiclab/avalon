import { startGamepad } from "./gamepad";
import { startIdle } from "./idle";
import { startKeyboard } from "./keyboard";
import { startSteamKeys } from "./steam-keys";

export type { Action, Direction } from "./actions";
export { isDirection, onAction, onContinue, onMedia, onMenu, onSearch, watchActions } from "./actions";
export { input, type Device } from "./device.svelte";
export { takeFlick, type Way } from "./flick";
export { idleFor, sleepUntilTouched, touch } from "./idle";
export { answerTouch, takePad, takeTouch, type Hands, type PadButton, type Pointing, type Stick } from "./pad";
export { dressPads, padBatteries, type Charge } from "./pads";
export { curve, dragged, holdPage, markSteered, pulled, steer, STICK_DEAD_ZONE, takeSteering, touchSteer, type Steer } from "./steer";

/** Starts every input device; returns a function that stops them. */
export function startInput(): () => void {
  const stops = [startIdle(), startSteamKeys(), startKeyboard(), startGamepad()];
  return () => stops.forEach((stop) => stop());
}
