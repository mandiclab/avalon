// Going along what plays, on the line of its player: the line goes at once, and
// what plays follows when that rests. Told of every step a site would stutter,
// and it may be a while before it says where it is now.

import { positionNow, type Moment } from "./media.svelte";
import type { Player } from "./players.svelte";

/** One press goes this far (s), and as far in something long. */
const STEP_S = 5;
const LONG_STEP_S = 10;
const LONG_S = 15 * 60;
/** Held on, after so many steps each is a part of the whole: a film is gone through as soon as a song. */
const HELD = 8;
const HELD_PART = 1 / 60;
/** Steps nearer than this are one press held. */
const HELD_MS = 180;
const RESTS_MS = 260;
/** It is shown where it was sent until it has had the time to say so itself. */
const LANDS_MS = 900;

interface Going {
  id: Player["id"];
  duration: number;
  to: number;
  seek: (to: number) => void;
  /** When what plays was sent there (performance.now()); null: the line alone has gone. */
  sent: number | null;
}

let going = $state.raw<Going | null>(null);
let timer = 0;
let steps = 0;
let last = -Infinity;

const goingOf = ({ id, moment }: Player) => (going?.id === id && going.duration === moment.duration ? going : null);

/** What the line of a player shows. */
export function shownMoment(player: Player): Moment {
  const mine = goingOf(player);
  if (!mine) return player.moment;
  return { position: mine.to, duration: mine.duration, playing: mine.sent !== null && player.moment.playing, at: mine.sent ?? performance.now() };
}

/** To there, 0 to 1 of the whole. False: it cannot be gone along. */
export const seekTo = (player: Player, part: number) => go(player, part * (player.moment.duration ?? 0));

/** A step on or back; one after another they grow. False: there is nowhere further to go. */
export function seekBy(player: Player, way: 1 | -1): boolean {
  const { duration } = player.moment;
  if (!duration) return false;
  const now = performance.now();
  steps = now - last < HELD_MS ? steps + 1 : 0;
  last = now;
  const step = duration > LONG_S ? LONG_STEP_S : STEP_S;
  const from = positionNow(shownMoment(player));
  if (way < 0 ? from <= 0 : from >= duration - 1) return false;
  return go(player, from + way * (steps < HELD ? step : Math.max(step, duration * HELD_PART)));
}

function go({ id, moment: { duration }, seek }: Player, to: number): boolean {
  if (!duration || !seek) return false;
  // Never quite to its end: that would be the next one.
  going = { id, duration, to: Math.min(Math.max(to, 0), duration - 1), seek, sent: null };
  clearTimeout(timer);
  timer = window.setTimeout(land, RESTS_MS);
  return true;
}

/** What plays goes where its line has. */
export function land(): void {
  if (!going || going.sent !== null) return;
  clearTimeout(timer);
  going = { ...going, sent: performance.now() };
  going.seek(going.to);
  timer = window.setTimeout(() => (going = null), LANDS_MS);
}
