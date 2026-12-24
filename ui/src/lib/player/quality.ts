// How good the sound of a song is, in one word, and what its file says about it.

import { say } from "../lang";
import type { Format } from "../media.svelte";

/** Low, Good, High, Studio. */
export type Grade = 1 | 2 | 3 | 4;

/** Above it a file has more than a CD. */
const CD_HZ = 48_000;
/** Newer ways of making a song small sound as good with less. */
const LOW_KBPS: Record<string, number> = { Opus: 96, AAC: 128, Vorbis: 128 };
const LOW_KBPS_MP3 = 160;

export function gradeOf({ kind, lossless, kbps, rate }: Format): Grade {
  if (lossless) return (rate ?? 0) > CD_HZ ? 4 : 3;
  return kbps !== null && kbps <= (LOW_KBPS[kind] ?? LOW_KBPS_MP3) ? 1 : 2;
}

export const wordOf = (grade: Grade): string => say.player.grades[grade - 1];

/** "44.1 kHz" */
export const kilohertz = (hertz: number) => `${say.number(Math.round(hertz / 100) / 10)} kHz`;

/** "FLAC · 24-bit · 96 kHz", "MP3 · 320 kbps · 44.1 kHz" */
export const factsOf = ({ kind, lossless, kbps, rate, bits }: Format): string =>
  [kind, lossless ? bits && `${bits}-bit` : kbps && `${kbps} kbps`, rate && kilohertz(rate)].filter(Boolean).join(" · ");
