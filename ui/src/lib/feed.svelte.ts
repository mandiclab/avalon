// The feed under the home row: the cards (made by src-tauri/src/feed.rs, and
// media/feedCard.ts), when they are made anew, and what each says.

import { finds } from "../scenes";
import { api } from "./api";
import { ago } from "./format";
import { say } from "./lang";
import { saw, seenEnough, seriesAsGame, seriesCard, type SeriesCard } from "./media/feedCard";
import { begun, episodeName, library, nameOf, readAgain } from "./media/library.svelte";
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

export type ShownCard = FeedCard | WishlistCard | SeriesCard;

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

/** Whether series are in it. */
const withSeries = () => settings.feed && settings.feedSeries;

/** The kinds the user turned off; every one of them without the feed. */
const off = $derived(
  (Object.keys(FEED_KINDS) as (keyof typeof FEED_KINDS)[]).filter((key) => !settings.feed || !settings[key]).map((key) => FEED_KINDS[key]),
);

let cards = $state.raw<FeedCard[]>([]);
let wishes = $state<number | null>(null);
/** Goes up each time the feed is made anew: another day has another idea. */
let made = $state(0);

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
  /** That about a series, when there is one. */
  get series() {
    void made;
    return withSeries() && library.all ? seriesCard(library.all, seenEnough()) : null;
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
    if (withSeries()) await readSeries();
    made++;
  } catch {
    due = Date.now() + RETRY_MS;
  }
}

/** What is known of the user's films and series, for their card. Their folders are not gone through. */
export async function readSeries(): Promise<void> {
  if (withSeries()) await readAgain().catch(() => {});
}

/** The user has looked at a card. */
export function sawCard({ kind, key }: ShownCard): void {
  if (kind === "series") saw(key);
  else if (kind !== "wishlist") api.feedSaw(key).catch(() => {});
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
    is left out. The series comes second, and where there is news, the way to the wishlist ends it. */
export function feedItems(cards: FeedCard[], games: Map<GameId, Game>, wished: Wished[] | null, series: SeriesCard | null): FeedItem[] {
  const joined = new Map([...games.values()].flatMap((game) => game.merged.map((id) => [id, game] as const)));
  const items = cards.flatMap((card): FeedItem[] => {
    if (card.kind === "sale" || card.kind === "release") return [{ card, game: asGame(card.wished), own: false }];
    const game =
      card.kind === "recap"
        ? card.games.map(({ game }) => joined.get(game) ?? games.get(game)).find((game) => game !== undefined)
        : joined.has(card.game) ? undefined : games.get(card.game);
    return game ? [{ card, game, own: true }] : [];
  });
  if (series) items.splice(1, 0, { card: series, game: seriesAsGame(series.series), own: false });
  if (items.length > 0 && wished && wished.length > 0 && settings.feedWishlist) {
    const card: WishlistCard = { kind: "wishlist", key: "wishlist", count: wished.length, sales: wished.filter(onSale).length, top: wished.slice(0, 8) };
    items.push({ card, game: asGame(wished[0]), own: false });
  }
  return items;
}

/** What kind of news it is, in its corner. */
export function labelOf(card: ShownCard): string {
  switch (card.kind) {
    case "wishlist":
      return say.places.wishlist;
    case "series":
      return !card.seen ? (card.fresh ? say.feed.newSeries : say.feed.fromSeries) : begun(card.episode.watched) ? say.feed.goesOn : say.film.nextEpisode;
    case "sale":
    case "release":
      return say.feed.fromWishlist;
    case "milestone":
      return say.feed.milestone;
    case "memory":
      return card.exact ? say.feed.thisDay : say.feed.aroundThisDay;
    case "pictures":
      return card.months === 12 ? say.feed.lastYear : say.feed.fromScreenshots;
    case "almost":
      return say.feed.almost;
    case "update":
      return say.feed.updated(ago(card.at));
    case "recap":
      return card.year ? say.feed.yourYear : say.feed.lastWeek;
  }
}

/** The news in a sentence, over the cards. */
export function headlineOf({ card, game: { title } }: FeedItem): string {
  switch (card.kind) {
    case "wishlist":
      return say.feed.wishlist;
    case "series":
      return card.seen ? say.feed.nextIn(nameOf(card.series), episodeName(card.episode)) : say.feed.idea(nameOf(card.series));
    case "sale":
      return say.feed.sale(title, card.wished.price?.percent ?? 0, card.lowest);
    case "release":
      return say.feed.release(title);
    case "milestone":
      return card.hours === null ? say.feed.everyAchievement(title) : say.feed.hours(card.hours, title);
    case "memory":
      return say.feed.memory(card.years, card.exact);
    case "pictures":
      return card.months === 12 ? say.feed.picturesLastYear(title) : say.feed.pictures(card.months, title);
    case "almost":
      return say.feed.leftIn(card.left.length, title);
    case "update":
      return say.feed.changedIn(title);
    case "recap":
      return card.year ? say.feed.yearOf(card.date.slice(0, 4)) : say.feed.week;
  }
}

/** What A does with it. */
export function actionOf(card: ShownCard): string {
  switch (card.kind) {
    case "wishlist":
      return say.common.open;
    case "series":
      return card.seen ? say.feed.watch : say.common.open;
    case "sale":
    case "release":
      return say.wishlist.inStore;
    case "milestone":
      return finds ? say.feed.find : say.common.open;
    case "memory":
      return card.screenshots.length > 0 ? say.feed.seeDay : say.common.open;
    case "pictures":
      return say.feed.seeDay;
    case "almost":
      return say.feed.showLeft;
    case "update":
      return say.feed.readNotes;
    case "recap":
      return card.year ? say.feed.seeYear : say.feed.seeWeek;
  }
}

