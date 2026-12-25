// The colour the controllers shine in: the theme's, or that of the game that is
// chosen, open or starting, or one the user mixed. A lamp is not a screen: greys and pale colours all
// look white on it, so a colour is made purer first.

import { findPalettes, knownPalette, SWATCHES, type Palette } from "../scenes/space/palette";
import type { Theme } from "./themes";
import type { Game } from "./types";

export type Lamp = [red: number, green: number, blue: number];
/** A colour of the user's own: its hue in degrees, how strong and how bright it is in percent. */
export type Own = [hue: number, strength: number, brightness: number];

export const isOwn = (value: unknown): value is Own => Array.isArray(value) && value.length === 3 && value.every(Number.isFinite);

/** How much of the white in a colour is taken out of it. */
const PURER = 0.85;
/** Less colour than this, and it is a grey: a quiet white. */
const GREY = 0.16;
const WHITE: Lamp = [90, 90, 100];

/** In the colour of the theme's largest light, or the one it has for this. */
export function themeLamp(theme: Theme): Lamp {
  if (theme.lamp) return theme.lamp;
  const [red, green, blue] = theme.lights[0].split(" ").map((part) => parseInt(part) / 255);
  return lamp(red, green, blue) ?? WHITE;
}

export function ownLamp([hue, strength, brightness]: Own): Lamp {
  const part = (from: number) => {
    const at = (from + hue / 60) % 6;
    const less = (strength / 100) * Math.max(0, Math.min(at, 4 - at, 1));
    return Math.round(255 * (brightness / 100) * (1 - less));
  };
  return [part(5), part(3), part(1)];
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
