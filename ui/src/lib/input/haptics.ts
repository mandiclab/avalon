// Discreet vibration on the controller in hand, matching each interface sound:
// short, light touches the hands notice more than the ears. Only the pad that
// was used last vibrates, never while the keyboard is in use or avalon is not
// in front. Agreed in dogovori.md ("Zvuk").

import type { Sound } from "../audio";
import { settings } from "../settings.svelte";
import { input } from "./device.svelte";

interface Touch {
  /** Low, heavy motor, 0 to 1. */
  strong: number;
  /** High, light motor, 0 to 1. */
  weak: number;
  ms: number;
  /** Waits this long first (to land with the motion it belongs to). */
  delay?: number;
}

const TOUCHES: Partial<Record<Sound, Touch>> = {
  move: { strong: 0, weak: 0.06, ms: 16 },
  bump: { strong: 0.18, weak: 0, ms: 45 },
  confirm: { strong: 0.05, weak: 0.18, ms: 35 },
  back: { strong: 0, weak: 0.1, ms: 25 },
  menuOpen: { strong: 0.06, weak: 0.12, ms: 60 },
  menuClose: { strong: 0.04, weak: 0.1, ms: 45 },
  // When the switch's knob lands.
  toggleOn: { strong: 0.1, weak: 0.15, ms: 40, delay: 360 },
  toggleOff: { strong: 0.1, weak: 0.1, ms: 40, delay: 360 },
  add: { strong: 0.08, weak: 0.2, ms: 50 },
  remove: { strong: 0.15, weak: 0.04, ms: 50 },
  // Picking up and putting down: soft and a little longer, felt more than heard.
  pickup: { strong: 0, weak: 0.1, ms: 70 },
  drop: { strong: 0.1, weak: 0.06, ms: 70 },
  page: { strong: 0, weak: 0.08, ms: 60, delay: 60 },
  launch: { strong: 0.22, weak: 0.18, ms: 220 },
  // With the startup bells.
  startup: { strong: 0.1, weak: 0.1, ms: 300, delay: 1300 },
  shutdown: { strong: 0.12, weak: 0.05, ms: 250 },
};

let lastPad: number | null = null;

/** The pad that sent the latest press (see gamepad.ts). */
export function usedPad(index: number): void {
  lastPad = index;
}

/** Vibrates the pad in hand for `sound`, if it has a touch. */
export function touch(sound: Sound): void {
  const feel = TOUCHES[sound];
  if (!feel || !settings.vibration || lastPad === null || input.device === "keyboard" || !document.hasFocus()) return;
  const pad = navigator.getGamepads()[lastPad];
  pad?.vibrationActuator
    ?.playEffect("dual-rumble", {
      startDelay: feel.delay ?? 0,
      duration: feel.ms,
      strongMagnitude: feel.strong,
      weakMagnitude: feel.weak,
    })
    .catch(() => {});
}
