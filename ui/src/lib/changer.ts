// The player's record changer: a new song, one thing after another, the arm
// lifts away, the record goes back into its sleeve, the next comes out of the
// next sleeve, and only then, after a breath, the arm sets down (ms). Drawn by
// Record.svelte; a skip's next song is asked to start as the needle lands.

export const LIFT_MS = 300;
export const BACK_MS = 420;
export const OUT_MS = 520;
export const BREATH_MS = 80;
export const SET_MS = 600;
/** When the arm starts down and when it lands, from the new song being told. */
export const CHANGE = {
  down: LIFT_MS + BACK_MS + OUT_MS + BREATH_MS,
  lands: LIFT_MS + BACK_MS + OUT_MS + BREATH_MS + SET_MS,
};
