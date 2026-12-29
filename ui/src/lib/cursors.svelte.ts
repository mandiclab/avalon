// Each controller has a cursor of its own: a frame in its colour, with its
// name. While one is played with, there is one cursor, white unless that
// controller was given a colour (and, if so chosen, even then: `company`). A second frame comes as soon as a second
// controller presses something, and goes a minute after it last did.
//
// One of them is the lead: the view's own cursor is its, and the row, the
// background and the scroll go with it. The others move quietly among what is
// on the screen anyway, where the view lets them (`takeFloor`). Whoever does
// anything else (opens a game, goes where the screen has to follow) becomes
// the lead there and then, and the one that was stays where it stood. In
// menus, on a game's page and wherever else there is one cursor, it is
// everybody's, in the colour of whoever moved it last.
//
// What was chosen for a controller (its name, colour and frame, in Settings)
// is kept under what it is known by for good (crates/avalon-pads).

import { withSound } from "./audio";
import { emit, isDirection, listener, type Direction, type Input } from "./input/actions";
import { usedPad } from "./input/haptics";
import { PAD_MODELS, padBatteries, type Charge, type Pad } from "./input/pads";
import { say } from "./lang";
import { onBeat } from "./pace";
import type { Lamp } from "./padLight";

/** The colours there are, in the order players get them: on the screen, and as a lamp, which makes all pale colours white. */
export const COLOURS = {
  white: { screen: "#ffffff", lamp: [200, 200, 220] },
  orange: { screen: "#ff8a1f", lamp: [255, 70, 0] },
  cyan: { screen: "#22c8ff", lamp: [0, 170, 255] },
  green: { screen: "#3fe06b", lamp: [20, 220, 40] },
  pink: { screen: "#ff5fb0", lamp: [255, 40, 160] },
  red: { screen: "#ff4a45", lamp: [255, 12, 8] },
  purple: { screen: "#a678ff", lamp: [120, 30, 255] },
  yellow: { screen: "#ffd23a", lamp: [255, 170, 0] },
} as const satisfies Record<string, { screen: string; lamp: Lamp }>;
export type Colour = keyof typeof COLOURS;
export const COLOUR_NAMES = Object.keys(COLOURS) as Colour[];

/** How a frame lies around a game. */
export const FRAMES = ["line", "glow", "corners"] as const;
export type Frame = (typeof FRAMES)[number];

/** What was chosen for a controller; whatever was not goes by its place among the players. */
export interface Chosen {
  /** What it is, from when it was last here: it can be known while it is away. */
  was?: Was;
  /** It is as if it was never connected: one that another program makes up. */
  hidden?: true;
  name?: string;
  colour?: Colour;
  frame?: Frame;
  /** Its light does not take its colour. */
  dark?: true;
  /** Its cursor is its own only in company: while no other controller is connected, it is as if nothing was chosen. */
  company?: true;
}

export type Was = Pick<Charge, "name" | "family" | "model">;
const FAMILIES = ["xbox", "playstation", "steam"];

/** One cursor as it is drawn. */
export interface Cursor {
  /** The controller's number. */
  id: number;
  colour: string;
  frame: Frame;
  name: string;
}

const KEY = "avalon.controllers";
/** One not touched for so long has been put down. */
const PUT_DOWN_MS = 60_000;
/** A stick pushed less may only lie crooked. */
const PUSHED = 0.25;

function load(): Record<string, Chosen> {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? "{}") as Record<string, Chosen>;
    return Object.fromEntries(
      Object.entries(saved).map(([key, { was, hidden, name, colour, frame, dark, company }]) => [
        key,
        {
          ...(typeof was?.name === "string" && FAMILIES.includes(was.family) && { was: { name: was.name, family: was.family, model: PAD_MODELS.find((model) => model === was.model) ?? null } }),
          ...(hidden && { hidden }),
          ...(typeof name === "string" && name && { name }),
          ...(colour && colour in COLOURS && { colour }),
          ...(frame && FRAMES.includes(frame) && { frame }),
          ...(dark && { dark }),
          ...(company && { company }),
        },
      ]),
    );
  } catch {
    return {};
  }
}

let kept = $state.raw(load());
window.addEventListener("storage", ({ key }) => key === KEY && (kept = load()));

/** The controllers there are, as they were last asked about. */
let there = $state.raw<Charge[]>([]);
/** Those who play now, the first player first; none while only one does. */
let players = $state.raw<number[]>([]);
/** Whose the view's own cursor is. */
let lead = $state<number | null>(null);
/** Whose colour it has: elsewhere than on a floor, that of whoever moved it last. */
let shown = $state<number | null>(null);
/** The others who are seen now. */
let guests = $state.raw<number[]>([]);
/** Where each of the others stands, on every floor there was. */
let places = $state.raw(new Map<string, string>());

export const chosenFor = (key: string): Chosen => kept[key] ?? {};

/** Those that are not wanted, by their keys. */
export const hiddenPads = (): string[] => Object.keys(kept).filter((key) => kept[key].hidden);

