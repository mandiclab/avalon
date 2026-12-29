// When the player last did anything: a button, a stick, a key. While nothing
// was done for long, avalon shows its quiet screen (lib/quiet.svelte.ts), and
// the press that ends it does nothing else.

let last = performance.now();
let asleep: (() => void) | null = null;
/** The press that put it to sleep is still held. */
let held = false;
/** A controller says it is touched again and again while it is; after so long without (ms) it was let go. */
const LET_GO_MS = 150;

/** How long nothing has been touched (ms). */
export const idleFor = () => performance.now() - last;

/** Something was touched, or avalon has just come back to the front. True: it only woke avalon. */
export function touch(): boolean {
  const since = idleFor();
  last = performance.now();
  if (!asleep) return false;
  if (held && since < LET_GO_MS) return true;
  held = false;
  const wake = asleep;
  asleep = null;
  wake();
  return true;
}

/** From now on the first press only calls `wake`; one that is held already does not count. Returns the function that ends that. */
export function sleepUntilTouched(wake: () => void): () => void {
  asleep = wake;
  held = idleFor() < LET_GO_MS;
  return () => {
    if (asleep === wake) asleep = null;
  };
}

/** Hears the keyboard before anyone else does. */
export function startIdle(): () => void {
  /** The key that woke avalon counts for nothing until it is let go. */
  let woke: string | null = null;
  const onKeyDown = (event: KeyboardEvent) => {
    // Held on, a key is no new press.
    if (event.repeat ? asleep : touch()) woke = event.code;
    if (woke !== event.code) return;
    event.preventDefault();
    event.stopImmediatePropagation();
  };
  const onKeyUp = (event: KeyboardEvent) => {
    if (woke !== event.code) return;
    woke = null;
    event.stopImmediatePropagation();
  };
  const onPress = () => void touch();
  window.addEventListener("keydown", onKeyDown, true);
  window.addEventListener("keyup", onKeyUp, true);
  window.addEventListener("pointerdown", onPress, true);
  return () => {
    window.removeEventListener("keydown", onKeyDown, true);
    window.removeEventListener("keyup", onKeyUp, true);
    window.removeEventListener("pointerdown", onPress, true);
  };
}
