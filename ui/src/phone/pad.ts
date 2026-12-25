// The phone as a controller with a touchpad: what is held on it, and how far
// fingers went over it, in totals since it was opened (crates/avalon-pads).

import { BUTTON } from "../lib/input/pads";
import { tell } from "./line.svelte";

export type Key = "a" | "b" | "menu" | "up" | "down" | "left" | "right";

/** The width of a touchpad in what is told. */
const ACROSS = 5000;

let keys = 0;
let on = false;
let taps = 0;
const slid: [number, number] = [0, 0];
const scrolled: [number, number] = [0, 0];

const say = () => tell({ do: "hold", keys, on, slid: [Math.round(slid[0]), Math.round(slid[1])], scrolled: [Math.round(scrolled[0]), Math.round(scrolled[1])], taps });

/** A touch of the phone's own answer, where it has one. */
export const buzz = (ms = 8) => void navigator.vibrate?.(ms);

export function hold(key: Key, down: boolean): void {
  const next = down ? keys | (1 << BUTTON[key]) : keys & ~(1 << BUTTON[key]);
  if (next === keys) return;
  keys = next;
  say();
}

export function press(key: Key): void {
  hold(key, true);
  hold(key, false);
}

let telling = 0;
/** Many moves between two pictures are one. */
function later(): void {
  telling ||= requestAnimationFrame(() => {
    telling = 0;
    say();
  });
}

/** How far, in widths of the pad. */
export function slide(x: number, y: number): void {
  slid[0] += x * ACROSS;
  slid[1] += y * ACROSS;
  later();
}

export function scroll(x: number, y: number): void {
  scrolled[0] += x * ACROSS;
  scrolled[1] += y * ACROSS;
  later();
}

export function touching(now: boolean): void {
  if (on === now) return;
  on = now;
  say();
}

export function tap(): void {
  taps++;
  say();
}

/** Nothing is held any longer: the screen it was held on has gone. */
export function letGo(): void {
  keys = 0;
  on = false;
  say();
}
