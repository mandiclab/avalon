// The user's settings (the Settings screen). Saved on this computer and read
// at startup; everything that depends on one reads it from here.

import { isLanguage, language, savedLanguage, type Language } from "./lang";
import { setPace, type Graphics } from "./pace";
import { isThemeId, type ThemeId } from "./themes";
import { isOwn, type Own } from "./padLight";
import { isOwnSound, isSoundId, type ChosenSound, type OwnSound } from "./player/sound";
import { isWishSort, type WishSort } from "./wishSort";

export interface Settings {
  /** Volume of everything avalon plays, over the ones below; 0 to 1 in tenths. */
  volume: number;
  /** Volume of the interface sounds (moving, choosing, menus, startup and
      shutdown), 0 to 1 in tenths; 0 is silent. */
  sounds: number;
  /** Volume of the theme's quiet ambient music, 0 to 1 in tenths; 0 is off. */
  ambient: number;
  /** Volume of the music player when a game's music plays, 0 to 1. */
  player: number;
  /** The same for the user's own songs. */
  songs: number;
  /** How the user's songs sound (player/sound.ts): which sound is on, and those the user made. */
  songSound: ChosenSound;
  ownSounds: OwnSound[];
  /** They go straight to the output, and nothing else is heard meanwhile. */
  songsDirect: boolean;
  /** Each is as loud as the others. */
  songsLevel: boolean;
  /** A game's own music while it is chosen (gameMusic): whether it plays, which of its songs, in what order,
      and the small player in the corner. */
  gameMusic: boolean;
  gameMusicTheme: boolean;
  gameMusicSoundtrack: boolean;
  gameMusicUserTracks: boolean;
  gameMusicShuffle: boolean;
  gameMusicCorner: boolean;
  /** Light controller vibration with the interface sounds. */
  vibration: boolean;
  /** The light of the controllers that have one: the theme's colour, the game's, or each player's own. */
  padLight: boolean;
  /** ...in the user's own colour, not in that of the theme or the game. */
  padOwn: boolean;
  padColour: Own;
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
  /** How often avalon draws (pace.ts); null until it is found out what suits this computer (strength.ts). */
  graphics: Graphics | null;
}

/** The volume that plays the sounds at the level they were made for. */
export const DESIGNED_VOLUME = 0.7;
/** The player starts low: a game's music is there behind everything, not over it. */
const PLAYER_VOLUME = 0.3;

const DEFAULTS: Settings = { volume: 1, sounds: DESIGNED_VOLUME, ambient: DESIGNED_VOLUME, player: PLAYER_VOLUME, songs: 1, songSound: "flat", ownSounds: [], songsDirect: false, songsLevel: false, gameMusic: true, gameMusicTheme: true, gameMusicSoundtrack: true, gameMusicUserTracks: true, gameMusicShuffle: false, gameMusicCorner: true, vibration: true, padLight: true, padOwn: false, padColour: [265, 100, 100], fullPads: false, clock24: true, invertRotation: false, addCards: true, trophiesOnHome: false, youtubeTv: false, libraryBoxes: true, compactShelves: true, feed: true, feedWishlist: true, feedMilestones: true, feedMemories: true, feedAlmost: true, feedUpdates: true, feedWeek: true, feedSeries: true, mediaDetails: true, wishlistSort: "discount", language: "en", theme: "avalon", quietAfter: 5, graphics: null };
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
    // A theme that is no longer there falls back to avalon's own.
    if (!isThemeId(loaded.theme)) loaded.theme = DEFAULTS.theme;
    if (!isWishSort(loaded.wishlistSort)) loaded.wishlistSort = DEFAULTS.wishlistSort;
    if (!Array.isArray(loaded.ownSounds) || !loaded.ownSounds.every(isOwnSound)) loaded.ownSounds = DEFAULTS.ownSounds;
    if (!isSoundId(loaded.songSound) && !loaded.ownSounds.some(({ number }) => number === loaded.songSound)) loaded.songSound = DEFAULTS.songSound;
    if (!isOwn(loaded.padColour)) loaded.padColour = DEFAULTS.padColour;
    if (!isLanguage(loaded.language)) loaded.language = DEFAULTS.language;
    if (typeof loaded.quietAfter !== "number") loaded.quietAfter = DEFAULTS.quietAfter;
    if (loaded.graphics !== "high" && loaded.graphics !== "low") loaded.graphics = null;
    // A setting that was removed is forgotten for good.
    if (Object.keys(saved).some((key) => !(key in DEFAULTS))) localStorage.setItem(KEY, JSON.stringify(loaded));
    return loaded;
  } catch {
    return { ...DEFAULTS };
  }
}
