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
}

export const THEMES = [
  {
    id: "avalon",
    name: "Avalon",
    field: ["#0a173b", "#040a1c", "#01030a"],
    lights: ["58 110 232 / 0.5", "40 170 220 / 0.28", "110 72 210 / 0.32"],
  },
  {
    id: "noir",
    name: "Noir",
    field: ["#121216", "#070709", "#020203"],
    lights: ["150 152 168 / 0.22", "120 128 140 / 0.14", "170 160 150 / 0.12"],
  },
  {
    id: "crimson",
    name: "Crimson",
    field: ["#310912", "#160409", "#050103"],
    lights: ["220 40 64 / 0.46", "240 96 80 / 0.22", "150 30 110 / 0.3"],
  },
  {
    id: "ember",
    name: "Ember",
    field: ["#311405", "#160803", "#050201"],
    lights: ["236 104 28 / 0.44", "250 168 60 / 0.22", "200 56 40 / 0.28"],
  },
  {
    id: "gold",
    name: "Gold",
    field: ["#2e2407", "#140f03", "#050501"],
    lights: ["232 180 40 / 0.38", "250 220 112 / 0.2", "210 120 30 / 0.26"],
  },
  {
    id: "jade",
    name: "Jade",
    field: ["#05291e", "#02120c", "#010504"],
    lights: ["30 188 120 / 0.4", "60 208 190 / 0.22", "110 196 80 / 0.22"],
  },
  {
    id: "violet",
    name: "Violet",
    field: ["#1f0d3a", "#0d051b", "#040209"],
    lights: ["140 70 230 / 0.46", "208 90 220 / 0.24", "80 80 220 / 0.3"],
  },
] as const satisfies readonly Theme[];

export type ThemeId = (typeof THEMES)[number]["id"];

export const isThemeId = (id: unknown): id is ThemeId => THEMES.some((theme) => theme.id === id);

/** The theme with this id, or avalon's own. */
export const themeById = (id: string): Theme => THEMES.find((theme) => theme.id === id) ?? THEMES[0];
