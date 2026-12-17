// The player's whole wishlist as Steam has it, with today's prices
// (src-tauri/src/feed.rs): its own screen, and a card of the feed.

import { api } from "./api";
import { day, ending } from "./format";
import { settings } from "./settings.svelte";
import type { GridSection } from "./views/GameGrid.svelte";
import type { Game, Wished } from "./types";

let games = $state.raw<Wished[] | null>(null);
let failed = $state(false);

export const wishlist = {
  /** In the player's own order; null until it was read. */
  get games() {
    return games;
  },
  /** It could not be read. */
  get failed() {
    return failed;
  },
};

/** Reads it (kept for hours on the Rust side); what cannot be read leaves it as it is. */
export async function readWishlist(): Promise<void> {
  const answer = await api.wishlist().catch(() => null);
  failed = answer === null;
  if (answer && JSON.stringify(answer) !== JSON.stringify(games)) games = answer;
}

/** A wished game as a game: only as far as the store tells of it. */
export const asGame = ({ game, title, artwork }: Wished): Game => ({
  id: game,
  title,
  artwork,
  lastPlayed: null,
  playtime: null,
  recent: null,
  achievements: null,
  merged: [],
  versions: [],
  plays: null,
  installed: false,
});

export const onSale = ({ price }: Wished) => price !== null && price.percent > 0;

/** The wishlist's screen: what costs less today first, then the rest, then what is still to come. */
export function wishlistSections(games: Wished[]): GridSection[] {
  const sales = games.filter(onSale).sort((a, b) => b.price!.percent - a.price!.percent);
  const rest = games.filter((wished) => !onSale(wished));
  const section = (key: string, heading: string, of: Wished[]): GridSection => ({ key, heading, style: "shelf", games: of.map(asGame) });
  return [
    section("sale", "On sale", sales),
    section("out", "Out now", rest.filter(({ released }) => released !== null)),
    section("soon", "Coming soon", rest.filter(({ released }) => released === null)),
  ];
}

/** What a wished game costs, or when it came out, in a line. */
export function wishLine({ price, released }: Wished): string {
  if (released === null) return price ? `Coming soon · ${price.now}` : "Coming soon";
  if (!price) return `Out since ${day(released)}`;
  if (price.percent === 0) return price.now;
  return `${price.now} instead of ${price.before}${price.ends ? ` · ${ending(price.ends, settings.clock24)}` : ""}`;
}
