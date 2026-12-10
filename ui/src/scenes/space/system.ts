// The system, worked out from the games. Games fall into classes by the hours
// played: hundreds, tens, a few, under one. The game played most is alone in
// the middle; the rest of its class circles it, every game of the next class
// circles one of those, and so on down. Pure and stable: the
// same games always give the same system.
//
// World units: the most played game's radius is 1. Everything lies in a flat
// plane (x, z).

import type { Game } from "../../lib/types";
import { hash, random } from "./random";

/** The classes, by the fewest hours that belong to each: hundreds, tens, a few, the rest. */
const CLASSES = [100, 10, 1, 0];

/** Games played less than this are as big as if played this long. */
const MIN_HOURS = 0.25;
/** Room between a body and its first orbit (times the body's radius). */
const CLEARANCE = 0.45;
/** Room between neighbouring orbits (times the larger of the two systems on them). */
const LANE_GAP = 0.3;
/** A body has at most this many orbits; more games share them, evenly spaced. */
const MAX_ORBITS = 6;
/** Games sharing an orbit keep this far apart along it (times their systems' radius). */
const SHARED_SPACING = 3;
/** ...and round the game in the middle, its class on one ring, closer (they all go round together). */
const RING_SPACING = 2.1;
/** Room between the systems of the cluster (world units). */
const CLUSTER_GAP = 0.5;
/** A first orbit at twice its body's radius goes round in this many seconds; wider ones slower (Kepler). */
const PERIOD_S = 34;

export interface Body {
  game: Game;
  /** 0 the top class (the cluster), 1 the class circling it, and so on. */
  tier: number;
  /** The body it circles (an index in `bodies`), -1 in the cluster. */
  parent: number;
  /** Its orbit (an index in `orbits`), -1 in the cluster. */
  orbit: number;
  /** The second line of its label: time played, and achievements if it has any. */
  line: string;
  /** Radius in world units. It grows with hours as volume does: eight times
      the hours, twice as wide. The most played game is 1. */
  radius: number;
  /** How strongly it glows, 0 to 1: the most played game the most. */
  glow: number;
  /** In the cluster: its place. */
  x: number;
  z: number;
  /** On an orbit: where on it at time 0, in radians. */
  phase: number;
  seed: number;
}

export interface Orbit {
  /** The body it goes round (an index in `bodies`). */
  parent: number;
  distance: number;
  /** Radians per second. */
  speed: number;
  /** The first body on it (an index in `bodies`) and how many share it, evenly spaced. */
  first: number;
  count: number;
}

export interface System {
  /** The most played game first; every body comes after the one it circles. */
  bodies: Body[];
  orbits: Orbit[];
  /** Half the cluster's width (x) and depth (z) round the origin, its orbits included. */
  halfWidth: number;
  halfDepth: number;
}

/** A game while the system is worked out. */
interface Node {
  game: Game;
  hours: number;
  tier: number;
  radius: number;
  /** Its radius together with everything circling it. */
  extent: number;
  children: Node[];
  /** Its children in orbits, the inner orbit first. */
  lanes: { distance: number; speed: number; members: Node[] }[];
  x: number;
  z: number;
}

/**
 * The system for the games you own. Games whose stats were merged into another
 * are part of that game and do not show on their own.
 */
export function buildSystem(owned: Game[]): System {
  const absorbed = new Set(owned.flatMap((game) => game.merged));
  const nodes: Node[] = owned
    .filter((game) => !absorbed.has(game.id))
    .map((game) => ({ game, hours: (game.playtime ?? 0) / 60, tier: 0, radius: 0, extent: 0, children: [], lanes: [], x: 0, z: 0 }))
    .sort(byHours);
  if (nodes.length === 0) return { bodies: [], orbits: [], halfWidth: 2, halfDepth: 2 };

  const most = Math.max(nodes[0].hours, MIN_HOURS);
  for (const node of nodes) {
    node.radius = Math.cbrt(Math.max(node.hours, MIN_HOURS) / most);
    node.extent = node.radius;
  }

  // The classes that have games, from the top down, under the one game
  // played most, alone in the middle: everything circles it.
  const classOf = (node: Node) => (node === nodes[0] ? -1 : CLASSES.findIndex((least) => node.hours >= least));
  const used = [...new Set(nodes.map(classOf))].sort((a, b) => a - b);
  for (const node of nodes) node.tier = used.indexOf(classOf(node));
  const tiers = used.map((_, tier) => nodes.filter((node) => node.tier === tier));

  // From the bottom up: each class is shared out among the class above it,
  // then those bodies' orbits are laid out, which makes them the size they
  // are when it is their turn to be shared out.
  for (let tier = tiers.length - 1; tier > 0; tier--) {
    share(tiers[tier], tiers[tier - 1]);
    for (const parent of tiers[tier - 1]) layOut(parent);
  }

  const cluster = tiers[0];
  pack(cluster);
  // Centred on the middle of the cluster.
  const left = Math.min(...cluster.map((node) => node.x - node.extent));
  const right = Math.max(...cluster.map((node) => node.x + node.extent));
  const near = Math.min(...cluster.map((node) => node.z - node.extent));
  const far = Math.max(...cluster.map((node) => node.z + node.extent));
  for (const node of cluster) {
    node.x -= (left + right) / 2;
    node.z -= (near + far) / 2;
  }

  // Flattened, every parent before its children.
  const bodies: Body[] = [];
  const orbits: Orbit[] = [];
  const add = (node: Node, parent: number, orbit: number, phase: number) => {
    const seed = hash(node.game.id);
    bodies.push({
      game: node.game,
      tier: node.tier,
      parent,
      orbit,
      line: labelLine(node.game),
      radius: node.radius,
      glow: Math.sqrt(node.hours / most),
      x: node.x,
      z: node.z,
      phase,
      seed,
    });
    return bodies.length - 1;
  };
  let queue = cluster.map((node) => ({ node, index: add(node, -1, -1, 0) }));
  while (queue.length > 0) {
    const next: typeof queue = [];
    for (const { node, index } of queue) {
      for (const lane of node.lanes) {
        const start = random(hash(lane.members[0].game.id), 1) * Math.PI * 2;
        const orbit = orbits.length;
        orbits.push({ parent: index, distance: lane.distance, speed: lane.speed, first: bodies.length, count: lane.members.length });
        lane.members.forEach((member, slot) => {
          const phase = start + (slot / lane.members.length) * Math.PI * 2;
          next.push({ node: member, index: add(member, index, orbit, phase) });
        });
      }
    }
    queue = next;
  }

  return { bodies, orbits, halfWidth: (right - left) / 2, halfDepth: (far - near) / 2 };
}

