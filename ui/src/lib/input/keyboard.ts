import type { Input } from "./actions";
import { emit, isDirection } from "./actions";
import { usedDevice } from "./device.svelte";
import { flick } from "./flick";
import { padOwner } from "./pad";
import { holdingPage, keySteer, releaseKeys, steering } from "./steer";

const KEY_ACTIONS: Record<string, Input> = {
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
  Enter: "confirm",
  Escape: "back",
  Backspace: "back",
  Tab: "options",
  Home: "menu",
  m: "media",
  M: "media",
  c: "continue",
  C: "continue",
  f: "search",
  F: "search",
  " ": "pause",
  PageUp: "previous",
  PageDown: "next",
};

export function startKeyboard(): () => void {
  // Shift held carries what is in focus, like the right trigger.
  let grabbed = false;
  const letGo = () => {
    if (!grabbed) return;
    grabbed = false;
    emit("drop");
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (padOwner()?.key?.(event, true)) {
      event.preventDefault();
      usedDevice("keyboard");
      return;
    }
    // While steering, the arrows move and + / - zoom instead.
    if ((steering() || holdingPage()) && keySteer(event, true)) {
      event.preventDefault();
      usedDevice("keyboard");
      return;
    }
    if (event.key === "Shift") {
      if (event.repeat || grabbed || steering()) return;
      usedDevice("keyboard");
      grabbed = true;
      emit("grab");
      return;
    }
    if (event.key.toLowerCase() === "r" && !event.ctrlKey && !event.repeat && flick(1)) return usedDevice("keyboard");
    const action = KEY_ACTIONS[event.key];
    if (!action) return;
    event.preventDefault();
    usedDevice("keyboard");
    // Holding a key repeats movement, but never a launch or a "back".
    if (event.repeat && !isDirection(action)) return;
    emit(action);
  };
  const onKeyUp = (event: KeyboardEvent) => {
    padOwner()?.key?.(event, false);
    if (event.key === "Shift") letGo();
    else keySteer(event, false);
  };
  // Keys let go while avalon is away never come back up.
  const onBlur = () => {
    releaseKeys();
    letGo();
  };
  window.addEventListener("keydown", onKeyDown);
  window.addEventListener("keyup", onKeyUp);
  window.addEventListener("blur", onBlur);
  return () => {
    window.removeEventListener("keydown", onKeyDown);
    window.removeEventListener("keyup", onKeyUp);
    window.removeEventListener("blur", onBlur);
  };
}
