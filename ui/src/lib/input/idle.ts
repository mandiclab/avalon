// When the player last did anything: a button, a stick, a key. While nothing
// was done for long, avalon shows its quiet screen (lib/quiet.svelte.ts), and
// the press that ends it does nothing else.

let last = performance.now();
let asleep: (() => void) | null = null;

/** How long nothing has been touched (ms). */
export const idleFor = () => performance.now() - last;

/** Something was touched, or avalon has just come back to the front. True: it only woke avalon. */
export function touch(): boolean {
  last = performance.now();
  if (!asleep) return false;
  const wake = asleep;
  asleep = null;
  wake();
  return true;
}

/** From now on the first press only calls `wake`. Returns the function that ends that. */
export function sleepUntilTouched(wake: () => void): () => void {
  asleep = wake;
  return () => {
    if (asleep === wake) asleep = null;
  };
}

/** Hears the keyboard before anyone else does. */
export function startIdle(): () => void {
  /** The key that woke avalon counts for nothing until it is let go. */
  let woke: string | null = null;
  const onKeyDown = (event: KeyboardEvent) => {
    if (touch()) woke = event.code;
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
