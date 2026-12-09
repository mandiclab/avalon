import type { Input } from "./actions";
import { emit, isDirection } from "./actions";
import { usedDevice } from "./device.svelte";

const KEY_ACTIONS: Record<string, Input> = {
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
  Enter: "confirm",
  Escape: "back",
  Backspace: "back",
  Home: "menu",
};

export function startKeyboard(): () => void {
  const onKeyDown = (event: KeyboardEvent) => {
    const action = KEY_ACTIONS[event.key];
    if (!action) return;
    event.preventDefault();
    usedDevice("keyboard");
    // Holding a key repeats movement, but never a launch or a "back".
    if (event.repeat && !isDirection(action)) return;
    emit(action);
  };
  window.addEventListener("keydown", onKeyDown);
  return () => window.removeEventListener("keydown", onKeyDown);
}
