// How loud a volume is. The ear goes by how many times louder a sound is, not
// by how much is added to it: set as it is, the first steps of a volume would be
// great leaps, and from its half on nothing would be heard to change. So a
// volume (0 to 1, as it is shown and kept) goes in even steps for the ear, and
// only what plays is told the gain that makes. The computer's own goes the same
// way (src-tauri/src/sound).

/** From the first sound to all there is. */
const SPAN_DB = 40;
/** From silence to all there is, everywhere: each step is as many decibels as any other. */
export const STEPS = 20;

/** The volume that plays avalon's sounds at the level they were made for. */
export const DESIGNED_VOLUME = 0.9;

/** What a player is told: 1 is the sound as it is. */
export const gainOf = (level: number) => (level <= 0 ? 0 : 10 ** (((level - 1) * SPAN_DB) / 20));
/** And back, for a player that says it itself. */
export const levelOf = (gain: number) => (gain <= 0 ? 0 : Math.min(Math.max(1 + (20 * Math.log10(gain)) / SPAN_DB, 0), 1));

/** To the nearest step. */
export const rounded = (level: number) => Math.round(level * STEPS) / STEPS;
/** So many steps louder or quieter; null: it is at that end already. */
export function stepped(level: number, by: number): number | null {
  const next = Math.min(Math.max(Math.round(level * STEPS) + by, 0), STEPS) / STEPS;
  return next === level ? null : next;
}
