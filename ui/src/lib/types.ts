// Mirrors the serialized types of `avalon-core` (crates/avalon-core/src/game.rs).

export type GameId = string;

export type Image = { kind: "file"; value: string } | { kind: "url"; value: string };

export interface Artwork {
  // Candidates, best first: show the first one that loads.
  cover: Image[];
  hero: Image[];
  logo: Image[];
}

/** A game being downloaded right now. */
export interface Download {
  id: GameId;
  /** How much is done, from 0 to 1. */
  progress: number;
}

export interface Game {
  id: GameId;
  title: string;
  artwork: Artwork;
  lastPlayed: number | null;
  /** Minutes played in total, if known. */
  playtime: number | null;
  /** Achievements unlocked out of all, for games that have them, if known. */
  achievements: { unlocked: number; total: number } | null;
  /** Games whose stats were merged into this one: its hours include theirs, its
      achievements are the furthest along of them all. */
  merged: GameId[];
  /** Owned but not installed games are listed too; launching one installs it. */
  installed: boolean;
}

/** More about a game, for the lower part of its page. */
export interface GameDetails {
  /** Plain text, paragraphs split by blank lines. */
  description: string | null;
  developers: string[];
  publishers: string[];
  franchise: string | null;
}

/** A Steam friend: who they are, whether they are online and what they play. */
export interface Friend {
  steamId: string;
  name: string;
  avatar: Image | null;
  status: "offline" | "online" | "busy" | "away";
  /** The game they are in, by name. */
  playing: string | null;
  playingAppId: number | null;
  /** Unix seconds when last online, for those offline. */
  lastOnline: number | null;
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
export interface Shelf {
  id: string;
  name: string;
  /** Shown in the Library; hidden shelves are only listed in the shelf editor. */
  hidden: boolean;
  /** Pinned under the home row, in the shelves' order. */
  pinned: boolean;
  /** Owned games that are not hidden, in the user's order. */
  games: GameId[];
}

/** The player signed in to the source. */
export interface Profile {
  name: string;
  avatar: Image | null;
}
