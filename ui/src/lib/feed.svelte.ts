// The feed under the home row: the cards (made by src-tauri/src/feed.rs), when
// they are made anew, and what each says.

import { finds } from "../scenes";
import { api } from "./api";
import { ago, clock, day } from "./format";
import { settings, type Settings } from "./settings.svelte";
import type { FeedCard, Game, GameId } from "./types";

/** A card with the game it is about (a wished one only as far as the store tells of it). */
export interface FeedItem {
  card: FeedCard;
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

function show(answer: Awaited<ReturnType<typeof api.feed>>) {
  // Most of the time nothing is new, and then nothing on screen is touched.
  if (JSON.stringify(answer.cards) !== JSON.stringify(cards)) cards = answer.cards;
  wishes = answer.wishes;
}

/** Made anew this long after avalon is up, so nothing it does is felt... */
const SOON_MS = 2500;
/** ...and this often while it stays so, and just after midnight: a new day has news of its own. */
const FRESH_MS = 6 * 60 * 60 * 1000;
let due = 0;

/** Something has changed (a game was played, another kind is wanted): it is made anew soon. */
export function feedIsOld(): void {
  due = 0;
}

/** Shows the feed as it was left: it is there with the home screen. */
export function readFeed(): void {
  const asked = off;
  // What cannot be read only leaves the feed as it is.
  api.feed(asked).then((answer) => asked === off && show(answer), () => {});
}

/** Keeps it fresh; returns the function that stops. */
export function keepFeed(): () => void {
  let timer: ReturnType<typeof setTimeout>;
  let stopped = false;
  const next = () => {
    timer = setTimeout(async () => {
      const midnight = new Date().setHours(24, 1, 0, 0);
      due = Math.min(Date.now() + FRESH_MS, midnight);
      await api.feedRenew(off).then((answer) => !stopped && show(answer), () => {});
      if (!stopped) next();
    }, Math.max(due - Date.now(), SOON_MS));
  };
  next();
  return () => {
    stopped = true;
    clearTimeout(timer);
  };
}

/** Each card with its game; one whose game is not there (hidden since) is left out. */
export function feedItems(cards: FeedCard[], games: Map<GameId, Game>): FeedItem[] {
  return cards.flatMap((card): FeedItem[] => {
    if (card.kind === "sale" || card.kind === "release") return [{ card, game: asGame(card.wished), own: false }];
    const ids = card.kind === "recap" ? card.games.map(({ game }) => game) : [card.game];
    const game = ids.map((id) => games.get(id)).find((game) => game !== undefined);
    return game ? [{ card, game, own: true }] : [];
  });
}

const asGame = ({ game, title, artwork }: { game: GameId; title: string; artwork: Game["artwork"] }): Game => ({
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

/** What kind of news it is, in its corner. */
export function labelOf(card: FeedCard): string {
  switch (card.kind) {
    case "sale":
    case "release":
      return "From your wishlist";
    case "milestone":
      return "Milestone";
    case "memory":
      return card.exact ? "On this day" : "Around this day";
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
    case "sale":
      return `${title} is ${card.wished.price?.percent}% off${card.lowest ? ", the lowest avalon has seen" : ""}`;
    case "release":
      return `${title} is out`;
    case "milestone":
      return card.hours === null ? `Every achievement in ${title}` : `${card.hours} hours in ${title}`;
    case "memory":
      return `${card.years === 1 ? "A year" : `${card.years} years`} ago ${card.exact ? "today" : "this week"}`;
    case "almost":
      return `${count(card.left.length, "achievement")} left in ${title}`;
    case "update":
      return `What changed in ${title}`;
    case "recap":
      return card.year ? `Your ${card.date.slice(0, 4)}` : "Your week";
  }
}

/** What A does with it. */
export function actionOf(card: FeedCard): string {
  switch (card.kind) {
    case "sale":
    case "release":
      return "Open in Steam store";
    case "milestone":
      return finds ? "Find it in space" : "Open";
    case "memory":
      return card.screenshots.length > 0 ? "See that day" : "Open";
    case "almost":
      return "Show what is left";
    case "update":
      return "Read patch notes";
    case "recap":
      return card.year ? "See the year" : "See the week";
  }
}

/** When something ends: "Ends today at 19:00", "Ends tomorrow", "Ends 5 Jan". */
export function ending(at: number): string {
  const end = new Date(at * 1000);
  const days = Math.round((new Date(end).setHours(0, 0, 0, 0) - new Date().setHours(0, 0, 0, 0)) / 86_400_000);
  if (days <= 0) return `Ends today at ${clock(end, settings.clock24)}`;
  if (days === 1) return "Ends tomorrow";
  return `Ends ${day(at).replace(/ \d{4}$/, "")}`;
}

