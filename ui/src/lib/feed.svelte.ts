// The feed under the home row: the cards (made by src-tauri/src/feed.rs), when
// they are made anew, and what each says.

import { finds } from "../scenes";
import { api } from "./api";
import { ago } from "./format";
import { settings, type Settings } from "./settings.svelte";
import type { FeedCard, Game, GameId, Wished } from "./types";
import { asGame, onSale, readWishlist } from "./wishlist.svelte";

/** The last card: the way to the whole wishlist. `top`: what the player wants most. */
interface WishlistCard {
  kind: "wishlist";
  key: "wishlist";
  count: number;
  sales: number;
  top: Wished[];
}

export type ShownCard = FeedCard | WishlistCard;

/** A card with the game it is about (a wished one only as far as the store tells of it). */
export interface FeedItem {
  card: ShownCard;
  game: Game;
  /** The player's own: not one only wished for. */
  own: boolean;
}

/** The setting that turns each kind of card on, and what the Rust side calls the kind. */
export const FEED_KINDS = {
  feedWishlist: "wishlist",
  feedMilestones: "milestone",
  feedMemories: "memory",
  feedAlmost: "almost",
  feedUpdates: "update",
  feedWeek: "week",
} as const satisfies Partial<Record<keyof Settings, string>>;

/** The kinds the user turned off; every one of them without the feed. */
const off = $derived(
  (Object.keys(FEED_KINDS) as (keyof typeof FEED_KINDS)[]).filter((key) => !settings.feed || !settings[key]).map((key) => FEED_KINDS[key]),
);

let cards = $state.raw<FeedCard[]>([]);
let wishes = $state<number | null>(null);

export const feed = {
  get cards() {
    return cards;
  },
  /** How many games are on the wishlist, once it was read (none may mean that it is private). */
  get wishes() {
    return wishes;
  },
  /** Changes whenever other kinds are to be shown. */
  get off() {
    return off.join();
  },
};

type Answer = Awaited<ReturnType<typeof api.feed>>;

/** Shows what `asked` answers, unless other kinds were chosen meanwhile. Throws what it throws. */
async function ask(asked: (off: string[]) => Promise<Answer>): Promise<Answer> {
  const kinds = feed.off;
  const answer = await asked(off);
  if (kinds === feed.off) show(answer);
  return answer;
}

function show(answer: Answer) {
  // Most of the time nothing is new, and then nothing on screen is touched.
  if (JSON.stringify(answer.cards) !== JSON.stringify(cards)) cards = answer.cards;
  wishes = answer.wishes;
}

/** Made anew this long after avalon is up, so nothing it does is felt... */
const SOON_MS = 2500;
/** ...again this long after it could not be... */
const RETRY_MS = 2 * 60 * 1000;
/** ...and this often while it stays so, and just after midnight: a new day has news of its own. */
const FRESH_MS = 6 * 60 * 60 * 1000;
let due = 0;

/** Something has changed (a game was played, another kind is wanted): it is made anew soon. */
export function feedIsOld(): void {
  due = 0;
}

/** Shows the feed as it was left: it is there with the home screen. The very first time there is none to
    show, so it is made at once, while avalon is still waking. */
export async function readFeed(): Promise<void> {
  // What cannot be read only leaves the feed as it is.
  const answer = await ask(api.feed).catch(() => null);
  if (answer && answer.cards.length === 0 && answer.wishes === null) await renew();
}

/** Makes it anew. Its answer is shown whenever it comes, also when avalon has stepped aside meanwhile. */
async function renew(): Promise<void> {
  due = Math.min(Date.now() + FRESH_MS, new Date().setHours(24, 1, 0, 0));
  try {
    await ask(api.feedRenew);
    if (settings.feed && settings.feedWishlist) await readWishlist();
  } catch {
    due = Date.now() + RETRY_MS;
  }
}

