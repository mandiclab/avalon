// Mirrors the serialized types of `avalon-core` (crates/avalon-core/src/game.rs).

export type GameId = string;

export type Image = { kind: "file"; value: string } | { kind: "url"; value: string };

export interface Artwork {
  // Candidates, best first: show the first one that loads.
  cover: Image[];
  hero: Image[];
  logo: Image[];
}

export interface Game {
  id: GameId;
  title: string;
  artwork: Artwork;
  lastPlayed: number | null;
  /** Minutes played in total, if known. */
  playtime: number | null;
  /** Owned but not installed games are listed too; launching one installs it. */
  installed: boolean;
}
