// What Media shows, whatever it is: a film, a series, an album or a video, as a
// card in a grid or in a row.

import type { Image } from "../types";
import type { Kind } from "./library.svelte";

export interface Item {
  kind: Kind;
  /** It stands for all of its kind: a part of Media, which A goes into. */
  part?: true;
  /** What it is known by among its kind: an id, or a video's path. */
  key: string;
  title: string;
  /** Said under the title while it is chosen. */
  line: string;
  /** What it is about. */
  text?: string;
  images?: Image[];
  /** See Picture.svelte. */
  file?: string | null;
  whole?: boolean;
  /** Behind everything while it is chosen. */
  background?: Image[];
  /** How much of it was watched, 0 to 1. */
  progress?: number;
  seen?: boolean;
  /** Playing now. */
  on?: boolean;
}

export type CardShape = "part" | "poster" | "square" | "wide";

export interface Section {
  key: string;
  /** None where there is nothing to tell it from. */
  heading: string | null;
  shape: CardShape;
  items: Item[];
}

/** Of a card, in hundredths of the screen's height. */
export const CARD = {
  part: { width: 37, height: 20.8, named: false },
  poster: { width: 20, height: 30, named: false },
  square: { width: 23, height: 23, named: true },
  wide: { width: 37, height: 20.8, named: true },
} as const satisfies Record<CardShape, { width: number; height: number; named: boolean }>;
/** The line under a card that does not say what it is by itself. */
export const NAME_VH = 4;
export const GAP_VH = 2.2;