/** Keeps it fresh; returns the function that stops. */
export function keepFeed(): () => void {
  let timer: ReturnType<typeof setTimeout>;
  let stopped = false;
  const next = () => {
    timer = setTimeout(async () => {
      await renew();
      if (!stopped) next();
    }, Math.max(due - Date.now(), SOON_MS));
  };
  next();
  return () => {
    stopped = true;
    clearTimeout(timer);
  };
}

/** Each card with its game; one whose game is not there (hidden since, or merged into another, which tells its news)
    is left out. Where there is news, the way to the wishlist ends it. */
export function feedItems(cards: FeedCard[], games: Map<GameId, Game>, wished: Wished[] | null): FeedItem[] {
  const joined = new Map([...games.values()].flatMap((game) => game.merged.map((id) => [id, game] as const)));
  const items = cards.flatMap((card): FeedItem[] => {
    if (card.kind === "sale" || card.kind === "release") return [{ card, game: asGame(card.wished), own: false }];
    const game =
      card.kind === "recap"
        ? card.games.map(({ game }) => joined.get(game) ?? games.get(game)).find((game) => game !== undefined)
        : joined.has(card.game) ? undefined : games.get(card.game);
    return game ? [{ card, game, own: true }] : [];
  });
  if (items.length > 0 && wished && wished.length > 0 && settings.feedWishlist) {
    const card: WishlistCard = { kind: "wishlist", key: "wishlist", count: wished.length, sales: wished.filter(onSale).length, top: wished.slice(0, 8) };
    items.push({ card, game: asGame(wished[0]), own: false });
  }
  return items;
}

/** How long ago pictures were taken: its number, and what it counts. */
export function agoOf(months: number): { count: number; unit: string } {
  const [count, unit] = months >= 12 ? [months / 12, "year"] : [months, "month"];
  return { count, unit: count === 1 ? unit : `${unit}s` };
}

/** What kind of news it is, in its corner. */
export function labelOf(card: ShownCard): string {
  switch (card.kind) {
    case "wishlist":
      return "Wishlist";
    case "sale":
    case "release":
      return "From your wishlist";
    case "milestone":
      return "Milestone";
    case "memory":
      return card.exact ? "On this day" : "Around this day";
    case "pictures":
      return card.months === 12 ? "This time last year" : "From your screenshots";
    case "almost":
      return "Almost perfect";
    case "update":
      return `Updated ${ago(card.at)}`;
    case "recap":
      return card.year ? "Your year" : "Last week";
  }
}

const count = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;

/** The news in a sentence, over the cards. */
export function headlineOf({ card, game: { title } }: FeedItem): string {
  switch (card.kind) {
    case "wishlist":
      return "Everything on your wishlist";
    case "sale":
      return `${title} is ${card.wished.price?.percent}% off${card.lowest ? ", the lowest avalon has seen" : ""}`;
    case "release":
      return `${title} is out`;
    case "milestone":
      return card.hours === null ? `Every achievement in ${title}` : `${card.hours} hours in ${title}`;
    case "memory":
      return `${card.years === 1 ? "A year" : `${card.years} years`} ago ${card.exact ? "today" : "this week"}`;
    case "pictures": {
      if (card.months === 12) return `This time last year in ${title}`;
      const { count, unit } = agoOf(card.months);
      return `${count === 1 ? `A ${unit}` : `${count} ${unit}`} ago in ${title}`;
    }
    case "almost":
      return `${count(card.left.length, "achievement")} left in ${title}`;
    case "update":
      return `What changed in ${title}`;
    case "recap":
      return card.year ? `Your ${card.date.slice(0, 4)}` : "Your week";
  }
}

/** What A does with it. */
export function actionOf(card: ShownCard): string {
  switch (card.kind) {
    case "wishlist":
      return "Open";
    case "sale":
    case "release":
      return "Open in Steam store";
    case "milestone":
      return finds ? "Find it in space" : "Open";
    case "memory":
      return card.screenshots.length > 0 ? "See that day" : "Open";
    case "pictures":
      return "See that day";
    case "almost":
      return "Show what is left";
    case "update":
      return "Read patch notes";
    case "recap":
      return card.year ? "See the year" : "See the week";
  }
}

