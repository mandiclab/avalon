// avalon's theme colours: the deep field behind everything and its three
// large soft lights (Ambient.svelte). Every theme is the same picture in other
// colours, so all of them feel like avalon; the user picks one in Settings.
//
// Themes are drawn as their daytime selves; the night darkens them from above
// (daylight.svelte.ts).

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
] as const satisfies readonly Theme[];

export type ThemeId = (typeof THEMES)[number]["id"];

export const isThemeId = (id: unknown): id is ThemeId => THEMES.some((theme) => theme.id === id);

/** What those tiles are filled with (--tile, app.css). */
export const tileFill = ({ tile: [light, depth] }: Theme): string => `radial-gradient(130% 115% at 25% 0%, ${light}, ${depth})`;

/** The theme with this id, or avalon's own. */
export const themeById = (id: string): Theme => THEMES.find((theme) => theme.id === id) ?? THEMES[0];
