// The touchpad everywhere in avalon, as on a laptop: a finger brings the same
// pearl there is over the web pages (browser/Cursor.svelte), what it comes to
// is chosen, a tap or a press is A there, and two fingers take what is under
// them along. Each controller has its own. The D-pad and the sticks put it away.
//
// A view says what of it can be pointed at (`takeSpots`): those have
// `data-spot`, and a name that is told back. What wants the touchpad for
// something of its own (a web page, a film) takes it instead (input/pad.ts).
//
// A touchpad sleeps until it is pressed, and again where it was not used to go
// to (crates/avalon-pads, wake.rs); asleep, nothing of it comes here.
//
// Under a finger the view stays where it is: it scrolls by two fingers alone
// (`Led`), and goes back to what is chosen once the buttons are used again.

import { act, comesFirst, ownPlace, reach } from "./cursors.svelte";
import { emit, isDirection, listener, watchActions, type Action } from "./input/actions";
import { input } from "./input/device.svelte";
import { answerTouch } from "./input/pad";
import { Stir } from "./input/stir";

export interface Spots {
  /** All that can be pointed at is in here. */
  root?: () => HTMLElement | null | undefined;
  /** What is chosen now: the pearl comes up on it. */
  here?: () => string | null | undefined;
  /** The pearl came onto it. */
  choose?: (spot: string) => void;
  /** Tapped or pressed; true: that was all. Otherwise it is A. */
  press?: (spot: string) => boolean | void;
  /** A slider in it (`data-slide`) taken there, 0 to 1. */
  slide?: (spot: string, part: number) => void;
  /** Two fingers: it is to go this far on, in px. */
  scroll?: (x: number, y: number) => void;
  /** One finger takes it along, with no pearl, in px; then a tap does nothing, but for `taps`: it is A. */
  drag?: (x: number, y: number) => void;
  taps?: boolean;
  /** Where it has been scrolled to by fingers. */
  led?: Led | Led[];
  /** Pressed beside all of it, it closes. */
  outside?: boolean;
  /** Something is carried: what is chosen is where it goes. */
  carries?: () => boolean;
}

/** How far a view is scrolled while fingers lead it, in its own measure; null: it follows what is chosen. */
export class Led {
  at = $state<number | null>(null);
  #natural: () => number;
  #most: () => number;

  /** `natural`: where it stands for what is chosen; `most`: as far as it goes. */
  constructor(natural: () => number, most: () => number) {
    this.#natural = natural;
    this.#most = most;
  }

  /** With the buttons it may stand further than fingers would take it: it stays there until they take it back. */
  #beyond = 0;
  #within = (at: number) => Math.min(Math.max(at, 0), Math.max(this.#most(), this.#beyond, 0));

  /** Where it is to stand. */
  get now(): number {
    return this.at === null ? this.#natural() : this.#within(this.at);
  }

  hold = () => {
    if (this.at !== null) return;
    this.#beyond = this.at = this.#natural();
  };

  free = () => {
    this.at = null;
  };

  by = (much: number) => {
    if (much === 0) return;
    this.hold();
    this.at = this.#within(this.at! + much);
    this.#beyond = Math.min(this.#beyond, this.at);
  };
}

/** What two fingers do where there is nothing to slide but steps: one each time they have gone far enough. */
export class Steps {
  #gone = 0;
  #last = -Infinity;
  #stepped = -Infinity;
  #may = true;
  #step: (by: 1 | -1) => void;
  #once: boolean;

  /** `once`: one step for one go of the fingers, however far it is. */
  constructor(step: (by: 1 | -1) => void, once = false) {
    this.#step = step;
    this.#once = once;
  }

