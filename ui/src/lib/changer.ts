// The player's record changer: a new song, one thing flowing into the next.
// The arm lifts away and, as soon as the needle is clear, the record slides
// back into its sleeve; the next comes out of the next sleeve, and the arm is
// already on its way down to meet it, setting down just as it comes to rest
// (ms, from the new song being told). Drawn by Record.svelte; a skip's next
// song is asked to start as the needle lands.

export const LIFT_MS = 260;
/** The record starts back once the needle is clear of it. */
export const BACK_AT = 130;
export const BACK_MS = 360;
export const OUT_AT = BACK_AT + BACK_MS;
export const OUT_MS = 480;
/** The arm starts down while the record is still coming out... */
const DOWN_INTO_OUT = 0.3;
/** ...and lands a moment after it has come to rest. */
const SETTLE_MS = 80;

/** When the arm starts down and when it lands, for a record coming out at `out`. */
export function meeting(out: number): { down: number; lands: number } {
  return { down: out + OUT_MS * DOWN_INTO_OUT, lands: out + OUT_MS + SETTLE_MS };
}

/** A new song's arm, from the song being told. */
export const CHANGE = meeting(OUT_AT);
