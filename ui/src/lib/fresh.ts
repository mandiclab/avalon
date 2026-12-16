// A list read anew, usually the same as before: what has not changed stays the
// very same object, so nothing on screen is gone through again for it.

/** `now`, with everything that is as it was in `before` taken from there; `before` itself if all of it is. */
export function fresh<T extends { id: string }>(before: T[], now: T[]): T[] {
  const known = new Map(before.map((item) => [item.id, item]));
  let same = before.length === now.length;
  const list = now.map((item, i) => {
    const old = known.get(item.id);
    const kept = old && JSON.stringify(old) === JSON.stringify(item) ? old : item;
    if (kept !== before[i]) same = false;
    return kept;
  });
  return same ? before : list;
}
