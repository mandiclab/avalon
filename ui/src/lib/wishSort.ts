// The orders the wishlist's screen can be in (wishlist.svelte.ts).

export const WISH_SORTS = ["discount", "cheapest", "dearest", "newest", "name", "own"] as const;
export type WishSort = (typeof WISH_SORTS)[number];

export const WISH_SORT_NAMES: Record<WishSort, string> = {
  discount: "Biggest discount",
  cheapest: "Lowest price",
  dearest: "Highest price",
  newest: "Newest",
  name: "A to Z",
  own: "Your order",
};

export const isWishSort = (value: unknown): value is WishSort => (WISH_SORTS as readonly unknown[]).includes(value);
