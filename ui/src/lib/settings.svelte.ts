// The user's settings (the Settings screen). Saved on this computer and read
// at startup; everything that depends on one reads it from here.

import { isLanguage, language, savedLanguage, type Language } from "./lang";
import { setPace, type Graphics } from "./pace";
import { isSaver, type Saver } from "../savers/ids";
import { isThemeId, type ThemeId } from "./themes";
import { PAD_ROWS, PAD_ROW_STRENGTHS, TOUCH_PLACES, type Dress, type TouchPlace } from "./input/pads";
import { isOwn, type Own } from "./padLight";
import { DESIGNED_VOLUME, levelOf, rounded } from "./loudness";
import { isWishSort, type WishSort } from "./wishSort";

export interface Settings {
  /** The volumes are in steps even to the ear (loudness.ts). Until 2026-12-29 they were gains: without this they are turned into the same loudness. */
  evenVolumes: true;
  /** Volume of everything avalon plays, over the ones below; 0 to 1 in twentieths. */
  volume: number;
  /** Volume of the interface sounds (moving, choosing, menus, startup and
      shutdown), 0 to 1 in twentieths; 0 is silent. */
  sounds: number;
  /** Volume of the theme's quiet ambient music, 0 to 1 in twentieths; 0 is off. */
  ambient: number;
  /** Volume of the music player (the games' music, the user's own songs), 0 to 1 in twentieths. */
  player: number;
  /** A game's own music while it is chosen (gameMusic): whether it plays, which of its songs, in what order,
      and the small player in the corner. */
  gameMusic: boolean;
  gameMusicTheme: boolean;
  gameMusicSoundtrack: boolean;
  gameMusicUserTracks: boolean;
  gameMusicShuffle: boolean;
  gameMusicCorner: boolean;
  /** While it plays, the player stands on Home; and while the user's own songs or a site do. */
  gameMusicOnHome: boolean;
  playerOnHome: boolean;
  /** Light controller vibration with the interface sounds. */
  vibration: boolean;
  /** How full each controller is, also in numbers beside its picture. */
  padPercent: boolean;
  /** The light of the controllers that have one: the theme's colour, the game's, or each player's own. */
  padLight: boolean;
  /** ...in the user's own colour, not in that of the theme or the game. */
  padOwn: boolean;
  padColour: Own;
  /** The small white lights under a DualSense's touchpad: what they show, and how bright. */
  padRow: Dress["row"];
  padRowStrength: Dress["strength"];
  /** Where the touchpads answer the lightest touch at once; elsewhere they sleep until they are pressed. */
  touchpad: TouchPlace[];
  /** A PlayStation controller over Bluetooth may be switched to its full way of speaking (crates/avalon-pads). */
  fullPads: boolean;
  /** The clock shows 24 hours (21:40); off: 12 hours with AM/PM (9:40 PM). */
  clock24: boolean;
  /** Exploring the scene, the right stick turns and tilts it the other way round. */
  invertRotation: boolean;
  /** The + at the end of each shelf pinned on Home. */
  addCards: boolean;
  /** A cube on Home for the trophies too (cubes.ts). */
  trophiesOnHome: boolean;
  /** The YouTube of televisions among the browser's apps (browser/apps.ts). */
  youtubeTv: boolean;
  /** Shelves in the Library stand in their theme's boxes too. */
  libraryBoxes: boolean;
  /** Boxes stand side by side as on a real shelf, spines out; the chosen one turns to you. */
  compactShelves: boolean;
  /** The feed under the home row, and each kind of card in it (feed.svelte.ts). */
  feed: boolean;
  feedWishlist: boolean;
  feedMilestones: boolean;
  feedMemories: boolean;
  feedAlmost: boolean;
  feedUpdates: boolean;
  feedWeek: boolean;
  /** The next episode of a series, or one to begin. */
  feedSeries: boolean;
  /** What films and series are about, and their posters, is asked of the internet (media/library.svelte.ts). */
  mediaDetails: boolean;
  /** The order of the wishlist's screen (wishlist.svelte.ts). */
  wishlistSort: WishSort;
  /** What avalon speaks (lang). */
  language: Language;
  /** The colours of avalon's theme (themes.ts). */
  theme: ThemeId;
  /** Minutes with nothing touched until the quiet screen comes (quiet.svelte.ts); 0: never. */
  quietAfter: number;
  /** What it shows then (savers); kept while the addon that brings it is off. */
  saver: Saver;
  /** What it shows while the user's own songs play (savers/music): silk, mountains, one after the other by songs, or the same as without them. */
  songPicture: SongPicture;
  /** How often avalon draws (pace.ts); null until it is found out what suits this computer (strength.ts). */
  graphics: Graphics | null;
}

export const SONG_PICTURES = ["silk", "ridges", "turns", "none"] as const;
export type SongPicture = (typeof SONG_PICTURES)[number];

