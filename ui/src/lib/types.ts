// Mirrors the serialized types of `avalon-core` (crates/avalon-core/src/game.rs).

export type GameId = string;

export type Image = { kind: "file"; value: string } | { kind: "url"; value: string };

export interface Artwork {
  cover: Image | null;
  hero: Image | null;
  logo: Image | null;
}

export interface Game {
  id: GameId;
  title: string;
  artwork: Artwork;
  lastPlayed: number | null;
}
