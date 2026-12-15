import type { Direction } from "./input";

/** Centre and size of something in the layout. */
export interface Place {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * Spatial navigation: which of `places` a press of `direction` should move to
 * from `origin`, based on where things are on screen rather than on list order.
 *
 * Vertical moves go to the nearest row, then the horizontally closest item in it.
 * Horizontal moves stay within the current row.
 */
export function nextInDirection<P extends Place>(origin: P, places: Iterable<P>, direction: Direction): P | null {
  const vertical = direction === "up" || direction === "down";
  const sign = direction === "down" || direction === "right" ? 1 : -1;
  const lineTolerance = (vertical ? origin.height : origin.width) / 2;

  const options: { place: P; along: number; across: number }[] = [];
  for (const place of places) {
    const along = (vertical ? place.y - origin.y : place.x - origin.x) * sign;
    const across = Math.abs(vertical ? place.x - origin.x : place.y - origin.y);
    if (along <= 1) continue;
    if (!vertical && across > origin.height / 2) continue;
    options.push({ place, along, across });
  }
  if (options.length === 0) return null;

  const nearestLine = Math.min(...options.map((option) => option.along));
  return options
    .filter((option) => option.along <= nearestLine + lineTolerance)
    .reduce((best, option) => (option.across < best.across ? option : best)).place;
}

/**
 * Where `element` is within `root` (an ancestor that is positioned), from layout
 * alone: transforms do not count, so a focused tile scaled up by an animation
 * still sits in its own row, and neither does how far `root` is scrolled.
 */
export function placeIn(root: HTMLElement, element: HTMLElement): Place {
  let x = 0;
  let y = 0;
  for (let node: HTMLElement | null = element; node && node !== root; node = node.offsetParent as HTMLElement | null) {
    x += node.offsetLeft;
    y += node.offsetTop;
  }
  const width = element.offsetWidth;
  const height = element.offsetHeight;
  return { x: x + width / 2, y: y + height / 2, width, height };
}
