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

/** The sound of an MP3 stops below this, however good it is; of a poor one below the other. */
const MP3_STOPS_HZ = 20_700;
const POOR_MP3_STOPS_HZ = 17_500;

/** Probably made from an MP3, by where its sound stops: it says it has everything, but has not. */
export const isFake = ({ lossless }: Format, cliff: number | null): boolean => lossless && cliff !== null && cliff < MP3_STOPS_HZ;

export function gradeOf(format: Format, cliff: number | null = null): Grade {
  const { kind, lossless, kbps, rate } = format;
  if (isFake(format, cliff)) return cliff! <= POOR_MP3_STOPS_HZ ? 1 : 2;
  if (lossless) return (rate ?? 0) > CD_HZ ? 4 : 3;
  return kbps !== null && kbps <= (LOW_KBPS[kind] ?? LOW_KBPS_MP3) ? 1 : 2;
}

export const wordOf = (grade: Grade): string => say.player.grades[grade - 1];

/** "44.1 kHz" */
export const kilohertz = (hertz: number) => `${say.number(Math.round(hertz / 100) / 10)} kHz`;

/** "FLAC · 24-bit · 96 kHz", "MP3 · 320 kbps · 44.1 kHz" */
export const factsOf = ({ kind, lossless, kbps, rate, bits }: Format): string =>
  [kind, lossless ? bits && `${bits}-bit` : kbps && `${kbps} kbps`, rate && kilohertz(rate)].filter(Boolean).join(" · ");
