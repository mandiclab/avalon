// The colour the controllers shine in: the theme's, or that of the game that is
// chosen, open or starting. A lamp is not a screen: greys and pale colours all
// look white on it, so a colour is made purer first.

import { findPalettes, knownPalette, SWATCHES, type Palette } from "../scenes/space/palette";
import type { Theme } from "./themes";
import type { Game } from "./types";

export type Lamp = [red: number, green: number, blue: number];

/** How much of the white in a colour is taken out of it. */
const PURER = 0.85;
/** Less colour than this, and it is a grey: a quiet white. */
const GREY = 0.16;
const WHITE: Lamp = [90, 90, 100];

/** In the colour of the theme's largest light. */
export function themeLamp(theme: Theme): Lamp {
  const [red, green, blue] = theme.lights[0].split(" ").map((part) => parseInt(part) / 255);
  return lamp(red, green, blue) ?? WHITE;
}

/** In the first real colour of the game's own. */
export async function gameLamp(game: Game): Promise<Lamp> {
  const palette = knownPalette(game) ?? (await new Promise<Palette>((found) => findPalettes([game], (_, palette) => found(palette))));
  for (let i = 0; i < SWATCHES; i++) {
    const [red, green, blue, share] = palette.subarray(i * 4, i * 4 + 4);
    const found = share > 0 && lamp(red, green, blue);
    if (found) return found;
  }
  return WHITE;
}

function lamp(...colour: Lamp): Lamp | null {
  const most = Math.max(...colour);
  const least = Math.min(...colour);
  if (most - least < GREY) return null;
  return colour.map((part) => Math.round((255 * (part - least * PURER)) / (most - least * PURER))) as Lamp;
}
