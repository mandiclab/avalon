// The shape of a trophy, the same for every game: a block of black stone on a
// thin foot of metal, a turned stem, two arms that rise from it to a flat ring,
// and in the ring the game's planet. Worked out once and drawn in one go; what
// a corner belongs to goes with it, so the shader knows what it is made of.

/** What it is made of, as the shader has it. */
const METAL = 0;
const STONE = 1;
const PLANET = 2;

/** The block's height, foot included, and half its width. */
export const BLOCK = 0.62;
/** Where the middle of the planet is, and how large it is. */
export const PLANET_Y = BLOCK + 1.6;
export const PLANET_R = 0.78;

/** Floats per corner: place, normal, what it is made of. */
export const CORNER_FLOATS = 7;

export interface Shape {
  corners: Float32Array;
  triangles: Uint16Array;
}

type Point = [number, number];
type Corner = [x: number, y: number, z: number, nx: number, ny: number, nz: number];

const SIDES = 96;
/** Edges sharper than this stay edges (the cosine of the angle). */
const CREASE = Math.cos(0.6);

export function trophyShape(): Shape {
  const corners: number[] = [];
  const triangles: number[] = [];
  /** A surface of `rows` x `columns` cells. */
  const surface = (of: number, rows: number, columns: number, at: (row: number, column: number) => Corner) => {
    const first = corners.length / CORNER_FLOATS;
    for (let row = 0; row <= rows; row++) for (let column = 0; column <= columns; column++) corners.push(...at(row, column), of);
    for (let row = 0; row < rows; row++) {
      for (let column = 0; column < columns; column++) {
        const a = first + row * (columns + 1) + column;
        const b = a + columns + 1;
        triangles.push(a, b, a + 1, a + 1, b, b + 1);
      }
    }
  };

  /** Turned round the middle: `profile` is its outline from below, as (radius, height). */
  const turned = (of: number, profile: Point[]) => {
    const normals = profile.slice(1).map(([x, y], i): Point => unit([y - profile[i][1], profile[i][0] - x]));
    normals.forEach((normal, i) => {
      const soft = (other?: Point): Point => (other && other[0] * normal[0] + other[1] * normal[1] > CREASE ? unit([other[0] + normal[0], other[1] + normal[1]]) : normal);
      const ends = [soft(normals[i - 1]), soft(normals[i + 1])];
      surface(of, 1, SIDES, (row, column) => {
        const angle = (column / SIDES) * Math.PI * 2;
        const [radius, height] = profile[i + row];
        const [out, up] = ends[row];
        return [radius * Math.sin(angle), height, radius * Math.cos(angle), out * Math.sin(angle), up, out * Math.cos(angle)];
      });
    });
  };

  /** A box standing at height `from`, its edges eased by `ease`. */
  const box = (of: number, width: number, from: number, to: number, ease: number) => {
    const half = [width / 2, (to - from) / 2, width / 2];
    const STEPS = 4;
    // Along a face: round the one edge, straight on, round the other.
    const lines = half.map((h) => {
      const bend = Array.from({ length: STEPS + 1 }, (_, i) => h - ease + ease * Math.tan(((i / STEPS) * Math.PI) / 4));
      return [...bend.map((v) => -v).reverse(), ...bend];
    });
    for (let face = 0; face < 6; face++) {
      const axis = face >> 1;
      const [u, v] = [(axis + 1) % 3, (axis + 2) % 3];
      surface(of, lines[u].length - 1, lines[v].length - 1, (row, column) => {
        const place = [0, 0, 0];
        place[axis] = face % 2 ? half[axis] : -half[axis];
        place[u] = lines[u][row];
        place[v] = lines[v][column];
        const inner = place.map((value, i) => Math.min(Math.max(value, ease - half[i]), half[i] - ease));
        const out = place.map((value, i) => value - inner[i]);
        const length = Math.hypot(...out);
        const normal = out.map((value) => value / length);
        const [x, y, z] = inner.map((value, i) => value + normal[i] * ease);
        return [x, y + (from + to) / 2, z, normal[0], normal[1], normal[2]];
      });
    }
  };

  box(METAL, 1.76, 0, 0.05, 0.012);
  box(STONE, 1.72, 0.05, BLOCK, 0.025);

  // The foot and the stem, up to the knot the arms come from.
  const y = BLOCK;
  const bell = curve([[0.46, y + 0.07], [0.2, y + 0.15], [0.1, y + 0.3], [0.085, y + 0.42]], 12);
  turned(METAL, [[0, y], [0.52, y], [0.52, y + 0.05], [0.46, y + 0.07], ...bell.slice(1), [0.16, y + 0.44], [0.16, y + 0.5], [0.085, y + 0.52], [0.075, y + 0.6], [0, y + 0.62]]);
  // The ring, a little wider than the planet.
  turned(METAL, [[0.9, PLANET_Y - 0.045], [0.965, PLANET_Y - 0.045], [0.965, PLANET_Y + 0.045], [0.9, PLANET_Y + 0.045], [0.9, PLANET_Y - 0.045]]);

  // The arms: a flat bar, its edges cut, bent out and up and over into the ring.
  const [WIDE, THIN, CUT] = [0.075, 0.034, 0.016];
  const bar: Point[] = [[CUT - THIN, -WIDE], [THIN - CUT, -WIDE], [THIN, CUT - WIDE], [THIN, WIDE - CUT], [THIN - CUT, WIDE], [CUT - THIN, WIDE], [-THIN, WIDE - CUT], [-THIN, CUT - WIDE]];
  const arm = curve([[0, y + 0.55], [0.3, y + 0.6], [0.8, y + 0.8], [1.2, y + 1.14], [1.34, y + 1.46], [1.24, y + 1.64], [1.06, PLANET_Y + 0.01], [0.93, PLANET_Y]], 16);
  for (const side of [1, -1]) {
    bar.forEach(([z, across], i) => {
      const [nextZ, nextAcross] = bar[(i + 1) % bar.length];
      const [outZ, outAcross] = unit([nextAcross - across, z - nextZ]);
      surface(METAL, arm.length - 1, 1, (row, end) => {
        const before = arm[Math.max(row - 1, 0)];
        const after = arm[Math.min(row + 1, arm.length - 1)];
        const [alongX, alongY] = unit([after[0] - before[0], after[1] - before[1]]);
        const [px, py] = arm[row];
        const a = end ? nextAcross : across;
        return [(px - alongY * a) * side, py + alongX * a, end ? nextZ : z, -alongY * outAcross * side, alongX * outAcross, outZ];
      });
    });
  }

  surface(PLANET, 48, SIDES, (row, column) => {
    const [down, round] = [(row / 48) * Math.PI, (column / SIDES) * Math.PI * 2];
    const [nx, ny, nz] = [Math.sin(down) * Math.sin(round), Math.cos(down), Math.sin(down) * Math.cos(round)];
    return [nx * PLANET_R, PLANET_Y + ny * PLANET_R, nz * PLANET_R, nx, ny, nz];
  });

  return { corners: new Float32Array(corners), triangles: new Uint16Array(triangles) };
}

