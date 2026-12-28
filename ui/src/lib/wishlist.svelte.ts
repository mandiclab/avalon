// The player's whole wishlist as Steam has it, with today's prices
// (src-tauri/src/feed.rs): its own screen, and a card of the feed.

import { api } from "./api";
import { day, ending, within } from "./format";
import { byFirstLetter } from "./grouping";
import { say } from "./lang";
import { settings } from "./settings.svelte";
import type { GridSection } from "./views/GameGrid.svelte";
import type { CoverTag } from "./components/Cover.svelte";
import type { Game, Wished } from "./types";
import type { WishSort } from "./wishSort";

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
  ownTitle: null,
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

/** What it takes to have it today, in hundredths; null when it cannot be had. */
const cost = ({ price, free }: Wished) => price?.cents ?? (free ? 0 : null);

/** The wishlist's screen in the order chosen. What cannot be bought comes after what can, where that matters. */
export function wishlistSections(games: Wished[], sort: WishSort): GridSection[] {
  // A key of its own for each order: another one is there at once, its covers do not fly across the screen.
  const section = (key: string, heading: string, of: Wished[]): GridSection => ({ key: `${sort} ${key}`, heading, style: "shelf", games: of.map(asGame) });
  const sold = games.filter((wished) => cost(wished) !== null);
  const unsold = games.filter((wished) => cost(wished) === null);
  // The soonest first, then those nobody knows when.
  const soon = (of: Wished[]) => of.filter((wished) => wished.soon).sort((a, b) => (a.soon!.at ?? Infinity) - (b.soon!.at ?? Infinity) || 0);
  const gone = unsold.filter((wished) => !wished.soon);
  const rest = [
    section("soon", say.wishlist.soon, soon(unsold)),
    section("within", say.wishlist.withSubscription, gone.filter(({ subscription }) => subscription)),
    section("gone", say.wishlist.unavailable, gone.filter(({ subscription }) => !subscription)),
  ];
  switch (sort) {
    case "discount":
      return [
        section("sale", say.wishlist.onSale, sold.filter(onSale).sort((a, b) => b.price!.percent - a.price!.percent)),
        section("full", say.wishlist.fullPrice, sold.filter((wished) => !onSale(wished))),
        ...rest,
      ];
    case "cheapest":
      return [section("sold", say.wishlist.cheapestFirst, sold.sort((a, b) => cost(a)! - cost(b)!)), ...rest];
    case "dearest":
      return [section("sold", say.wishlist.dearestFirst, sold.sort((a, b) => cost(b)! - cost(a)!)), ...rest];
    case "newest":
      return [
        section("soon", say.wishlist.soon, soon(games)),
        section("out", say.wishlist.newestFirst, games.filter((wished) => !wished.soon).sort((a, b) => (b.released ?? 0) - (a.released ?? 0))),
      ];
    case "name":
      return byFirstLetter([...games].sort((a, b) => a.title.localeCompare(b.title)).map(asGame)).map(({ letter, games }) => ({
        key: `${sort} ${letter}`,
        heading: letter,
        style: "letter",
        games,
      }));
    case "own":
      return [section("all", say.wishlist.asOnSteam, games)];
  }
}

/** Along the foot of its cover: what it costs, or why it has no price. */
export function wishTag({ price, free, soon, subscription }: Wished): CoverTag {
  if (price) return { text: price.now, off: price.percent };
  if (soon) return { text: expected(soon) ?? say.wishlist.soon };
  if (free) return { text: say.wishlist.free };
  return subscription ? { text: subscription } : { text: say.wishlist.unavailable, dim: true };
}

const expected = (soon: NonNullable<Wished["soon"]>) => (soon.at === null ? null : within(soon.at, soon.within));

/** The same in a line, with all there is to say of it. */
export function wishLine({ price, free, soon, released, subscription }: Wished): string {
  const sale = price !== null && price.percent > 0;
  const parts = [
    price ? (sale ? say.wishlist.insteadOf(price.now, price.before) : price.now) : free && !soon ? say.wishlist.free : null,
    sale && price.ends ? ending(price.ends, settings.clock24) : null,
    soon ? say.wishlist.soon : price || free ? null : subscription ? say.wishlist.onlyWith(subscription === "Subscription" ? null : subscription) : say.wishlist.notSold,
    soon && expected(soon),
    !sale && released !== null ? say.wishlist.released(day(released)) : null,
  ];
  return parts.filter(Boolean).join(" · ");
}
