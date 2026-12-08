import type { Direction } from "./input";

/**
 * Spatial navigation: the element a press of `direction` should move to,
 * based on where things are on screen rather than on list order.
 *
 * Vertical moves go to the nearest row, then the horizontally closest item in it.
 * Horizontal moves stay within the current row.
 */
export function nextInDirection(
  from: HTMLElement,
  candidates: Iterable<HTMLElement>,
  direction: Direction,
): HTMLElement | null {
  const rect = from.getBoundingClientRect();
  const origin = center(rect);
  const vertical = direction === "up" || direction === "down";
  const sign = direction === "down" || direction === "right" ? 1 : -1;
  const { width, height } = rect;
  const lineTolerance = (vertical ? height : width) / 2;

  const options: { element: HTMLElement; along: number; across: number }[] = [];
  for (const element of candidates) {
    if (element === from) continue;
    const point = center(element.getBoundingClientRect());
    const along = (vertical ? point.y - origin.y : point.x - origin.x) * sign;
    const across = Math.abs(vertical ? point.x - origin.x : point.y - origin.y);
    if (along <= 1) continue;
    if (!vertical && across > height / 2) continue;
    options.push({ element, along, across });
  }
  if (options.length === 0) return null;

  const nearestLine = Math.min(...options.map((option) => option.along));
  return options
    .filter((option) => option.along <= nearestLine + lineTolerance)
    .reduce((best, option) => (option.across < best.across ? option : best)).element;
}

function center(rect: DOMRect) {
  return { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 };
}