/** Every controller that was ever here, but a phone. */
export const knownPads = (): { key: string; was: Was }[] => Object.entries(kept).flatMap(([key, { was }]) => (was ? [{ key, was }] : []));

function remember(all: Charge[]): void {
  for (const { key, name, family, model } of all) {
    const was = { name, family, model };
    if (family !== "phone" && JSON.stringify(kept[key]?.was) !== JSON.stringify(was)) choose(key, "was", was);
  }
}

/** Chooses something for a controller; undefined takes it back. */
export function choose<K extends keyof Chosen>(key: string, what: K, value: Chosen[K]): void {
  const next = { ...kept[key], [what]: value };
  if (value === undefined) delete next[what];
  kept = { ...kept, [key]: next };
  localStorage.setItem(KEY, JSON.stringify(kept));
}

/** All there are, the players first: the order they get their colours and numbers in. */
const order = $derived.by(() => {
  const ids = there.map(({ id }) => id).sort((one, other) => one - other);
  return [...players, ...ids.filter((id) => !players.includes(id))];
});

/** The colour of each, by its number: the one chosen, or else its place's; if somebody chose that, the first that nobody has. */
const colours = $derived.by(() => {
  const own = new Map(there.flatMap(({ id, key }) => (kept[key]?.colour ? [[id, kept[key].colour] as const] : [])));
  const chosen = [...own.values()];
  const free = COLOUR_NAMES.filter((colour, at) => !chosen.includes(colour) && (at >= order.length || own.has(order[at])));
  return new Map(
    order.map((id, at) => {
      const itsOwn = COLOUR_NAMES[at % COLOUR_NAMES.length];
      return [id, own.get(id) ?? (chosen.includes(itsOwn) ? free.shift() : itsOwn) ?? itsOwn];
    }),
  );
});

const chosenOf = (id: number): Chosen => kept[there.find((one) => one.id === id)?.key ?? ""] ?? {};

/** The colour one has also while it is alone: white is as ever, as if none was chosen. */
function ownColour(id: number): Colour | null {
  const { colour } = chosenOf(id);
  return colour && colour !== "white" ? colour : null;
}

/** Nothing chosen for its cursor shows now: it is the only controller there is, and wants it so. */
const plain = (id: number) => there.length < 2 && chosenOf(id).company === true;

/** The colour of its cursor while it is alone. */
const aloneColour = (id: number) => (plain(id) ? null : ownColour(id));

/** How one is drawn while it plays with others. */
export function cursorOf(id: number): Cursor {
  const { name, frame } = chosenOf(id);
  return { id, colour: COLOURS[colours.get(id) ?? "white"].screen, frame: frame ?? "line", name: name ?? say.controllers.player(order.indexOf(id) + 1) };
}

/** The colour one would have in play: the one chosen, or its place's. */
export const colourOf = (id: number): Colour => colours.get(id) ?? "white";

export const cursors = {
  get there() {
    return there;
  },
  /** More than one frame is on the screen: names stand by them. */
  get together() {
    return guests.length > 0;
  },
  /** The view's own cursor; alone and with nothing chosen for it, it is as it always was. */
  get lead(): Cursor | null {
    const id = shown ?? lead;
    if (id === null) return null;
    if (guests.length > 0) return cursorOf(id);
    const cursor = cursorOf(id);
    return { ...cursor, colour: COLOURS[aloneColour(id) ?? "white"].screen, frame: plain(id) ? "line" : cursor.frame };
  },
  /** The view's own cursor has a colour that says whose it is. */
  get coloured() {
    return guests.length > 0 || (lead !== null && aloneColour(lead) !== null);
  },
};

/** The light each is to have (src-tauri/src/pads.rs): alone only if a colour was chosen for it, with others always. */
export function ownLights(): Record<number, { alone: Lamp | null; together: Lamp | null }> {
  return Object.fromEntries(
    order.map((id) => {
      const alone = ownColour(id);
      return [id, chosenOf(id).dark ? { alone: null, together: null } : { alone: alone && [...COLOURS[alone].lamp], together: [...COLOURS[colourOf(id)].lamp] }];
    }),
  );
}

/** Where the others can go on their own: a view in which much stands side by side. */
export interface Floor {
  /** Places are kept under it, for when the view is come back to. */
  name: string;
  /** Not now: something is being carried. */
  closed?: () => boolean;
  /** Where the view's own cursor stands. */
  here: () => string | null;
  /** Whether that place is there, and on the screen. */
  has: (place: string) => boolean;
  /** The place `to` that side of one. False: there is none; "lead": the view itself has to go there. */
  step: (from: string, to: Direction) => { place: string } | "lead" | false;
  /** The view's own cursor goes to a place at once. */
  enter: (place: string) => void;
}

const floors: { floor: Floor; by: ReturnType<typeof listener> }[] = [];

/** Lets the others about in a view, for as long as the actions are its. Taken by whoever gets the actions; returns the function that ends it. */
export function takeFloor(floor: Floor): () => void {
  const entry = { floor, by: listener() };
  floors.push(entry);
  return () => {
    const index = floors.indexOf(entry);
    if (index !== -1) floors.splice(index, 1);
  };
}

