// The way of something that goes straight on and turns back at every edge. Every
// course ends exactly in a corner: how fast it goes across and down is made to
// fit that, by so little that nobody sees it. So a corner is never cheated, and
// one comes every few minutes instead of perhaps never.

export interface Place {
  x: number;
  y: number;
}

/** Where it goes on each axis: 1 right or down, -1 left or up. */
export type Way = [1 | -1, 1 | -1];

export interface Turn extends Place {
  /** Seconds since the course began. */
  at: number;
  /** The edges it touches there: two in a corner. */
  edges: ("left" | "right" | "top" | "bottom")[];
}

/** A corner comes after this long (s), somewhere between. */
const CORNER_S = [75, 170];
/** Two edges touched this near to each other (s) are one corner. */
const TOGETHER_S = 0.001;

/**
 * From `from` on, in a room it can move in by `width` and `height`, at about
 * `speed` (all in px) along each axis: every turn, the last one in a corner.
 */
export function course(from: Place, way: Way, width: number, height: number, speed: number): Turn[] {
  const lasts = CORNER_S[0] + Math.random() * (CORNER_S[1] - CORNER_S[0]);
  // The way to the first edge, then across the whole room as often as fits.
  const axis = (start: number, to: 1 | -1, room: number) => {
    const first = to === 1 ? room - start : start;
    const times = Math.max(Math.round((speed * lasts - first) / room), 0);
    const pace = (first + times * room) / lasts;
    return { start, to, room, first, pace, turns: Array.from({ length: times + 1 }, (_, i) => (first + i * room) / pace) };
  };
  const across = axis(from.x, way[0], width);
  const down = axis(from.y, way[1], height);
  type Axis = typeof across;
  /** Where on an axis it is after `at` seconds. */
  const on = ({ start, to, room, pace }: Axis, at: number) => {
    const gone = (((start + to * pace * at) % (2 * room)) + 2 * room) % (2 * room);
    return gone > room ? 2 * room - gone : gone;
  };
  /** Which end of the axis the turn at `at` is at, if there is one. */
  const end = ({ turns, to }: Axis, at: number) => {
    const i = turns.findIndex((turn) => Math.abs(turn - at) < TOGETHER_S);
    return i < 0 ? null : (i % 2 === 0) === (to === 1);
  };
  const times = [...across.turns, ...down.turns].sort((a, b) => a - b).filter((at, i, all) => i === 0 || at - all[i - 1] >= TOGETHER_S);
  return times.map((at) => {
    const [side, foot] = [end(across, at), end(down, at)];
    return {
      at,
      x: side === null ? on(across, at) : side ? width : 0,
      y: foot === null ? on(down, at) : foot ? height : 0,
      edges: [...(side === null ? [] : [side ? "right" : "left"] as const), ...(foot === null ? [] : [foot ? "bottom" : "top"] as const)],
    };
  });
}
