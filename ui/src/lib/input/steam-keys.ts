// While Steam runs, it turns the presses of its own controller into keys and
// clicks for whatever is in front that is not a game (its "desktop layout"),
// and avalon would hear every press twice. A key that comes with a press of
// that controller is the same press, and is let go.

import { inUse, onPadsRead, pads } from "./pads";

/** The keys Steam makes of it. Letters it never makes. */
const MADE = new Set([
  "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Enter", "Escape", "Tab", " ", "Backspace",
  "PageUp", "PageDown", "Home", "End", "Shift", "Control", "Alt",
]);
/** How long a key waits, to see whether the controller tells of the press too. */
const WAITS_MS = 40;
/** How long after the controller was let go its keys may still come. */
const LINGERS_MS = 150;

/** Keys heard, and their letting go, in the order they came. */
export function startSteamKeys(): () => void {
  let used = -Infinity;
  const passed = new WeakSet<Event>();
  /** The keys held whose press was let go of: their release is too. */
  const dropped = new Set<string>();

  const using = () => pads().some((pad) => pad.family === "steam" && inUse(pad));
  let wasUsing = false;
  const stopReading = onPadsRead(() => {
    const now = using();
    if (now || wasUsing) used = performance.now();
    wasUsing = now;
  });

  const onKey = (event: KeyboardEvent) => {
    if (passed.has(event) || !MADE.has(event.key) || !pads().some((pad) => pad.family === "steam")) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    setTimeout(() => {
      const press = event.type === "keydown";
      if (press && (using() || performance.now() - used < LINGERS_MS + WAITS_MS)) dropped.add(event.code);
      else if (press) dropped.delete(event.code);
      if (press ? dropped.has(event.code) : dropped.delete(event.code)) return;
      const again = new KeyboardEvent(event.type, {
        key: event.key, code: event.code, repeat: event.repeat, shiftKey: event.shiftKey,
        ctrlKey: event.ctrlKey, altKey: event.altKey, metaKey: event.metaKey, bubbles: true, cancelable: true,
      });
      passed.add(again);
      (event.target ?? window).dispatchEvent(again);
    }, WAITS_MS);
  };
  window.addEventListener("keydown", onKey, true);
  window.addEventListener("keyup", onKey, true);
  return () => {
    stopReading();
    window.removeEventListener("keydown", onKey, true);
    window.removeEventListener("keyup", onKey, true);
  };
}
