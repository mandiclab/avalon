// From the pages of a file to the pages of a booklet. Manuals were scanned or
// printed to file in many ways: one page at a time, two facing pages as one
// wide page, the cover as one sheet with its back on the left. Here they are
// put back in the order in which the booklet is leafed through.

/** What one side of a sheet shows: a page of the file or half of one, the
    game's own cover (in place of an empty one), or nothing. */
export type Face = { page: number; part: "whole" | "left" | "right" } | "cover" | null;

export interface Size {
  width: number;
  height: number;
}

/** Wider than this, a page is two facing pages (no booklet's own page is). */
const SPREAD = 1.15;

/**
 * The booklet's sides: the front of sheet n is `2n`, its back `2n + 1`, so an
 * open booklet shows an odd one on the left and the next on the right.
 * `empty` says which halves of the first page have nothing on them.
 */
export function fold(pages: Size[], empty: { left: boolean; right: boolean }): Face[] {
  const wide = (page: number) =>
    pages.length > 1 && page < pages.length && pages[page].width > pages[page].height * SPREAD;
  const whole = (page: number): Face => ({ page, part: "whole" });
  const left = (page: number): Face => ({ page, part: "left" });
  const right = (page: number): Face => ({ page, part: "right" });

  const faces: Face[] = [];
  /** What closes the booklet. */
  let end: Face[] = [];
  let next = 1;
  if (!wide(0)) faces.push(empty.left && empty.right ? "cover" : whole(0));
  else if (empty.right) faces.push(left(0));
  else if (empty.left) faces.push(right(0));
  else {
    // The cover as it is printed: the front on the right, the back on the left.
    faces.push(right(0));
    end = [left(0)];
    // Its inside may be printed the same way, before the first page.
    if (wide(1) && pages.length > 2 && !wide(2)) {
      faces.push(left(1));
      end.unshift(right(1));
      next = 2;
    }
  }

  for (let page = next; page < pages.length; page++) {
    if (!wide(page)) {
      faces.push(whole(page));
      continue;
    }
    // Facing pages must face each other: an empty side before them, or before
    // the single page they follow (the first page of a booklet is on the right).
    if (faces.length % 2 === 0) faces.splice(faces.length > 1 ? -1 : faces.length, 0, null);
    faces.push(left(page), right(page));
  }
  if (end.length > 0 && (faces.length + end.length) % 2 === 1) faces.push(null);
  return [...faces, ...end];
}