/**
 * Shares `children` out among `parents`: the biggest systems first, each to
 * the parent with the least around it for its size, so bigger games gather a
 * little more and no system grows far beyond the others.
 */
function share(children: Node[], parents: Node[]) {
  const load = new Map(parents.map((parent) => [parent, 0]));
  const sorted = [...children].sort((a, b) => b.extent - a.extent || byHours(a, b));
  for (const child of sorted) {
    let best = parents[0];
    for (const parent of parents) {
      if (load.get(parent)! / parent.radius < load.get(best)! / best.radius) best = parent;
    }
    best.children.push(child);
    load.set(best, load.get(best)! + child.extent);
  }
}

/**
 * Lays out the orbits round `parent`: the games played most recently nearest
 * it, each on its own orbit. Past MAX_ORBITS, games share orbits evenly. The
 * game in the middle keeps its class on one ring, their own systems round them.
 */
function layOut(parent: Node) {
  const children = [...parent.children].sort(
    (a, b) => (b.game.lastPlayed ?? 0) - (a.game.lastPlayed ?? 0) || byHours(a, b),
  );
  const middle = parent.tier === 0;
  const perLane = Math.ceil(children.length / (middle ? 1 : MAX_ORBITS));
  const spacing = middle ? RING_SPACING : SHARED_SPACING;
  let edge = parent.radius * (1 + CLEARANCE);
  let before = 0;
  for (let i = 0; i < children.length; i += perLane) {
    const members = children.slice(i, i + perLane);
    const extent = Math.max(...members.map((member) => member.extent));
    const distance = Math.max(
      edge + Math.max(before, extent) * LANE_GAP + extent,
      (members.length * extent * spacing) / Math.PI,
    );
    const period = PERIOD_S * (distance / (2 * parent.radius)) ** 1.5;
    parent.lanes.push({ distance, speed: (Math.PI * 2) / period, members });
    edge = distance + extent;
    before = extent;
  }
  parent.extent = parent.lanes.length > 0 ? edge : parent.radius;
}

/**
 * Packs the cluster's systems close together without touching: the most played
 * in the middle, each next one at the free place nearest it.
 */
function pack(cluster: Node[]) {
  const placed: Node[] = [];
  const size = (node: Node) => node.extent + CLUSTER_GAP / 2;
  for (const node of cluster) {
    const r = size(node);
    const best = { x: 0, z: 0, distance: Infinity };
    const consider = (x: number, z: number) => {
      const distance = Math.hypot(x, z);
      if (distance >= best.distance) return;
      if (placed.some((other) => Math.hypot(other.x - x, other.z - z) < size(other) + r - 1e-6)) return;
      Object.assign(best, { x, z, distance });
    };
    if (placed.length === 0) consider(0, 0);
    for (let i = 0; i < placed.length; i++) {
      const a = placed[i];
      const ra = size(a) + r;
      // Touching one...
      for (let step = 0; step < 12; step++) {
        const angle = (step / 12) * Math.PI * 2;
        consider(a.x + ra * Math.cos(angle), a.z + ra * Math.sin(angle));
      }
      // ...or nestled between two.
      for (let j = i + 1; j < placed.length; j++) {
        const b = placed[j];
        const rb = size(b) + r;
        const gap = Math.hypot(b.x - a.x, b.z - a.z);
        if (gap > ra + rb || gap < Math.abs(ra - rb) || gap === 0) continue;
        const along = (ra * ra - rb * rb + gap * gap) / (2 * gap);
        const across = Math.sqrt(Math.max(ra * ra - along * along, 0));
        const [ux, uz] = [(b.x - a.x) / gap, (b.z - a.z) / gap];
        const [mx, mz] = [a.x + ux * along, a.z + uz * along];
        consider(mx - uz * across, mz + ux * across);
        consider(mx + uz * across, mz - ux * across);
      }
    }
    node.x = best.x;
    node.z = best.z;
    placed.push(node);
  }
}

function byHours(a: Node, b: Node): number {
  return b.hours - a.hours || a.game.id.localeCompare(b.game.id);
}

/** "128 h · 34 / 51", "45 min", "1,337 h · Perfect", "Not played yet". */
function labelLine(game: Game): string {
  const minutes = game.playtime ?? 0;
  const time =
    minutes <= 0 ? "Not played yet" : minutes < 60 ? `${minutes} min` : `${Math.round(minutes / 60).toLocaleString("en-US")} h`;
  const record = game.achievements;
  if (!record || record.total === 0) return time;
  return `${time} · ${record.unlocked >= record.total ? "Perfect" : `${record.unlocked} / ${record.total}`}`;
}