function unit([x, y]: Point): Point {
  const length = Math.hypot(x, y) || 1;
  return [x / length, y / length];
}

/** A smooth line through `points` (centripetal Catmull-Rom, which never loops), `steps` pieces between two. */
function curve(points: Point[], steps: number): Point[] {
  const beyond = (a: Point, b: Point): Point => [2 * a[0] - b[0], 2 * a[1] - b[1]];
  const all = [beyond(points[0], points[1]), ...points, beyond(points[points.length - 1], points[points.length - 2])];
  const line: Point[] = [points[0]];
  for (let i = 1; i < all.length - 2; i++) {
    const four = all.slice(i - 1, i + 3);
    const at = [0];
    for (let k = 1; k < 4; k++) at.push(at[k - 1] + Math.sqrt(Math.hypot(four[k][0] - four[k - 1][0], four[k][1] - four[k - 1][1])));
    for (let step = 1; step <= steps; step++) {
      const t = at[1] + ((at[2] - at[1]) * step) / steps;
      let row = four;
      // Neville's scheme, narrowed to the piece in the middle.
      const between = (a: Point, b: Point, from: number, to: number): Point => [a[0] + ((b[0] - a[0]) * (t - from)) / (to - from), a[1] + ((b[1] - a[1]) * (t - from)) / (to - from)];
      row = [between(row[0], row[1], at[0], at[1]), between(row[1], row[2], at[1], at[2]), between(row[2], row[3], at[2], at[3])];
      row = [between(row[0], row[1], at[0], at[2]), between(row[1], row[2], at[1], at[3])];
      line.push(between(row[0], row[1], at[1], at[2]));
    }
  }
  return line;
}
