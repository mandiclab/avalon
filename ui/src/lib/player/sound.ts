// How the user's songs sound: the ten bands of the equalizer, avalon's own sounds
// and the user's (crates/avalon-audio/src/equalizer.rs plays them).

/** The middle of each band, in Hz. */
export const BANDS = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
/** Most of a band, up or down, in dB. */
export const MOST_DB = 12;

/** How much each band is raised or lowered, in dB. */
export type Gains = number[];

/** Avalon's own, which stay as they are: changed, one becomes the user's. */
export const SOUNDS = {
  flat: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  bass: [6, 5, 4, 1.5, 0, 0, 0, 0, 0, 0],
  warm: [2, 3, 3, 2, 1, 0, -1, -2, -3, -3],
  vocal: [-4, -3, -1, 1, 3, 4, 3.5, 2, 0, -1],
  bright: [-1, -1, 0, 0, 0, 1, 2, 3.5, 5, 5],
  night: [-8, -6, -3, 0, 1.5, 2, 1.5, 0, -2, -4],
} satisfies Record<string, Gains>;

export type SoundId = keyof typeof SOUNDS;

/** One the user made; it is called by its number ("Mine 2"). */
export interface OwnSound {
  number: number;
  gains: Gains;
}

/** Which one is on: one of avalon's, or the number of one of the user's. */
export type ChosenSound = SoundId | number;

export const isSoundId = (id: unknown): id is SoundId => typeof id === "string" && id in SOUNDS;

export const isOwnSound = (one: unknown): one is OwnSound => {
  const { number, gains } = (one ?? {}) as Partial<OwnSound>;
  return typeof number === "number" && Array.isArray(gains) && gains.length === BANDS.length && gains.every((gain) => Number.isFinite(gain) && Math.abs(gain) <= MOST_DB);
};

export const gainsOf = (chosen: ChosenSound, own: OwnSound[]): Gains =>
  typeof chosen === "number" ? (own.find(({ number }) => number === chosen)?.gains ?? SOUNDS.flat) : SOUNDS[chosen];

/** One band set to `gain`: the user's own sound keeps it, one of avalon's becomes a new one of the user's. */
export function withBand(chosen: ChosenSound, own: OwnSound[], band: number, gain: number): { chosen: number; own: OwnSound[] } {
  const to = Math.max(-MOST_DB, Math.min(MOST_DB, gain));
  const gains = gainsOf(chosen, own).map((was, i) => (i === band ? to : was));
  const mine = own.some(({ number }) => number === chosen);
  if (mine) return { chosen: chosen as number, own: own.map((one) => (one.number === chosen ? { ...one, gains } : one)) };
  let number = 1;
  while (own.some((one) => one.number === number)) number++;
  return { chosen: number, own: [...own, { number, gains }].sort((a, b) => a.number - b.number) };
}
