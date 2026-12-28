// The feed's one card about series, out of the user's own folders only: where
// one that is being watched goes on, or else one not begun yet. Made from what
// avalon knows already; the disks are not gone through for it.

import type { Game } from "../types";
import { inProgress, lastWatched, nameOf, upNext, type Episode, type Library, type Series } from "./library.svelte";

export interface SeriesCard {
  kind: "series";
  key: string;
  series: Series;
  season: number;
  episode: Episode;
  /** How many of the season's episodes were seen, one after another; null: the series is not begun, it is only an idea. */
  seen: boolean[] | null;
  /** Came into the folders lately. */
  fresh: boolean;
}

const DAY_S = 24 * 60 * 60;
/** Left for longer than this, nobody is asked about it. */
const GOING_ON_S = 45 * DAY_S;
const FRESH_S = 14 * DAY_S;

/** `was`: what was seen in the feed on enough days, by key. */
export function seriesCard({ series, sources }: Library, was: (key: string) => boolean): SeriesCard | null {
  const now = Date.now() / 1000;
  const within = (path: string) => sources.some((source) => source.here && source.kind === "series" && path.startsWith(source.path));
  // Only what can be played now.
  const there = series.filter(({ seasons }) => within(seasons[0]?.episodes[0]?.path ?? ""));

  const going = there.filter((one) => inProgress(one) && now - lastWatched(one) < GOING_ON_S).sort((a, b) => lastWatched(b) - lastWatched(a));
  for (const one of going) {
    const next = upNext(one);
    const { number, episodes } = one.seasons[next.season];
    const episode = episodes[next.episode];
    const key = `series ${episode.path}`;
    if (!was(key)) return { kind: "series", key, series: one, season: number, episode, seen: episodes.map(({ watched }) => watched?.seen ?? false), fresh: false };
  }
  if (going.length > 0) return null;

  // One a day, those that came lately first.
  const ideas = there.filter((one) => lastWatched(one) === 0 && !was(ideaKey(one))).sort((a, b) => a.id.localeCompare(b.id));
  const fresh = ideas.filter(({ added }) => now - added < FRESH_S);
  const from = fresh.length > 0 ? fresh : ideas;
  const one = from[Math.floor((now - new Date().getTimezoneOffset() * 60) / DAY_S) % from.length];
  if (!one) return null;
  const { number, episodes } = one.seasons.find(({ number }) => number > 0) ?? one.seasons[0];
  return { kind: "series", key: ideaKey(one), series: one, season: number, episode: episodes[0], seen: null, fresh: fresh.length > 0 };
}

const ideaKey = ({ id }: Series) => `series ${id}`;

/** A series as the feed's cards take a game: its name and pictures. */
export const seriesAsGame = (series: Series): Game => ({
  id: ideaKey(series),
  title: nameOf(series),
  ownTitle: null,
  artwork: { cover: series.poster, hero: series.background, logo: series.about?.logo ? [{ kind: "url", value: series.about.logo }] : [], custom: false },
  lastPlayed: null,
  playtime: null,
  recent: null,
  achievements: null,
  merged: [],
  versions: [],
  plays: null,
  installed: false,
});

// Seen on three days it goes, as every other card does; those the Rust side
// makes are counted there.
const KEY = "avalon.feed.series";
const DAYS = 3;
/** So many are remembered: the oldest are long gone from the feed. */
const KEPT = 200;

type Seen = Record<string, string[]>;
const today = () => new Date().toDateString();

function read(): Seen {
  try {
    return JSON.parse(localStorage.getItem(KEY) ?? "{}") ?? {};
  } catch {
    return {};
  }
}

/** It was looked at today. */
export function saw(key: string): void {
  const { [key]: days = [], ...others } = read();
  if (days.includes(today())) return;
  localStorage.setItem(KEY, JSON.stringify(Object.fromEntries([...Object.entries(others), [key, [...days, today()]]].slice(-KEPT))));
}

/** Tells which were seen on days enough before today. */
export function seenEnough(): (key: string) => boolean {
  const seen = read();
  return (key) => (seen[key]?.filter((day) => day !== today()).length ?? 0) >= DAYS;
}
