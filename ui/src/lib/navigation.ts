import type { Direction } from "./input";

/**
 * Spatial navigation: the element a press of `direction` should move to,
 * based on where things are on screen rather than on list order.
 *
 * Vertical moves go to the nearest row, then the horizontally closest item in it.
 * Horizontal moves stay within the current row.
 *
 * Positions come from layout, not from the rendered box, so a focused tile that
 * is scaled up by an animation still counts as sitting in its own row.
 */
export function nextInDirection(
  from: HTMLElement,
  candidates: Iterable<HTMLElement>,
  direction: Direction,
): HTMLElement | null {
  const origin = layoutBox(from);
  const vertical = direction === "up" || direction === "down";
  const sign = direction === "down" || direction === "right" ? 1 : -1;
  const lineTolerance = (vertical ? origin.height : origin.width) / 2;

  const options: { element: HTMLElement; along: number; across: number }[] = [];
  for (const element of candidates) {
    if (element === from) continue;
    const box = layoutBox(element);
    const along = (vertical ? box.y - origin.y : box.x - origin.x) * sign;
    const across = Math.abs(vertical ? box.x - origin.x : box.y - origin.y);
    if (along <= 1) continue;
    if (!vertical && across > origin.height / 2) continue;
    options.push({ element, along, across });
  }
  if (options.length === 0) return null;

  const nearestLine = Math.min(...options.map((option) => option.along));
  return options
    .filter((option) => option.along <= nearestLine + lineTolerance)
    .reduce((best, option) => (option.across < best.across ? option : best)).element;
}

/** Center and size of `element` in document layout, ignoring CSS transforms. */
/** Centre and size of `element` from layout (offsets), ignoring transforms and scrolling. */
export function layoutBox(element: HTMLElement) {
  let x = 0;
  let y = 0;
  for (let node: HTMLElement | null = element; node; node = node.offsetParent as HTMLElement | null) {
    x += node.offsetLeft;
    y += node.offsetTop;
  }
  const width = element.offsetWidth;
  const height = element.offsetHeight;
  return { x: x + width / 2, y: y + height / 2, width, height };
}
