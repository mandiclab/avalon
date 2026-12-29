// What the picture of the music hears when no song plays: a few low, soft notes
// that come and go, each at its own pace, so they never meet in the same way
// twice. Nobody else hears them; the picture breathes with them.

/** A soft chord over three octaves and what is above it (Hz), how loud each is, and how long it takes to come and go (s). */
const NOTES = [
  [58, 0.5, 5.3],
  [87, 0.55, 3.1],
  [131, 0.6, 4.3],
  [196, 0.5, 2.6],
  [294, 0.4, 3.7],
  [392, 0.32, 2.9],
  [587, 0.24, 4.7],
  [880, 0.17, 2.3],
  [1319, 0.12, 3.4],
  [1976, 0.08, 2.7],
  [2960, 0.055, 4.1],
  [4440, 0.035, 3.3],
];
const LEVEL = 0.06;

/** Adds them to `into`, `share` (0 to 1) as loud as they get. `rate`: samples a second. */
export function createCalm(rate: number): (into: Float32Array, share: number, dt: number) => void {
  let at = 0;
  return (into, share, dt) => {
    at += dt;
    if (share <= 0) return;
    NOTES.forEach(([hz, loud, comes], i) => {
      const swell = 0.5 - 0.5 * Math.cos((2 * Math.PI * at) / comes + i * 2.4);
      const level = LEVEL * loud * share * swell ** 3;
      // Turned on from one sample to the next, which is far quicker than a sine for each.
      const turn = (2 * Math.PI * hz) / rate;
      const from = 2 * Math.PI * ((hz * at) % 1) - turn * into.length;
      const step = 2 * Math.cos(turn);
      let [before, now] = [Math.sin(from - turn), Math.sin(from)];
      for (let k = 0; k < into.length; k++) {
        into[k] += now * level;
        [before, now] = [now, step * now - before];
      }
    });
  };
}