function floorNow(): Floor | null {
  const by = listener();
  const floor = floors.findLast((entry) => entry.by === by)?.floor;
  return floor && !floor.closed?.() ? floor : null;
}

const spot = (floor: Floor, id: number) => `${floor.name} ${id}`;

function put(floor: Floor, id: number, place: string | null): void {
  const next = new Map(places);
  if (place === null) next.delete(spot(floor, id));
  else next.set(spot(floor, id), place);
  places = next;
}

/** Whose cursors stand at a place, but for the view's own. */
export function standing(floor: string, place: string): Cursor[] {
  if (guests.length === 0) return [];
  return guests.filter((id) => places.get(`${floor} ${id}`) === place).map(cursorOf);
}

const usedAt = new Map<number, number>();
let asked = "";

/** From the gamepad poll, at every reading: who plays, and who is to be seen. */
export function seePads(pads: readonly Pad[], now: number): void {
  const ids = pads.map(({ id }) => id).join();
  if (pads.length > 0 && ids !== asked) {
    asked = ids;
    padBatteries().then(
      (told) => {
        there = told;
        remember(told);
      },
      () => (asked = ""),
    );
  }
  let last: number | null = null;
  for (const pad of pads) {
    if (pad.held === 0 && !pad.touch.on && ![...pad.axes, ...pad.triggers].some((way) => Math.abs(way) > PUSHED)) continue;
    usedAt.set(pad.id, now);
    last = pad.id;
  }
  // Not in front: nothing is known, and nothing changes.
  if (pads.length === 0) return;

  const playing = pads.filter(({ player }) => player !== null).sort((one, other) => one.player! - other.player!).map(({ id }) => id);
  if (playing.join() !== players.join()) players = playing;
  const next = playing.length === 0 ? last : playing.includes(lead ?? -1) ? null : (last ?? playing[0]);
  const floor = floorNow();
  if (next !== null && next !== lead) {
    if (floor) comeForward(floor, next);
    lead = next;
  }
  // On a floor the view's cursor is the lead's again, whoever closed the menu over it.
  if ((floor || playing.length === 0) && shown !== lead) shown = lead;

  const seen = playing.filter((id) => id !== lead && now - (usedAt.get(id) ?? -Infinity) < PUT_DOWN_MS);
  if (seen.join() !== guests.join()) guests = seen;
  if (floor) for (const id of seen) placeOf(floor, id);
}

/** Where one of the others stands; one that is new, or whose place is gone or out of sight, stands with the lead. */
function placeOf(floor: Floor, id: number): string | null {
  const place = places.get(spot(floor, id));
  if (place !== undefined && floor.has(place)) return place;
  const here = floor.here();
  // Out of sight it waits where it is, until it moves again.
  if (place === undefined && here !== null) put(floor, id, here);
  return here;
}

/** The view's own cursor goes to where `id` stands. */
function comeForward(floor: Floor, id: number): void {
  const place = places.get(spot(floor, id));
  if (place !== undefined && floor.has(place) && place !== floor.here()) floor.enter(place);
  put(floor, id, null);
}

/** What a controller did: its own cursor moves, or it is an action as ever. */
export function act(id: number, action: Input): void {
  usedPad(id);
  const floor = floorNow();
  const global = action === "menu" || action === "media" || action === "continue" || action === "search";
  if (global || !floor || id === lead || !guests.includes(id)) {
    if (!global && !floor && shown !== id) shown = id;
    return emit(action);
  }
  if (isDirection(action)) {
    const from = placeOf(floor, id);
    const to = from !== null && floor.step(from, action);
    if (to !== "lead") {
      onBeat(() => {
        usedPad(id);
        withSound(to ? "move" : "bump", () => to && put(floor, id, to.place));
      });
      return;
    }
  }
  comesFirst(id);
  emit(action);
}

/** A finger of `id` came onto a place. True: a cursor of its own went there, and the view's stays where it is. */
export function reach(id: number, place: string): boolean {
  usedPad(id);
  const floor = floorNow();
  if (!floor && shown !== id) shown = id;
  if (!floor || id === lead || !guests.includes(id)) return false;
  if (floor.has(place)) put(floor, id, place);
  return true;
}

/** Where the cursor of its own stands that one has now, if it has one. */
export function ownPlace(id: number): string | null {
  const floor = floorNow();
  return floor && id !== lead && guests.includes(id) ? placeOf(floor, id) : null;
}

/** The colour to know one by; null: there is no need. */
export function tint(id: number): string | null {
  if (guests.length > 0) return cursorOf(id).colour;
  const own = aloneColour(id);
  return own && COLOURS[own].screen;
}

/** One of the others becomes the lead, where it stands; the one that was stays where it was. */
export function comesFirst(id: number): void {
  const floor = floorNow();
  if (!floor || !guests.includes(id)) return;
  const [before, was] = [lead, floor.here()];
  comeForward(floor, id);
  lead = shown = id;
  guests = [...guests.filter((other) => other !== id), ...(before === null ? [] : [before])];
  if (before !== null) put(floor, before, was);
}
