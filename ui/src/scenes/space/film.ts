// The quiet screen's film: one long pass through the system after another, each
// a single slow move of the camera, low over the plane of the orbits, the way a
// ship goes by. What is near slides past quickly and large, what is far hardly
// moves. Before a pass is over the next one melts in, seen from the other side
// and going the other way. The camera never stands still, so no picture stays
// in an OLED screen.

import { cubicInOut } from "svelte/easing";

/** How the scene is seen. */
export interface View {
  /** The point of the plane looked at. */
  cx: number;
  cz: number;
  /** Zoom: log of CSS px per world unit (at the point looked at). */
  zoom: number;
  /** Where that point is on screen (CSS px). */
  ox: number;
  oy: number;
  /** How far the scene is turned round that point (radians). */
  turn: number;
  /** How high the plane is seen from (radians). */
  tilt: number;
  /** One over how far the camera is from that point (world units); 0: from very far away, near and far just as large. */
  lens: number;
}

/** One view of the scene, and how strongly it shows. */
export interface Shot {
  view: View;
  alpha: number;
  /** How far the stars have drifted in it (a fraction of the screen)... */
  starShift: [number, number];
  /** ...and how far the camera has gone by them, the nearer ones more; none: they are all as far. */
  starsBy: number | null;
}

/** A pass takes this long (s), and melts into the next one over the last of it. */
const PASS_S = 75;
const MELT_S = 7;
/** The camera is this far from the point it looks at (world units: the most played game's radius is 1)... */
const DISTANCE = [11, 16];
/** ...which has this much of the scene round it from top to bottom, as a share of that distance: the lens. */
const LENS = 0.62;
/** ...looking down on the plane from this high as it sets off, and as it gets there (radians), or the other way round. */
const LOW = (6 * Math.PI) / 180;
const HIGH = (15 * Math.PI) / 180;
/** It goes by the sun this far in front of it or behind it (a share of the system's reach)... */
const BESIDE = 0.25;
/** ...from this far on one side to as far on the other. */
const ACROSS = 0.55;
/** The least of that way (world units), for a small system. */
const LEAST_WAY = 3.5;
/** On its way it looks round by this much (radians), first ahead, then back. */
const LOOK_ROUND = 0.6;
/** The next pass is from right across, give or take this much (radians). */
const ASIDE = 0.45;
/** The point looked at is this far down the screen. */
const MIDDLE = 0.6;
/** The stars go by at this part of its pace. */
const STARS_BY = 0.05;

interface Pass {
  /** Seconds since it began. */
  passed: number;
  /** Which side it is seen from (radians), and which way it goes on screen. */
  side: number;
  way: 1 | -1;
  /** It comes down on its way, or goes up. */
  sinks: boolean;
  distance: number;
  beside: number;
}

const between = ([low, high]: number[]) => low + (high - low) * Math.random();

export class Film {
  private passes: Pass[] = [this.pass(Math.random() * Math.PI * 2, Math.random() < 0.5 ? 1 : -1)];

  /** Goes on by `dt` seconds. */
  step(dt: number): void {
    for (const pass of this.passes) pass.passed += dt;
    const last = this.passes[this.passes.length - 1];
    if (last.passed >= PASS_S - MELT_S) this.passes.push(this.pass(last.side + Math.PI + between([-ASIDE, ASIDE]), last.way === 1 ? -1 : 1));
    this.passes = this.passes.filter(({ passed }) => passed < PASS_S);
  }

  /** What is seen now on a screen of this size (CSS px), of a system reaching this far from its middle; the shot melting in last. */
  shots(width: number, height: number, reach: number): Shot[] {
    const coming = this.passes[1];
    const melted = coming ? cubicInOut(coming.passed / MELT_S) : 0;
    return this.passes.map((pass) => ({
      ...this.see(pass, width, height, reach),
      alpha: pass === coming ? melted : 1 - melted,
    }));
  }

  private pass(side: number, way: 1 | -1): Pass {
    return { passed: 0, side, way, sinks: Math.random() < 0.5, distance: between(DISTANCE), beside: between([-BESIDE, BESIDE]) };
  }

  private see(pass: Pass, width: number, height: number, reach: number): Omit<Shot, "alpha"> {
    const { side, way, sinks, distance } = pass;
    // From -1 to 1, always at the same pace.
    const on = (pass.passed / PASS_S) * 2 - 1;
    const at = on * way;
    const along = at * Math.max(reach * ACROSS, LEAST_WAY);
    const beside = pass.beside * reach;
    const [cos, sin] = [Math.cos(side), Math.sin(side)];
    const turn = side - at * (LOOK_ROUND / 2);
    const tilt = (LOW + HIGH) / 2 + ((sinks ? -on : on) * (HIGH - LOW)) / 2;
    const k = height / (distance * LENS);
    return {
      view: {
        cx: along * cos + beside * sin,
        cz: -along * sin + beside * cos,
        zoom: Math.log(k),
        ox: width / 2,
        oy: height * MIDDLE,
        turn,
        tilt,
        lens: 1 / distance,
      },
      // As the camera turns, all that is very far away moves alike.
      starShift: [(-turn * height) / LENS / width, -tilt / LENS],
      starsBy: (-along * k * STARS_BY) / width,
    };
  }
}
