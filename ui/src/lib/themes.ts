// avalon's theme colours: the deep field behind everything and its three
// large soft lights (Ambient.svelte). Every theme is the same picture in other
// colours, so all of them feel like avalon; the user picks one in Settings. Some
// are of one colour, in others two flow into each other.
//
// Themes are drawn as their daytime selves; the night darkens them from above
// (daylight.svelte.ts).

import type { Lamp } from "./padLight";

/** An RGB colour with its opacity, as CSS writes it inside rgb(): "58 110 232 / 0.5". */
type Light = string;

export interface Theme {
  id: string;
  name: string;
  /** The field: the top-left glow, the middle and the far corner, a radial gradient. */
  field: readonly [string, string, string];
  /** The three drifting lights: the main glow, a smaller one and one low on the screen. */
  lights: readonly [Light, Light, Light];
  /** The tiles that lead somewhere (Home, Library, Media, +): where the light falls on them, and their depth. */
  tile: readonly [string, string];
  /** Only where two colours flow into each other: the tile at the far end of a row of them, from one to the next they
      go over into it. The lights are then the two colours and the one between them, each on its own side (sky.ts). */
  farTile?: readonly [string, string];
  /** What the controllers shine in, where that is not the colour of the main glow made pure (padLight.ts). */
  lamp?: Lamp;
}

export const THEMES = [
  {
    id: "avalon",
    name: "Avalon",
    field: ["#0a173b", "#040a1c", "#01030a"],
    tile: ["#3a6ee8", "#0f2a78"],
    lights: ["58 110 232 / 0.5", "40 170 220 / 0.28", "110 72 210 / 0.32"],
  },
  {
    id: "noir",
    name: "Noir",
    field: ["#121216", "#070709", "#020203"],
    tile: ["#5a5c68", "#1b1b21"],
    lights: ["150 152 168 / 0.22", "120 128 140 / 0.14", "170 160 150 / 0.12"],
  },
  {
    id: "crimson",
    name: "Crimson",
    field: ["#310912", "#160409", "#050103"],
    tile: ["#d62c46", "#560d20"],
    lights: ["220 40 64 / 0.46", "240 96 80 / 0.22", "150 30 110 / 0.3"],
  },
  {
    id: "ember",
    name: "Ember",
    field: ["#311405", "#160803", "#050201"],
    tile: ["#e2661e", "#5e220a"],
    lights: ["236 104 28 / 0.44", "250 168 60 / 0.22", "200 56 40 / 0.28"],
  },
  {
    id: "gold",
    name: "Gold",
    field: ["#2e2407", "#140f03", "#050501"],
    tile: ["#cf9b20", "#573c08"],
    lights: ["232 180 40 / 0.38", "250 220 112 / 0.2", "210 120 30 / 0.26"],
  },
  {
    id: "jade",
    name: "Jade",
    field: ["#05291e", "#02120c", "#010504"],
    tile: ["#1fa86d", "#064831"],
    lights: ["30 188 120 / 0.4", "60 208 190 / 0.22", "110 196 80 / 0.22"],
  },
  {
    id: "violet",
    name: "Violet",
    field: ["#1f0d3a", "#0d051b", "#040209"],
    tile: ["#8447dc", "#30136f"],
    lights: ["140 70 230 / 0.46", "208 90 220 / 0.24", "80 80 220 / 0.3"],
  },
  {
    id: "dusk",
    name: "Dusk",
    field: ["#3a1230", "#170a2c", "#0c0a34"],
    tile: ["#ea6a42", "#8c2562"],
    farTile: ["#5a4ad2", "#1f1766"],
    lights: ["255 106 64 / 0.44", "72 70 228 / 0.46", "206 52 140 / 0.34"],
  },
  {
    id: "aurora",
    name: "Aurora",
    field: ["#04302b", "#071228", "#0d0526"],
    tile: ["#22a57f", "#0b4a55"],
    farTile: ["#6f46c4", "#28145e"],
    lights: ["36 214 148 / 0.4", "132 70 236 / 0.46", "36 128 214 / 0.34"],
  },
  {
    id: "vice",
    name: "Vice",
    field: ["#360a38", "#120a2c", "#021c26"],
    tile: ["#e8458f", "#6a1f7c"],
    farTile: ["#1f9fbe", "#0c3a6a"],
    lights: ["255 58 148 / 0.42", "20 186 216 / 0.42", "128 66 232 / 0.38"],
  },
  {
    id: "velvet",
    name: "Velvet",
    field: ["#340a18", "#140a20", "#040a26"],
    tile: ["#c92c4a", "#4f1040"],
    farTile: ["#3454cc", "#121f66"],
    lights: ["212 30 66 / 0.44", "40 78 224 / 0.46", "122 32 150 / 0.34"],
  },
  {
    id: "pearl",
    name: "Pearl",
    field: ["#1c1f2c", "#101019", "#130e16"],
    tile: ["#8690be", "#4a4468"],
    farTile: ["#a37898", "#4a3448"],
    lamp: [120, 130, 190],
    lights: ["138 164 255 / 0.3", "232 140 190 / 0.26", "166 136 240 / 0.26"],
  },
] as const satisfies readonly Theme[];

export type ThemeId = (typeof THEMES)[number]["id"];

export const isThemeId = (id: unknown): id is ThemeId => THEMES.some((theme) => theme.id === id);

/** What those tiles are filled with; in a row of them, `along` it (0: by the games, 1: the far end). */
export function tileFill({ tile, farTile }: Theme, along = 0): string {
  // Round the colour wheel, so between two colours there is a third and never a grey.
  const [light, depth] = tile.map((colour, i) => (!farTile ? colour : `color-mix(in oklch, ${colour}, ${farTile[i]} ${Math.round(along * 100)}%)`));
  return `radial-gradient(130% 115% at 25% 0%, ${light}, ${depth})`;
}

/** The theme with this id, or avalon's own. */
export const themeById = (id: string): Theme => THEMES.find((theme) => theme.id === id) ?? THEMES[0];
