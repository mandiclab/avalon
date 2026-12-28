// Mirrors the serialized types of `avalon-core` (crates/avalon-core/src/game.rs).

export type GameId = string;

export type Image = { kind: "file"; value: string } | { kind: "url"; value: string };

export interface Artwork {
  // Candidates, best first: show the first one that loads.
  cover: Image[];
  hero: Image[];
  logo: Image[];
  /** Some of it is the user's own choice, made in avalon. */
  custom: boolean;
}

/** A game being downloaded right now. */
export interface Download {
  id: GameId;
  /** It has not begun; it is coming; all of it is here and is being put in its place. */
  phase: "waiting" | "downloading" | "installing";
  /** How much of all of it is done, from 0 to 1. */
  progress: number;
  /** Bytes that have come, of all that are to come. */
  downloaded: number;
  size: number;
}

/** A picture for a game's art that others made. */
export interface GalleryPicture {
  url: string;
  /** The same one, small. */
  thumb: string;
  width: number;
  height: number;
}

/** What games take up on the disks they are on, in bytes. */
export interface Room {
  drives: { name: string; size: number; free: number; games: number }[];
  /** The largest first; `drive` is which of the drives it is on. */
  games: { game: GameId; size: number; drive: number }[];
}

export interface Game {
  id: GameId;
  title: string;
  /** What its source calls it, where the user gave it a name of their own. */
  ownTitle: string | null;
  artwork: Artwork;
  lastPlayed: number | null;
  /** Minutes played in total, if known. */
  playtime: number | null;
  /** Minutes played in the last two weeks, if known. */
  recent: number | null;
  /** Achievements unlocked out of all, for games that have them, if known. */
  achievements: { unlocked: number; total: number } | null;
  /** Games whose stats were merged into this one: its hours include theirs, its
      achievements are the furthest along of them all. */
  merged: GameId[];
  /** What can be started in its name: itself, then the merged ones; empty when none are. */
  versions: Version[];
  /** The one of them the user chose to play; null: itself (see lib/versions.ts). */
  plays: GameId | null;
  /** Owned but not installed games are listed too; launching one installs it. */
  installed: boolean;
}

/** One of the copies of a game merged into one (an original, its remaster). */
export interface Version {
  id: GameId;
  title: string;
  installed: boolean;
}

/** More about a game, for its page: what is known on this computer. */
export interface GameDetails {
  /** What the game is, in a few sentences of plain text. */
  description: string | null;
  developers: string[];
  /** Bytes it takes on this computer, if installed. */
  size: number | null;
  /** Unix seconds of its last update here, if installed. */
  updated: number | null;
  /** Its saves are kept in the source's cloud. */
  cloud: boolean;
  /** The player's own screenshots, the newest first. */
  screenshots: Screenshot[];
}

/** A screenshot the player took. */
export interface Screenshot {
  image: Image;
  /** The same picture, small. */
  thumbnail: Image;
  /** When it was taken, in local time ("2026-12-11T19:07:56"), if known. */
  taken: string | null;
}

/** The trophy of a game with every achievement. */
export interface Trophy {
  game: GameId;
  /** When the last of them was unlocked, in Unix seconds, if known. */
  won: number | null;
  /** The name of that last one. */
  last: string | null;
  /** The one the fewest players have (percent of all of them), if that was ever heard. */
  rarest: { name: string; percent: number } | null;
}

/** What a game's public store page says about it. */
export interface StorePage {
  description: string | null;
  developers: string[];
  /** The day it came out, as the store writes it ("24 Mar, 2020"). */
  released: string | null;
  genres: string[];
  /** How far it can be played with a controller: an Xbox one, or any that passes for it. */
  controller: "full" | "partial" | null;
  /** Whether it knows a PlayStation one as it is, by cable or over Bluetooth too: of the PS4, of the PS5. */
  dualshock: "cable" | "bluetooth" | null;
  dualsense: "cable" | "bluetooth" | null;
}

/** What changed in a game's latest update. */
export interface PatchNotes {
  title: string;
  /** Unix seconds when they were published. */
  date: number;
  /** One paragraph or list item ("\u2022 ...") a line. */
  text: string;
}