  /** In px. `may`: only where it holds as the fingers begin (at the top, to go out of it). */
  by = (px: number, may = true) => {
    const much = px / innerHeight;
    const now = performance.now();
    if (now - this.#last > PAUSE_MS) [this.#gone, this.#stepped, this.#may] = [0, -Infinity, may];
    this.#last = now;
    if (!this.#may || (this.#once && this.#stepped > 0)) return;
    if (Math.sign(much) !== Math.sign(this.#gone)) this.#gone = 0;
    this.#gone += much;
    if (Math.abs(this.#gone) < STEP_VH || now - this.#stepped < STEP_MS) return;
    this.#stepped = now;
    this.#gone = 0;
    this.#step(much > 0 ? 1 : -1);
  };
}
/** The fingers have stopped, and begin anew. */
const PAUSE_MS = 180;
const STEP_VH = 0.22;
const STEP_MS = 230;

/** As if its button was pressed. */
export const go = emit;

const taps = new WeakMap<Element, () => void>();
/** Something small that a tap or a press does something of its own on: a tab's name, a colour (`{@attach tappable(…)}`). Coming onto it chooses nothing. */
export const tappable = (run: () => void) => (node: HTMLElement | SVGElement) => {
  node.dataset.tap = "";
  taps.set(node, run);
};

/** What a long list (media/Rows.svelte) lets be done to it. */
export interface List {
  root: () => HTMLElement;
  chosen: () => number;
  scroll: (px: number) => void;
  led: Led;
}

/** A finger on such a list, and on what is beside it in `root`. */
export const listSpots = (list: () => List | undefined, choose: (row: number) => void): Spots => ({
  root: () => list()?.root(),
  here: () => `${list()?.chosen()}`,
  choose: (spot) => choose(Number(spot)),
  scroll: (_, y) => list()?.scroll(y),
  get led() {
    return list()?.led;
  },
});

const taken: { spots: Spots; by: ReturnType<typeof listener> }[] = [];

/** Lets fingers point in a view, for as long as the actions are its. Taken by whoever gets the actions, right after; returns the function that ends it. */
export function takeSpots(spots: Spots): () => void {
  const entry = { spots, by: listener() };
  taken.push(entry);
  return () => {
    const index = taken.indexOf(entry);
    if (index !== -1) taken.splice(index, 1);
  };
}

const spotsOf = (by: ReturnType<typeof listener>) => taken.findLast((entry) => entry.by === by)?.spots ?? null;
const spotsNow = () => spotsOf(listener());
const ledOf = ({ led }: Spots) => (Array.isArray(led) ? led : led ? [led] : []);

/** A finger across the whole touchpad, neither slow nor quick, in screen heights; and two of them, scrolling. As over the web pages. */
const SLIDE = 1.5;
const SLIDE_SCROLLS = 1.7;
/** Left alone this long it goes, but a tap still counts. */
const REST_MS = 3500;
/** How long a tap is seen pressing. */
const TAP_MS = 90;
/** Two fingers have stopped: what is under the pearl now is chosen. */
const SETTLED_MS = 160;
/** What is chosen only by staying on it (`data-stay`): on the way elsewhere it is passed. */
const STAY_MS = 130;
/** This near (vh) it is still on it: there are gaps between things. */
const NEAR_VH = 1;

export class Pearl {
  id: number;
  awake = $state(false);
  held = $state(false);
  /** It is on something. */
  on = $state(false);
  element = $state<HTMLElement>();
  x = innerWidth / 2;
  y = innerHeight / 2;
  /** The buttons were used since: it comes up anew on what is chosen. */
  lost = true;
  /** Which view it was last moved in, and what it was on there. */
  within: Spots | null = null;
  at: string | null = null;
  /** The slider it holds. */
  holds: { spot: string; track: HTMLElement } | null = null;
  #sleep = 0;
  stay = 0;
  #stir = new Stir();

  constructor(id: number) {
    this.id = id;
  }

  place = () => {
    if (this.element) this.element.style.transform = `translate(${this.x}px, ${this.y}px)`;
  };

  put(x: number, y: number) {
    this.x = Math.min(Math.max(x, 0), innerWidth - 1);
    this.y = Math.min(Math.max(y, 0), innerHeight - 1);
    this.place();
  }

  /** Whether a finger means to move it. */
  stirs(x: number, y: number): boolean {
    return this.awake || this.#stir.by(x, y);
  }

  wake() {
    this.awake = true;
    clearTimeout(this.#sleep);
    this.#sleep = window.setTimeout(() => (this.awake = this.held), REST_MS);
  }

  hide() {
    clearTimeout(this.#sleep);
    clearTimeout(this.stay);
    this.awake = this.held = this.on = false;
    this.holds = null;
    this.lost = true;
  }
}

let all = $state.raw<Pearl[]>([]);
export const pearls = {
  get all() {
    return all;
  },
};

function pearlOf(id: number): Pearl {
  const known = all.find((pearl) => pearl.id === id);
  if (known) return known;
  const pearl = new Pearl(id);
  all = [...all, pearl];
  return pearl;
}

const spotIn = (spots: Spots, name: string) => spots.root?.()?.querySelector<HTMLElement>(`[data-spot="${CSS.escape(name)}"]`) ?? null;

/** Brings the pearl up. Where the buttons were used last, or another screen has come while it was gone, it is on what is chosen. */
function summon(id: number, spots: Spots): Pearl {
  const pearl = pearlOf(id);
  if (pearl.lost || (!pearl.awake && pearl.within !== spots)) {
    const chosen = ownPlace(id) ?? spots.here?.();
    const rect = chosen !== null && chosen !== undefined ? spotIn(spots, chosen)?.getBoundingClientRect() : undefined;
    if (rect && rect.right > 0 && rect.left < innerWidth && rect.bottom > 0 && rect.top < innerHeight) {
      // In a long row on its left part, over the words, and never beyond the screen.
      const middle = rect.left + Math.min(rect.width / 2, innerHeight * 0.3);
      pearl.put(middle, rect.top + rect.height / 2);
    } else if (pearl.lost) pearl.put(innerWidth / 2, innerHeight / 2);
    pearl.at = chosen ?? null;
    pearl.on = rect !== undefined;
    pearl.lost = false;
    pearl.within = spots;
  } else if (pearl.within !== spots) {
    pearl.at = null;
    pearl.within = spots;
  }
  pearl.wake();
  return pearl;
}

/** What it is on. */
function under(pearl: Pearl, spots: Spots): HTMLElement | null {
  const root = spots.root?.();
  const near = (innerHeight * NEAR_VH) / 100;
  for (const [x, y] of [[0, 0], [-near, 0], [near, 0], [0, -near], [0, near]]) {
    const found = document.elementFromPoint(pearl.x + x, pearl.y + y)?.closest<HTMLElement>("[data-spot], [data-tap]");
    // Under an open panel nothing answers.
    if (found && (root?.contains(found) || (found.dataset.tap !== undefined && !spots.outside))) return found;
  }
  return null;
}

/** When the others have made room for what is carried. */
let roomAt = 0;
const ROOM_MS = 300;

/** Chooses what the pearl is on. `sure`: at once, whatever it is. */
function point(pearl: Pearl, spots: Spots, sure = false): HTMLElement | null {
  const found = under(pearl, spots);
  const spot = found?.closest<HTMLElement>("[data-spot]");
  const name = spot && spots.root?.()?.contains(spot) ? spot.dataset.spot! : null;
  pearl.on = found !== null;
  if (name === pearl.at && !sure) return found;
  clearTimeout(pearl.stay);
  pearl.at = name;
  if (name === null) return found;
  const choose = () => {
    if (reach(pearl.id, name)) return;
    if (spots.carries?.() && spots.here?.() !== name) {
      // The others are still making room, and pass under the pearl: it looks again when they have.
      const left = roomAt - performance.now();
      if (left > 0) {
        pearl.stay = window.setTimeout(() => {
          pearl.at = null;
          if (spotsNow() === spots && pearl.within === spots && !pearl.lost) point(pearl, spots);
        }, left);
        return;
      }
      roomAt = performance.now() + ROOM_MS;
    }
    ledOf(spots).forEach((led) => led.hold());
    if (spots.here?.() !== name) spots.choose?.(name);
  };
  if (sure || spot!.dataset.stay === undefined) choose();
  else pearl.stay = window.setTimeout(() => pearl.at === name && spotsNow() === spots && choose(), STAY_MS);
  return found;
}

// What fingers did is answered with the pictures: where the pearl is is looked up once for each.
const moved = new Set<Pearl>();
let scrolled = { x: 0, y: 0 };
let scrolling: { id: number; spots: Spots } | null = null;
let asked = false;
let settling = 0;
/** What the fingers that scroll now began in, and when they last moved: what opens under them is not theirs. */
let began: { spots: Spots; last: number } | null = null;

function ask() {
  if (asked) return;
  asked = true;
  requestAnimationFrame(() => {
    asked = false;
    flush();
  });
}

function flush() {
  const spots = spotsNow();
  if (scrolling && scrolling.spots === spots) spots.scroll?.(scrolled.x, scrolled.y);
  scrolling = null;
  scrolled = { x: 0, y: 0 };
  for (const pearl of moved) {
    if (!spots || pearl.within !== spots || pearl.lost) continue;
    if (pearl.holds) slideTo(pearl, spots);
    else point(pearl, spots);
  }
  moved.clear();
}

/** The slider it holds goes where it is. */
function slideTo(pearl: Pearl, spots: Spots) {
  const { spot, track } = pearl.holds!;
  const { left, width } = track.getBoundingClientRect();
  spots.slide?.(spot, Math.min(Math.max((pearl.x - left) / width, 0), 1));
}

function fire(pearl: Pearl, spots: Spots, hold: boolean) {
  pearl.wake();
  const found = point(pearl, spots, true);
  const spot = pearl.at;
  const own = found && taps.get(found);
  if (own) return own();
  if (!found || spot === null) {
    if (spots.outside && !spots.root?.()?.contains(document.elementFromPoint(pearl.x, pearl.y)?.closest("[data-inside]") ?? null)) emit("back");
    return;
  }
  const track = spots.slide && (found.matches("[data-slide]") ? found : found.querySelector<HTMLElement>("[data-slide]"));
  if (track) {
    const { left, right } = track.getBoundingClientRect();
    const near = (innerHeight * NEAR_VH * 1.5) / 100;
    if (pearl.x > left - near && pearl.x < right + near) {
      pearl.holds = { spot, track };
      slideTo(pearl, spots);
      if (!hold) pearl.holds = null;
      return;
    }
  }
  if (!spots.press?.(spot)) act(pearl.id, "confirm");
}

/** Here the fingers take the picture itself: a pearl from before is not left over it. */
const putAway = (id: number) => all.find((pearl) => pearl.id === id)?.hide();

const hands = {
  wake(id: number) {
    const spots = spotsNow();
    if (spots?.root && !spots.drag) summon(id, spots);
  },
  slide(id: number, x: number, y: number) {
    const spots = spotsNow();
    if (!spots?.drag) return;
    putAway(id);
    spots.drag(x * SLIDE * innerHeight, y * SLIDE * innerHeight);
  },
  point(id: number, x: number, y: number) {
    const spots = spotsNow();
    if (!spots?.root || spots.drag) return;
    if (!pearlOf(id).stirs(x, y)) return;
    const pearl = summon(id, spots);
    // Pressing, a hand is never still.
    if (pearl.held && !pearl.holds) return;
    pearl.put(pearl.x + x * SLIDE * innerHeight, pearl.y + y * SLIDE * innerHeight);
    moved.add(pearl);
    ask();
  },
  scroll(id: number, x: number, y: number) {
    const spots = spotsNow();
    if (!spots?.scroll) return;
    const now = performance.now();
    if (!began || now - began.last > PAUSE_MS) began = { spots, last: now };
    began.last = now;
    if (began.spots !== spots) return;
    // All of the view goes with it.
    comesFirst(id);
    if (spots.drag) putAway(id);
    const pearl = spots.root && !spots.drag ? summon(id, spots) : null;
    ledOf(spots).forEach((led) => led.hold());
    scrolling = { id, spots };
    scrolled.x -= x * SLIDE_SCROLLS * innerHeight;
    scrolled.y -= y * SLIDE_SCROLLS * innerHeight;
    ask();
    clearTimeout(settling);
    if (pearl) settling = window.setTimeout(() => spotsNow() === spots && !pearl.lost && point(pearl, spots), SETTLED_MS);
  },
  tap(id: number) {
    const spots = spotsNow();
    if (spots?.taps) return act(id, "confirm");
    if (!spots?.root || spots.drag) return;
    const pearl = pearlOf(id);
    if (pearl.held) return;
    // A hand brushes the pad now and then: the first touch only shows where the pearl is.
    if (pearl.lost || (!pearl.awake && pearl.within !== spots)) return void summon(id, spots);
    if (pearl.within !== spots) summon(id, spots);
    pearl.held = true;
    setTimeout(() => (pearl.held = false), TAP_MS);
    fire(pearl, spots, false);
  },
  press(id: number) {
    const spots = spotsNow();
    const pearl = pearlOf(id);
    // With no pearl it is A, on what is chosen.
    if (!spots?.root || spots.drag || pearl.lost || (!pearl.awake && pearl.within !== spots)) return act(id, "confirm");
    if (pearl.within !== spots) summon(id, spots);
    pearl.held = true;
    fire(pearl, spots, true);
  },
  release(id: number) {
    const pearl = pearlOf(id);
    pearl.held = false;
    pearl.holds = null;
  },
  leave() {
    for (const pearl of all) pearl.hide();
  },
};

/** The buttons are in use again: they go through a view step by step. */
const byButtons = (action: Action) => isDirection(action) || action === "back" || action === "previous" || action === "next" || action === "grab";

/** From the gamepad poll: a button of this one is an action. */
export function buttoned(id: number, action: string): void {
  if (byButtons(action as Action)) all.find((pearl) => pearl.id === id)?.hide();
}

/** Answers the touchpads wherever nobody takes them; returns the function that ends it. */
export function startPointer(): () => void {
  const stops = [
    answerTouch(hands),
    watchActions((action, by) => {
      if (!byButtons(action)) return;
      const spots = spotsOf(by);
      if (spots) ledOf(spots).forEach((led) => led.free());
      if (input.device === "keyboard") for (const pearl of all) pearl.hide();
    }),
  ];
  return () => {
    stops.forEach((stop) => stop());
    clearTimeout(settling);
    for (const pearl of all) pearl.hide();
  };
}