/** The player starts low: a game's music is there behind everything, not over it. */
const PLAYER_VOLUME = 0.75;

const DEFAULTS: Settings = { evenVolumes: true, volume: 1, sounds: DESIGNED_VOLUME, ambient: DESIGNED_VOLUME, player: PLAYER_VOLUME, gameMusic: true, gameMusicTheme: true, gameMusicSoundtrack: true, gameMusicUserTracks: true, gameMusicShuffle: false, gameMusicCorner: true, gameMusicOnHome: false, playerOnHome: false, vibration: true, padPercent: false, padLight: true, padOwn: false, padColour: [265, 100, 100], padRow: "nothing", padRowStrength: "medium", touchpad: ["browser"], fullPads: false, clock24: true, invertRotation: false, addCards: true, trophiesOnHome: false, youtubeTv: false, libraryBoxes: true, compactShelves: true, feed: true, feedWishlist: true, feedMilestones: true, feedMemories: true, feedAlmost: true, feedUpdates: true, feedWeek: true, feedSeries: true, mediaDetails: true, wishlistSort: "discount", language: "en", theme: "avalon", quietAfter: 5, saver: "space", songPicture: "silk", graphics: null };
const KEY = "avalon.settings";

export const settings = $state<Settings>(load());
setPace(settings.graphics ?? "high");

// Changed in another of avalon's windows. With another language this one, which
// is not in use then, starts anew in it.
window.addEventListener("storage", (event) => {
  if (event.key === KEY && savedLanguage() !== language) return location.reload();
  if (event.key === KEY) Object.assign(settings, load());
  setPace(settings.graphics ?? "high");
});

/** Changes one setting and saves them all. */
export function setSetting<K extends keyof Settings>(key: K, value: Settings[K]): void {
  settings[key] = value;
  if (key === "graphics") setPace(settings.graphics ?? "high");
  localStorage.setItem(KEY, JSON.stringify(settings));
}

/** Set while the page starts anew in another language, so it comes back to where that was chosen. */
const ANEW = "avalon.anew";

/** Speaks another language from now on: the page starts anew in it. */
export function speak(next: Language): void {
  setSetting("language", next);
  sessionStorage.setItem(ANEW, "language");
  location.reload();
}

/** Whether this page was started anew for another language. */
export const spokeAnew = sessionStorage.getItem(ANEW) !== null;
sessionStorage.removeItem(ANEW);

/** The saved settings over the defaults; only settings that still exist are kept. */
function load(): Settings {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    const loaded = { ...DEFAULTS };
    for (const key of Object.keys(DEFAULTS) as (keyof Settings)[]) {
      if (key in saved) Object.assign(loaded, { [key]: saved[key] });
    }
    // Sounds and ambient were on/off switches before they had a volume.
    for (const key of ["sounds", "ambient"] as const) {
      if (typeof loaded[key] === "boolean") loaded[key] = loaded[key] ? DESIGNED_VOLUME : 0;
    }
    for (const key of ["volume", "sounds", "ambient", "player"] as const) {
      if (!("evenVolumes" in saved) && typeof saved[key] === "number") loaded[key] = rounded(levelOf(saved[key]));
    }
    // A theme that is no longer there falls back to avalon's own.
    if (!isThemeId(loaded.theme)) loaded.theme = DEFAULTS.theme;
    if (!isWishSort(loaded.wishlistSort)) loaded.wishlistSort = DEFAULTS.wishlistSort;
    if (!isOwn(loaded.padColour)) loaded.padColour = DEFAULTS.padColour;
    if (!PAD_ROWS.includes(loaded.padRow)) loaded.padRow = DEFAULTS.padRow;
    if (!PAD_ROW_STRENGTHS.includes(loaded.padRowStrength)) loaded.padRowStrength = DEFAULTS.padRowStrength;
    loaded.touchpad = Array.isArray(loaded.touchpad) ? TOUCH_PLACES.filter((place) => loaded.touchpad.includes(place)) : DEFAULTS.touchpad;
    if (!isLanguage(loaded.language)) loaded.language = DEFAULTS.language;
    if (typeof loaded.quietAfter !== "number") loaded.quietAfter = DEFAULTS.quietAfter;
    if (!isSaver(loaded.saver)) loaded.saver = DEFAULTS.saver;
    if (!SONG_PICTURES.includes(loaded.songPicture)) loaded.songPicture = DEFAULTS.songPicture;
    if (loaded.graphics !== "high" && loaded.graphics !== "low") loaded.graphics = null;
    // A setting that was removed is forgotten for good.
    if (Object.keys(saved).some((key) => !(key in DEFAULTS))) localStorage.setItem(KEY, JSON.stringify(loaded));
    return loaded;
  } catch {
    return { ...DEFAULTS };
  }
}