/** A game's manual: the user's own, or the one it has on Steam. */
export interface Manual {
  own: boolean;
}

/** A game on the user's wishlist. */
export interface Wished {
  game: GameId;
  title: string;
  artwork: Artwork;
  /** Its place there, from 1, if it was put in one. */
  rank: number | null;
  /** Unix seconds of when it came out, if it has. */
  released: number | null;
  /** Not out yet: a day (Unix seconds) within the time its makers give, if they do. */
  soon: { at: number | null; within: "day" | "month" | "quarter" | "year" } | null;
  /** It costs nothing. */
  free: boolean;
  /** The subscription it comes with. One with no price that is neither free, nor in one, nor still to come is not sold. */
  subscription: string | null;
  price: {
    /** As the store writes it ("3,49€"). */
    now: string;
    cents: number;
    /** Without the discount, and that in percent (0: none). */
    before: string;
    percent: number;
    /** Unix seconds of when the discount ends, if known. */
    ends: number | null;
  } | null;
}

/** A card of the feed (crates/avalon-core/src/feed.rs). The same news has the same key. */
export type FeedCard = { key: string; until: number | null } & (
  | { kind: "sale"; wished: Wished; /** Never lower while avalon watched. */ lowest: boolean }
  | { kind: "release"; wished: Wished }
  /** A round number of hours, or (null) every achievement. */
  | { kind: "milestone"; game: GameId; hours: number | null; at: number }
  /** `exact`: on this very day, else in the same week. */
  | { kind: "memory"; game: GameId; years: number; exact: boolean; date: string; screenshots: Screenshot[]; achievements: Achievement[] }
  /** Taken about this time some `months` ago: 12 and its multiples are years. */
  | { kind: "pictures"; game: GameId; months: number; date: string; screenshots: Screenshot[] }
  /** `left`: the one most players have first. */
  | { kind: "almost"; game: GameId; unlocked: number; total: number; left: Achievement[] }
  | { kind: "update"; game: GameId; at: number; notes: PatchNotes }
  /** A week (or a year) from `date`: minutes on each day (month), and by game. */
  | { kind: "recap"; year: boolean; date: string; bars: number[]; games: { game: GameId; minutes: number }[] }
);

/** Something about a game that Steam does, in its own windows. */
export type Manage = "properties" | "verify" | "uninstall" | "downloads";

/** Which of a game's pictures. */
export type ArtworkKind = "cover" | "hero" | "logo";

/** The game being played behind avalon. */
export interface Playing {
  id: GameId;
  /** Unix seconds when its window came up. */
  since: number;
}

/** The computer's own sound. */
export interface Sound {
  /** 0 to 1; null where it cannot be read. */
  volume: number | null;
  /** What it can come out of; empty where that cannot be chosen. */
  outputs: { id: string; name: string }[];
  chosen: string | null;
}

/** One achievement of a game, as the player stands with it. */
export interface Achievement {
  id: string;
  name: string;
  description: string;
  /** Kept secret until unlocked. */
  hidden: boolean;
  /** Unix seconds when unlocked (0 if the time is not known); null while locked. */
  unlockedAt: number | null;
  icon: Image | null;
  /** The greyed picture shown while locked. */
  iconLocked: Image | null;
  /** Share of all players who have it, in percent, if known. */
  rarity: number | null;
}

/** A shelf from the source (a Steam collection) as the user arranged it. */
/** The games with a box of their own: which shelf theme's it is. */
export type GameBoxes = Record<GameId, string>;

export interface Shelf {
  id: string;
  name: string;
  /** Shown in the Library; hidden shelves are only listed in the shelf editor. */
  hidden: boolean;
  /** Pinned under the home row, in the shelves' order. */
  pinned: boolean;
  /** The theme it wears on Home (lib/shelfThemes), if the user gave it one. */
  theme: string | null;
  /** Owned games that are not hidden, in the user's order. */
  games: GameId[];
}

/** A screen connected to the computer. */
export interface Screen {
  id: string;
  /** What its maker calls it. */
  name: string;
}

/** The player signed in to the source. */
export interface Profile {
  name: string;
  avatar: Image | null;
}
