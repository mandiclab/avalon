// The player's record changer: a new song, one thing after another, the arm
// lifts away, the record goes back into its sleeve, the next comes out of the
// next sleeve, and only then, after a breath, the arm sets down (ms). Drawn by
// Record.svelte; a skip's next song is asked to start as the needle lands.

export const LIFT_MS = 450;
export const BACK_MS = 600;
export const OUT_MS = 750;
export const BREATH_MS = 150;
export const SET_MS = 950;
/** When the arm starts down and when it lands, from the new song being told. */
export const CHANGE = {
  down: LIFT_MS + BACK_MS + OUT_MS + BREATH_MS,
  lands: LIFT_MS + BACK_MS + OUT_MS + BREATH_MS + SET_MS,
};
