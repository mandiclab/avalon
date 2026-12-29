// The controllers as they stand, from the Rust side (src-tauri/src/pads.rs),
// which reads every kind, each on its own. While this page is in front it
// follows them: it is told whenever one changes, and nothing while none does.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

/** Whose buttons it has. Steam's own has Xbox letters; "phone": it is none, but a phone (phone.svelte.ts). */
export type PadFamily = "xbox" | "playstation" | "steam" | "phone";

export interface Pad {
  /** Its own number, the same again when it comes back. */
  id: number;
  family: PadFamily;
  /** The buttons held: a bit each, numbered as in `BUTTON`. */
  held: number;
  /** The left stick across and down, then the right one; -1 to 1. */
  axes: [number, number, number, number];
  /** Left and right, 0 to 1. */
  triggers: [number, number];
  touch: Touch;
  /** Whose it is of those who play together, from 0; null while only one plays, or it only lies there. */
  player: number | null;
}

/** What was done on the touchpad, in totals since the controller came: two readings compared tell what is new.
    Across and down, in widths of the pad. */
export interface Touch {
  /** It answers: it was pressed, here or on the way here, or needs no press here (avalon-pads, wake.rs). */
  awake: boolean;
  /** A finger is on it. */
  on: boolean;
  /** How far one finger went. */
  slid: [number, number];
  /** How far that takes a cursor: slowly less, to be exact, and quickly further. */
  moved: [number, number];
  /** How far two went together, and what they scrolled went on by itself. */
  scrolled: [number, number];
  taps: number;
}

/** The buttons by number, in Xbox naming: the order of crates/avalon-pads. */
export const BUTTON = {
  a: 0,
  b: 1,
  x: 2,
  y: 3,
  lb: 4,
  rb: 5,
  lt: 6,
  rt: 7,
  view: 8,
  menu: 9,
  leftStick: 10,
  rightStick: 11,
  up: 12,
  down: 13,
  left: 14,
  right: 15,
  main: 16,
  touchpad: 17,
} as const;

export const holds = (pad: Pad, button: number) => (pad.held & (1 << button)) !== 0;

/** Whether anything of it is held, pushed or touched. */
export const inUse = (pad: Pad) => pad.held !== 0 || pad.touch.on || [...pad.axes, ...pad.triggers].some((way) => way !== 0);

type Told = [number, PadFamily, number, Pad["axes"], Pad["triggers"], [boolean, boolean, [number, number], [number, number], [number, number], number], number | null];

let all: Pad[] = [];
let following = false;
/** Nothing has been told since it began to follow. */
let awaiting = false;

/** Every controller there is; none while this page does not follow them. */
export const pads = (): readonly Pad[] => all;

const watchers = new Set<() => void>();

/** Hears of every change, before it is answered. */
export function onPadsRead(then: () => void): () => void {
  watchers.add(then);
  return () => watchers.delete(then);
}

/** Hears how they stand each time one changes; `first`: since this page began to follow, so what is held was pressed for someone else. */
export function onPads(then: (first: boolean) => void): () => void {
  const listening = listen<Told[]>("pads", ({ payload }) => {
    if (!following) return;
    const part = (ways: number[], of: number) => ways.map((way) => way / of);
    all = payload.map(([id, family, held, axes, triggers, [awake, on, slid, moved, scrolled, taps], player]) => ({
      id,
      family,
      held,
      axes: part(axes, 100) as Pad["axes"],
      triggers: part(triggers, 100) as Pad["triggers"],
      touch: { awake, on, slid: part(slid, 5000) as Touch["slid"], moved: part(moved, 5000) as Touch["moved"], scrolled: part(scrolled, 5000) as Touch["scrolled"], taps },
      player,
    }));
    const first = awaiting;
    awaiting = false;
    for (const watcher of watchers) watcher();
    then(first);
  });
  return () => {
    follow(false);
    listening.then((stop) => stop());
  };
}

/** This page is in front (`anew`: it may have been hidden meanwhile), or no longer is. */
export function follow(on: boolean, anew = false): void {
  if (on === following && !(on && anew)) return;
  following = on;
  awaiting = on;
  all = [];
  invoke("pads_follow", { on }).catch(() => {});
}

/** Another screen of avalon's: a touchpad that did not lead there sleeps until it is pressed, unless it never does there. */
export function newPlace(browser: boolean): void {
  invoke("pads_place", { browser }).catch(() => {});
}

/** What the small white lights under a DualSense's touchpad show, and how bright they are. */
export const PAD_ROWS = ["nothing", "player", "battery", "all"] as const;
export const PAD_ROW_STRENGTHS = ["low", "medium", "high"] as const;

/** Where a touchpad can be had to answer with no press before it: avalon's screens, the browser, films, and where the controller is a mouse. */
export const TOUCH_PLACES = ["avalon", "browser", "films", "mouse"] as const;
export type TouchPlace = (typeof TOUCH_PLACES)[number];

export interface Dress {
  /** Their light when only one is there; null: none. */
  light: [number, number, number] | null;
  /** Those with a colour of their own, by their numbers: while only one is there, and while two or more play; null: as if they had none. */
  own: Record<number, { alone: [number, number, number] | null; together: [number, number, number] | null }>;
  /** By their keys, those that are as if they were not connected. */
  hidden: string[];
  /** A PlayStation one over Bluetooth may speak in full. */
  full: boolean;
  row: (typeof PAD_ROWS)[number];
  strength: (typeof PAD_ROW_STRENGTHS)[number];
  /** Whether the touchpads need no press, by place. */
  touchpad: Record<TouchPlace, boolean>;
}

export function dressPads(dress: Dress): void {
  invoke("pads_dress", { dress }).catch(() => {});
}

/** Those that look different, each with a drawing of its own. */
export const PAD_MODELS = ["ps3", "ps4", "ps5", "xbox360", "xboxone", "xboxseries"] as const;
export type PadModel = (typeof PAD_MODELS)[number];

export interface Charge {
  id: number;
  /** It is known by this for good. */
  key: string;
  name: string;
  family: PadFamily;
  /** Null: another, or it does not tell. */
  model: PadModel | null;
  /** 0 to 100; null: it does not tell. */
  percent: number | null;
  charging: boolean;
  /** On a cable. */
  wired: boolean;
}

/** The batteries of all the controllers there are. */
export const padBatteries = () => invoke<Charge[]>("pads_batteries");

/** Vibrates one: the heavy motor and the light one, 0 to 1. */
export function rumble(id: number, strong: number, weak: number, milliseconds: number): void {
  invoke("pads_rumble", { id, strong, weak, milliseconds }).catch(() => {});
}
