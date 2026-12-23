// The orders the wishlist's screen can be in (wishlist.svelte.ts).

import { say } from "./lang";

export const WISH_SORTS = ["discount", "cheapest", "dearest", "newest", "name", "own"] as const;
export type WishSort = (typeof WISH_SORTS)[number];

export const WISH_SORT_NAMES: Record<WishSort, string> = {
  discount: say.wishlist.discount,
  cheapest: say.wishlist.cheapest,
  dearest: say.wishlist.dearest,
  newest: say.wishlist.newest,
  name: say.common.aToZ,
  own: say.wishlist.own,
};

export const isWishSort = (value: unknown): value is WishSort => (WISH_SORTS as readonly unknown[]).includes(value);
