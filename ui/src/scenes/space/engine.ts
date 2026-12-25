// The space scene's engine: one loop that moves the camera, places every body
// and draws. It only runs while the scene can be seen: at the screen's own
// rate while something is steered, settling or lighting up, at about 60 frames
// a second while the system just turns. Behind another screen, once it is wholly
// out of focus, it stops: whoever shows it there asks for each picture (picture).
//
// It wakes and goes away with avalon. Behind the name the stars come out and
// the system already shows, dimmed; as the name goes it comes up to full
// light. Going away it fades out softly. The game being started glows
// stronger until it comes up.

import { cubicInOut, cubicOut } from "svelte/easing";
import { dragged, steer } from "../../lib/input";
import { BEAT_MS, EARLY_MS } from "../../lib/drift";
import { duration } from "../../lib/motion";
import { pace } from "../../lib/pace";
import { settings } from "../../lib/settings.svelte";
import type { Power } from "../../lib/stage.svelte";
import { Labels, type Disc, type Label } from "./labels";
import { knownPalette, findPalettes, NEUTRAL, SWATCHES, type Palette } from "./palette";
import { BEACON_REACH, BODY_FLOATS, createRenderer, ORBIT_FLOATS, SOFT_LINES, type Renderer } from "./renderer";
import { random } from "./random";
import type { Body, Orbit, System } from "./system";

/** The plane is seen from this high (radians): a shallow look, as across a table... */
const ELEVATION = (22 * Math.PI) / 180;
const SIN = Math.sin(ELEVATION);
/** ...and while exploring, tilted anywhere from nearly level to nearly from above. */
const TILT_LOW = (6 * Math.PI) / 180;
const TILT_HIGH = (75 * Math.PI) / 180;

/** The smallest a body is drawn (radius, CSS px), so even an unplayed game stays a visible point. */
const MIN_RADIUS = 1.4;

/** Room kept free (fractions of the screen height): above the system, and between it and the row. */
const TOP = 0.05;
const ABOVE_ROW = 0.03;
/** ...and at each side (fractions of the width). */
const SIDE = 0.05;
/** Without a row (other screens), the system keeps above this line (fraction of the height). */
const NO_ROW = 0.62;
/** Names keep below the top bar (fraction of the height). */
const NAMES_TOP = 0.11;

/** At home it is nearer than it would just fit: the outermost planets may go past the edges, all of them grow. */
const HOME_ZOOM = 1.35;
/** Behind another screen the scene is out of focus and nearer, with the whole height of the screen to itself: this much
    larger than it would just fit... */
const SOFT_ZOOM = 1.6;
/** ...and going out of focus, or back into it, takes this long (s). */
const SOFT_S = duration.soften / 1000;

/** While exploring: zoom range, in times the view it starts from. */
const ZOOM_OUT = 0.7;
const ZOOM_IN = 80;
/** Past this zoom the names come, whole; back under the second they go, whole, so at the edge they do not flicker. */
const NAMES_FROM = 1.9;
const NAMES_UNTIL = 1.7;
/** On the way to a game looked for they wait until the camera is this near it (of its zoom, a logarithm). */
const NAMES_NEAR = 0.12;
/** A full tilt pans this many screen heights a second; a full trigger zooms this many times a second. */
const PAN_SPEED = 0.6;
const ZOOM_SPEED = 2.2;
/** A full tilt of the right stick turns the scene this fast across, and tilts it this fast up and down (radians a second). */
const TURN_SPEED = 0.7;
const TILT_SPEED = 0.5;
/** Two fingers on a touchpad: how far round (radians) for a screen's height of their way. */
const FINGER_TURN = 1.4;
const FINGER_TILT = 0.8;
/** The camera follows with this time constant (s): it eases in and never overshoots. */
const FOLLOW_S = 0.16;

/** A game looked for is gone to with this (slower) time constant (s), until it stands this large (its radius, a share
    of the screen's height). */
const FIND_S = 0.55;
const FOUND_RADIUS = 0.13;

/** The quiet screen: the camera travels from body to body. It is under way to each this long (s)... */
const LEG_S = 42;
/** ...setting off and arriving with this time constant (s), twice over, so it never starts or stops, only leans... */
const ROAD_S = 7;
/** ...always going round a little (radians a second)... */
const ROAD_TURN = 0.022;
/** ...seeing the body it comes to this large (its radius, shares of the screen's height), from this high (radians)... */
const ROAD_RADIUS = [0.05, 0.13];
const ROAD_TILT = [(12 * Math.PI) / 180, (42 * Math.PI) / 180];
/** ...but from no nearer than this (times the view of it all); every third time it sees it all, a little nearer than usual. */
const ROAD_NEAREST = 16;
const ROAD_WIDE = 1.25;
/** On the way there it stands back, so where it goes is never further from the middle than this (a share of the height). */
const ROAD_SIGHT = 0.36;
/** One of this many largest is gone to. */
const ROAD_BODIES = 14;
/** When it is over the camera comes back with this time constant (s). */
const BACK_S = 0.4;
/** It is drawn at every second beat. */
const ROAD_BEATS = 2;

/** Stars drift by this part of the camera's moves, as if very far away... */
const PARALLAX = 0.04;
/** ...and by this part of the screen for each radian it turns or tilts. */
const TURN_PARALLAX = 0.08;
/** Orbit lines at their faintest (they brighten behind their bodies). */
const ORBIT_ALPHA = 0.085;
/** ...and this much stronger out of focus, where a fine line would be lost. */
const ORBIT_SOFT = 3.5;
/** When the games change: bodies glide to their new place in this long (s)... */
const MOVE_S = 1.6;
/** ...and new ones fade in, and colours found later blend in, about this long. */
const FADE_S = 0.9;
/** The game being started glows this much more (glow is 0 to 1 by hours)... */
const START_GLOW = 9;
/** ...coming up to it over this long (s). */
const START_GLOW_S = 0.9;
/** Its beacon breathes slowly, once in this long (s), never fainter than this share of its full light. */
const BEACON_BREATH_S = 2.6;
const BEACON_LOW = 0.6;
/** While nothing is steered or settling the scene keeps the beat of everything calm (drift.ts), sixty a second, so it
    and the theme's lights take one drawing of the screen together. Only a screen with less than this between its frames
    (ms), this many times, is fast enough for that; any other draws every frame of its own. */
const FAST_SCREEN_MS = 13;
const SURELY_FAST = 10;
/** Longest step of time in one frame (s), so a pause never makes things jump. */
const MAX_STEP_S = 0.1;

/** As avalon starts, the stars come out over this long (s), like eyes getting used to the dark. */
const STARS_S = 2;
/** Behind the name the system already shows, this lit (0 to 1), so it is never an empty wait... */
const BOOT_LIT = 0.45;
/** ...and fading in as avalon wakes, and out as it goes away, takes this long (s). */
const WAKE_S = duration.lightUp / 1000;
const SLEEP_S = duration.sleep / 1000;

/** A wanderer crosses the sky in about this long (s), each at its own pace (0.75x to 1.25x)... */
const WANDER_CROSS_S = 150;
/** ...turns toward where it is headed with this time constant (s), so every bend is soft... */
const WANDER_TURN_S = 1.6;
/** ...keeps this far from the system and from other wanderers (a share of the screen's width)... */
const WANDER_CLEAR = 0.008;
/** ...and starts bending round them this far before. */
const WANDER_SIGHT = 0.05;

/**
 * How fast each body turns on its own axis (radians a second): like real
 * planets, the big ones slowly, the small ones quicker, from the largest to
 * the smallest; each a little faster or slower than its size says, and now
 * and then one turns the other way round (as Venus does).
 */
const SPIN_LARGEST = 0.06;
const SPIN_SMALLEST = 0.5;
/** Each body's own pace: between these times what its size says. */
const SPIN_SPREAD = [0.6, 1.4];
/** This share turns backwards. */
const SPIN_BACKWARDS = 0.15;

export interface Layout {
  exploring: boolean;
  /** Top of the home row (CSS px), or null when there is none. */
  shelfTop: number | null;
  /** How the row moves to it (a motion template); the scene's room moves with it. */
  shelfMotion: "scene" | "descent";
  /** Another screen is in front: out of focus. */
  soft: boolean;
  /** The quiet screen: the camera travels by itself. */
  journey: boolean;
}

/** The motion templates' curves (motion.ts), for the room moving with the row. */
const CURVES = { scene: cubicOut, descent: cubicInOut };

/** A body as it moves: where it is on its orbit, its colours, and how it is changing. */
interface Live {
  body: Body;
  /** Where on its orbit (radians). */
  angle: number;
  palette: Palette;
  target: Palette;
  /** Fades in when new. */
  alpha: number;
  /** How far it has come up to the stronger glow of a game starting (0 to 1). */
  boost: number;
  /** Where it was when the games changed, while it glides to its new place. */
  from: { x: number; z: number; radius: number } | null;
  glide: number;
  /** How it moves now (world units a second). */
  vx: number;
  vz: number;
  /** A wanderer has its place in the sky (it gets one the first time it moves). */
  placed: boolean;
  /** Its place among the wanderers, from the left. */
  rank: number;
  /** A wanderer fades out past the edge of the screen and comes back in at the other (0 to 1). */
  edge: number;
  x: number;
  z: number;
  radius: number;
}

interface View {
  /** The point of the plane looked at. */
  cx: number;
  cz: number;
  /** Zoom: log of CSS px per world unit. */
  zoom: number;
  /** Where that point is on screen (CSS px). */
  ox: number;
  oy: number;
  /** How far the scene is turned round that point (radians). */
  turn: number;
  /** How high the plane is seen from (radians). */
  tilt: number;
}

export class Space {
  private readonly renderer: Renderer | null;
  /** Draws it wholly out of focus, on a small canvas of its own; made when first asked for. */
  private behind: { canvas: HTMLCanvasElement; renderer: Renderer | null } | null = null;
  private readonly labels: Labels;
  private lives: Live[] = [];
  /** The wanderers from left to right, and the bodies they go round (those with others circling them, and on their own). */
  private wanderers: Live[] = [];
  private obstacles: Live[] = [];
  /** The largest wanderer's radius. */
  private widest = 0;
  private orbits: Orbit[] = [];
  private halfWidth = 2;
  private halfDepth = 2;
  /** The sky the wanderers cross, in world units: the screen as the home view sees it from furthest away. It only ever
      widens: were it to close in as the row steps down, whoever is out by its edge would be put in at the other. */
  private readonly sky = { left: -2, right: 2, near: -2, far: 2 };
  /** It is still to be measured: the screen or the first system is new. */
  private skyNew = true;
  private layout: Layout = { exploring: false, shelfTop: null, shelfMotion: "scene", soft: false, journey: false };
  /** The body travelled to (null: all of them) and how it is seen, for how much longer (s), and how many there were before. */
  private readonly road = { to: null as Live | null, zoom: 0, tilt: ELEVATION, left: 0, legs: 0 };
  /** What was explored when the quiet screen came: the camera goes back there. */
  private explored: View | null = null;
  /** The camera is on its way back from travelling. */
  private returning = false;
  /** The row on its way to where it rests: the room above it follows along. */
  private shelfMove: { from: number; elapsed: number } | null = null;
  private width = 1;
  private height = 1;
  /** The view the camera eases toward, and where it is now. */
  private readonly aim: View = { cx: 0, cz: 0, zoom: 0, ox: 0, oy: 0, turn: 0, tilt: ELEVATION };
  private readonly camera: View = { cx: 0, cz: 0, zoom: 0, ox: 0, oy: 0, turn: 0, tilt: ELEVATION };
  /** The zoom that frames the whole system (what exploring starts from). */
  private fit = 0;
  private readonly starShift: [number, number] = [0, 0];
  private time = (Date.now() / 1000) % 100_000;
  private stopPalettes = () => {};

  private power: Power = "booting";
  /** Told where avalon is at least once. */
  private powered = false;
  /** How far avalon has woken: 0 dark (only stars), 1 fully lit. */
  private lit = 0;
  /** How far out of focus the scene is (0 to 1). */
  private soft = 0;
  /** It is wholly out of focus and its camera has arrived, as last told. */
  private softened = false;
  private starting: string | null = null;
  /** The game looked for, while the camera stays with it. */
  private found: string | null = null;
  /** Where that body was when the camera last went after it. */
  private foundAt: { x: number; z: number } | null = null;
  /** How far the stars have come out (0 to 1). */
  private stars = 0;

  private awake = false;
  /** Something else has the front (a game, another window): avalon was left once it was running. */
  private left = false;
  private frameId = 0;
  /** Waiting for the next beat (calm); 0 when not. */
  private waitId = 0;
  private last = 0;
  /** When the screen last had a frame for us, and how many came as fast as only a fast screen's do. */
  private lastFrame = 0;
  private quickFrames = 0;
  /** Nothing is steered or settling: the loop may go at the calm rate. */
  private calm = false;

  /** The camera has been placed once (it eases only from then on). */
  private framed = false;

  /** It is zoomed in far enough for names. */
  private named = false;

  // Reused every frame.
  private bodyData = new Float32Array(0);
  private orbitData = new Float32Array(0);
  /** Per body: where it is on screen (CSS px), its radius there and its depth... */
  private screen = new Float64Array(0);
  /** ...and how strongly it shows. */
  private alphas = new Float32Array(0);
  private readonly order: number[] = [];
  private readonly near: Live[] = [];

  constructor(
    canvas: HTMLCanvasElement,
    names: HTMLCanvasElement,
    /** Told when it stands wholly out of focus, and when it no longer does. */
    private readonly onSoftened: (softened: boolean) => void,
  ) {
    this.renderer = createRenderer(canvas);
    this.labels = new Labels(names);
    this.resize();
    window.addEventListener("resize", this.resize);
    document.addEventListener("visibilitychange", this.wake);
    window.addEventListener("focus", this.onFocus);
    window.addEventListener("blur", this.onBlur);
  }

  /** The games changed: bodies glide to their new places, new ones fade in. */
  setSystem(system: System): void {
    const before = new Map(this.lives.map((live) => [live.body.game.id, live]));
    const first = this.lives.length === 0;
    if (first) this.skyNew = true;
    const was = { bodies: this.lives.map((live) => live.body), orbits: this.orbits };
    this.lives = system.bodies.map((body) => {
      const old = before.get(body.game.id);
      const palette = old?.palette ?? knownPalette(body.game) ?? NEUTRAL;
      const glides = old !== undefined && moved(old.body, was, body, system);
      const orbit = system.orbits[body.orbit];
      const wanders = body.tier === -1;
      return {
        body,
        angle: old && !glides ? old.angle : body.phase + (orbit?.speed ?? 0) * this.time,
        palette,
        target: old?.target ?? palette,
        alpha: old?.alpha ?? (first ? 1 : 0),
        boost: old?.boost ?? 0,
        // Only what changed glides; the rest goes on as it was. A game that
        // starts to wander sets off from where it was.
        from: !wanders && glides ? { x: old.x, z: old.z, radius: old.radius } : wanders ? null : (old?.from ?? null),
        glide: glides ? 0 : (old?.glide ?? 0),
        vx: old?.vx ?? 0,
        vz: old?.vz ?? 0,
        placed: old !== undefined,
        rank: 0,
        edge: old?.edge ?? 1,
        x: old?.x ?? body.x,
        z: old?.z ?? body.z,
        radius: wanders ? body.radius : (old?.radius ?? body.radius),
      };
    });
    this.wanderers = this.lives.filter(({ body }) => body.tier === -1);
    this.obstacles = this.lives.filter(({ body }) => body.tier !== -1 && body.reach > 0);
    this.widest = Math.max(0, ...this.wanderers.map((live) => live.radius));
    this.orbits = system.orbits;
    this.halfWidth = system.halfWidth;
    this.halfDepth = system.halfDepth;

    this.stopPalettes();
    this.stopPalettes = findPalettes(
      this.lives.map((live) => live.body.game),
      (game, palette) => {
        const live = this.lives.find((other) => other.body.game.id === game.id);
        if (live) live.target = palette;
        this.stir();
      },
    );
    this.frame();
    this.stir();
  }

  setLayout(layout: Layout): void {
    const entering = layout.exploring && !this.layout.exploring;
    const from = this.shelfLine();
    const { journey } = this.layout;
    if (layout.journey && !journey) {
      this.explored = this.layout.exploring ? { ...this.aim } : null;
      Object.assign(this.road, { left: 0, legs: 0 });
    } else if (journey && !layout.journey) {
      this.returning = true;
      if (this.explored) {
        Object.assign(this.aim, this.explored);
        this.camera.turn = this.aim.turn + shortWay(this.camera.turn - this.aim.turn);
      }
    }
    this.layout = layout;
    // The room above the row moves as the row does, from wherever it is now.
    this.shelfMove = from !== null && layout.shelfTop !== null && from !== layout.shelfTop ? { from, elapsed: 0 } : null;
    this.frame();
    if (entering) Object.assign(this.aim, { cx: 0, cz: 0, zoom: this.home(), turn: 0, tilt: ELEVATION });
    this.stir();
  }

  /** Where avalon is: the scene lights up as it wakes and goes out as it goes away. */
  setPower(power: Power): void {
    // Coming into an avalon already running (the scene was replaced): lit at once.
    if (!this.powered && power === "on") this.lit = this.stars = 1;
    this.powered = true;
    this.power = power;
    this.stir();
    // Waking and going away are always seen, whatever has the front.
    if (power !== "on") this.left = false;
    this.wake();
  }

  /** Exploring: goes to a game's body and stays with it until something is steered. */
  setFound(id: string | null): void {
    this.found = id;
    this.foundAt = null;
    this.stir();
  }

  /** The game being started (it glows stronger), or null. */
  setStarting(id: string | null): void {
    this.starting = id;
    this.stir();
    this.wake();
  }

  /** Whether the scene can be seen at all (nothing covers it); it rests otherwise. */
  setAwake(awake: boolean): void {
    this.awake = awake;
    this.wake();
  }

  /** Wholly out of focus, `dt` seconds on, as a small picture (null where it cannot be drawn). To be copied at once:
      a WebGL canvas is empty again after its frame. */
  picture(dt: number): HTMLCanvasElement | null {
    if (!this.behind) {
      const canvas = document.createElement("canvas");
      this.behind = { canvas, renderer: createRenderer(canvas) };
      this.sizeBehind();
    }
    const { canvas, renderer } = this.behind;
    if (!renderer) return null;
    this.draw(Math.min(dt, MAX_STEP_S), renderer);
    return canvas;
  }

  private sizeBehind() {
    this.behind?.renderer?.resize(this.width, this.height, Math.min(SOFT_LINES / this.height, window.devicePixelRatio || 1));
  }

  destroy(): void {
    this.stop();
    this.stopPalettes();
    window.removeEventListener("resize", this.resize);
    document.removeEventListener("visibilitychange", this.wake);
    window.removeEventListener("focus", this.onFocus);
    window.removeEventListener("blur", this.onBlur);
    this.renderer?.destroy();
    this.behind?.renderer?.destroy();
  }

  // Only leaving a running avalon rests the scene. Never having had the focus
  // does not: avalon can open on screen without it (Windows gives it on the
  // first click or key), and the scene must be there all the same.
  private readonly onFocus = () => {
    this.left = false;
    this.wake();
  };

  private readonly onBlur = () => {
    this.left = this.power === "on";
    this.wake();
  };

  /** Runs the loop while the scene can be seen; stops it otherwise. */
  private readonly wake = () => {
    // A game starting takes the focus long before it can be seen: avalon is
    // still what is on screen, and goes on until it is hidden.
    const run = this.awake && document.visibilityState === "visible" && (!this.left || this.starting !== null);
    if (run && !this.frameId && !this.waitId) {
      this.last = performance.now();
      this.next();
    } else if (!run) this.stop();
  };

  private readonly next = () => {
    this.waitId = 0;
    this.frameId = requestAnimationFrame(this.tick);
  };

  private stop() {
    cancelAnimationFrame(this.frameId);
    clearTimeout(this.waitId);
    this.frameId = this.waitId = 0;
  }

  /** Something is about to move: no waiting for the beat. */
  private stir() {
    this.calm = false;
    if (!this.waitId) return;
    clearTimeout(this.waitId);
    this.next();
  }

  private readonly resize = () => {
    // Maybe on another screen now.
    this.quickFrames = 0;
    const dpr = window.devicePixelRatio || 1;
    this.width = window.innerWidth;
    this.height = window.innerHeight;
    this.renderer?.resize(this.width, this.height, dpr);
    this.sizeBehind();
    this.labels.resize(this.width, this.height, dpr);
    this.skyNew = true;
    this.frame();
    Object.assign(this.camera, this.aim);
    this.stir();
    // Drawn at once, so the canvas is never blank at its new size (also at rest under a menu).
    if (this.frameId || this.waitId || this.soft > 0) this.draw(0);
  };

  /** The top of the row as the scene follows it (CSS px), or null when there is none. */
  private shelfLine(): number | null {
    const to = this.layout.shelfTop;
    if (!this.shelfMove || to === null) return to;
    const { from, elapsed } = this.shelfMove;
    const t = Math.min(elapsed / duration[this.layout.shelfMotion], 1);
    return from + (to - from) * CURVES[this.layout.shelfMotion](t);
  }

  /** Moves the room along with the row. Returns whether it is still moving. */
  private followShelf(dt: number): boolean {
    if (!this.shelfMove) return false;
    this.shelfMove.elapsed += dt * 1000;
    if (this.shelfMove.elapsed >= duration[this.layout.shelfMotion]) this.shelfMove = null;
    this.frame();
    return true;
  }

  /** How near it is while not explored. */
  private home(): number {
    return this.fit + (this.layout.soft ? 0 : Math.log(HOME_ZOOM));
  }

  /** Where the system sits: centred in the room above the row, as large as fits (and at home a little nearer). */
  private frame() {
    const { soft } = this.layout;
    const top = this.height * TOP;
    const bottom = soft ? this.height - top : (this.shelfLine() ?? this.height * NO_ROW) - this.height * ABOVE_ROW;
    const room = Math.max(bottom - top, this.height * 0.2);
    const fits = Math.min((this.width * (1 - 2 * SIDE)) / (2 * this.halfWidth), room / (2 * this.halfDepth * SIN));
    const wasFit = this.fit;
    this.fit = Math.log(fits * (soft ? SOFT_ZOOM : 1));
    this.aim.ox = this.width / 2;
    this.aim.oy = top + room / 2;
    // Travelling it goes its own way.
    if (this.layout.journey) return;
    if (!this.layout.exploring) {
      const zoom = this.home();
      const k = Math.exp(zoom);
      Object.assign(this.aim, { cx: 0, cz: 0, zoom, turn: 0, tilt: ELEVATION });
      // (Out of focus the wanderers go on crossing the same one.)
      if (!soft) this.widenSky(k);
      // Turned back the short way, however many times round it went.
      this.camera.turn = shortWay(this.camera.turn);
    }
    // Exploring: the zoom keeps its place relative to the new framing.
    else this.aim.zoom = this.clampZoom(this.aim.zoom + this.fit - wasFit);
    if (!this.framed) Object.assign(this.camera, this.aim);
    this.framed = true;
  }

  /** The sky takes in all of the screen as it is seen from home, `k` CSS px to a world unit. */
  private widenSky(k: number) {
    const { sky, aim } = this;
    const seen = {
      left: -aim.ox / k,
      right: (this.width - aim.ox) / k,
      near: -(this.height - aim.oy) / (SIN * k),
      far: aim.oy / (SIN * k),
    };
    if (this.skyNew) Object.assign(sky, seen);
    this.skyNew = false;
    sky.left = Math.min(sky.left, seen.left);
    sky.right = Math.max(sky.right, seen.right);
    sky.near = Math.min(sky.near, seen.near);
    sky.far = Math.max(sky.far, seen.far);
  }

  private clampZoom(zoom: number): number {
    return Math.min(Math.max(zoom, this.fit + Math.log(ZOOM_OUT)), this.fit + Math.log(ZOOM_IN));
  }

  private readonly tick = (now: number) => {
    if (now - this.lastFrame < FAST_SCREEN_MS) this.quickFrames++;
    else if (this.quickFrames < SURELY_FAST) this.quickFrames = 0;
    this.lastFrame = now;
    const fast = this.quickFrames >= SURELY_FAST;
    const elapsed = now - this.last;
    const { journey } = this.layout;
    const beat = journey ? Math.max(ROAD_BEATS * BEAT_MS, pace.beat) : BEAT_MS;
    const beatOf = (at: number) => Math.floor((at - pace.grid) / beat);
    const slow = journey || (this.calm && fast);
    if (slow && beatOf(now) === beatOf(this.last)) {
      this.next();
      return;
    }
    this.last = now;
    this.draw(Math.min(elapsed / 1000, MAX_STEP_S));
    // Calm, nothing at all runs until just before the next beat.
    const wait = pace.grid + (beatOf(now) + 1) * beat - EARLY_MS - performance.now();
    if (slow && wait > 1) {
      this.frameId = 0;
      this.waitId = window.setTimeout(this.next, wait);
    } else this.next();
  };

  /** The beacon of a game starting (0 to 1): it comes up with the stronger glow and breathes slowly. */
  private beaconOf(live: Live): number {
    if (live.boost <= 0) return 0;
    const breath = 0.5 - 0.5 * Math.cos((this.time / BEACON_BREATH_S) * Math.PI * 2);
    return smoothstep(0, 1, live.boost) * (BEACON_LOW + (1 - BEACON_LOW) * breath);
  }

  /** With the renderer for behind another screen it is wholly out of focus, whatever it is itself. */
  private draw(dt: number, renderer = this.renderer) {
    this.time += dt;
    const following = this.followShelf(dt);
    const settling = this.steerCamera(dt) || following;
    const changing = this.move(dt);
    const lighting = this.light(dt);
    const focusing = this.focus(dt);

    const view = this.camera;
    // Every body fades in (and out) together.
    const light = smoothstep(0, 1, this.lit);
    const { cx, cz, ox, oy } = view;
    const k = Math.exp(view.zoom);
    const ct = Math.cos(view.turn);
    const st = Math.sin(view.turn);
    const sin = Math.sin(view.tilt);
    const cos = Math.cos(view.tilt);
    const depthRange = (Math.hypot(this.halfWidth, this.halfDepth) + 2) * 3;
    const count = this.lives.length;
    if (this.screen.length < count * 4) {
      this.bodyData = new Float32Array(count * BODY_FLOATS);
      this.orbitData = new Float32Array(count * ORBIT_FLOATS);
      this.screen = new Float64Array(count * 4);
      this.alphas = new Float32Array(count);
    }

    // Every body on screen, far ones first.
    const screen = this.screen;
    const order = this.order;
    order.length = 0;
    // Names only show while exploring, zoomed in; otherwise nothing is made ready for them.
    const near = Math.exp(view.zoom - this.fit) > (this.named ? NAMES_UNTIL : NAMES_FROM);
    const arrived = this.named || !this.found || Math.abs(this.aim.zoom - view.zoom) < NAMES_NEAR;
    this.named = this.layout.exploring && !this.layout.journey && this.lit >= 1 && near && arrived;
    const names = this.named || this.labels.showing;
    const labels: Label[] = [];
    const discs: Disc[] = [];
    for (let i = 0; i < count; i++) {
      const live = this.lives[i];
      const alpha = live.alpha * light * smoothstep(0, 1, live.edge);
      this.alphas[i] = alpha;
      if (alpha <= 0.002) continue;
      // Turned round the point looked at.
      const dx = live.x - cx;
      const dz = live.z - cz;
      const across = dx * ct - dz * st;
      const deep = dx * st + dz * ct;
      const x = ox + across * k;
      const y = oy - deep * sin * k;
      const r = Math.max(live.radius * k, MIN_RADIUS);
      // Room for its glow, which reaches up to 4.5 radii out (further while starting, and its beacon too).
      const room = Math.max(r * (1 + 3.5 * glowOf(live)), live.boost > 0 ? r + BEACON_REACH * this.height : 0);
      if (x + room < 0 || x - room > this.width || y + room < 0 || y - room > this.height) continue;
      screen.set([x, y, r, (deep * cos) / depthRange], i * 4);
      order.push(i);
      if (!names) continue;
      discs.push({ x, y, r });
      labels.push({ id: live.body.game.id, title: live.body.game.title, line: live.body.line, x, y, r, priority: live.radius, main: live.body.tier === 0 });
    }
    order.sort((a, b) => screen[b * 4 + 3] - screen[a * 4 + 3]);

    const data = this.bodyData;
    for (let slot = 0; slot < order.length; slot++) {
      const i = order[slot];
      const live = this.lives[i];
      const at = slot * BODY_FLOATS;
      const r = screen[i * 4 + 2];
      data.set([screen[i * 4], screen[i * 4 + 1], r, screen[i * 4 + 3]], at);
      data.set(live.palette, at + 4);
      data.set([this.alphas[i], glowOf(live), r / k / depthRange, (live.body.seed % 1000) / 1000], at + 4 + SWATCHES * 4);
      data.set([this.beaconOf(live), spinOf(live.body), 0, 0], at + 8 + SWATCHES * 4);
    }

    // The orbits, each round where its body is now.
    let orbitCount = 0;
    const orbitAlpha = ORBIT_ALPHA * (1 + (ORBIT_SOFT - 1) * this.soft);
    for (const orbit of this.orbits) {
      const parent = this.lives[orbit.parent];
      const first = this.lives[orbit.first];
      const alpha = orbitAlpha * Math.min(this.alphas[orbit.parent], this.alphas[orbit.first]);
      if (alpha <= 0.001) continue;
      this.orbitData.set(
        [parent.x, parent.z, orbit.distance, alpha, first.angle % (Math.PI * 2), orbit.count],
        orbitCount * ORBIT_FLOATS,
      );
      orbitCount++;
    }

    renderer?.draw({
      time: this.time,
      projection: { cx, cz, k, ox, oy, sin, cos, depth: depthRange, turn: view.turn },
      starShift: this.starShift,
      starAlpha: smoothstep(0, 1, this.stars),
      bodies: data,
      bodyCount: order.length,
      orbits: this.orbitData,
      orbitCount,
      soft: renderer === this.renderer ? cubicOut(this.soft) : 1,
    });

    if (names) {
      const band = {
        top: this.height * NAMES_TOP,
        bottom: (this.shelfLine() ?? this.height * NO_ROW) - this.height * ABOVE_ROW,
      };
      this.labels.update(labels, this.named, settling, band, discs, dt);
    }

    this.calm = !this.layout.exploring && !settling && !changing && !this.labels.showing && !lighting && !focusing;
    const softened = this.soft === 1 && !settling;
    if (softened !== this.softened) this.onSoftened((this.softened = softened));
  }

  /** Goes out of focus behind another screen, and back into it. Returns whether it still is. */
  private focus(dt: number): boolean {
    const target = this.layout.soft ? 1 : 0;
    if (this.soft < target) this.soft = Math.min(this.soft + dt / SOFT_S, target);
    else if (this.soft > target) this.soft = Math.max(this.soft - dt / SOFT_S, target);
    return this.soft !== target;
  }

  /** Brings the light toward where avalon is. Returns whether it is still changing. */
  private light(dt: number): boolean {
    const target = this.power === "waking" || this.power === "on" ? 1 : this.power === "booting" ? BOOT_LIT : 0;
    if (this.lit < target) this.lit = Math.min(this.lit + dt / WAKE_S, target);
    else if (this.lit > target) this.lit = Math.max(this.lit - dt / SLEEP_S, target);
    this.stars = Math.min(this.stars + dt / STARS_S, 1);
    return this.lit !== target || this.stars < 1;
  }

  /** The quiet screen: the camera's aim leans on toward the next body, and round. */
  private travel(dt: number) {
    const { road, aim } = this;
    road.left -= dt;
    if (road.left <= 0) {
      const between = ([low, high]: number[]) => low + (high - low) * Math.random();
      const bodies = this.lives.filter((live) => live.body.tier !== -1 && live !== road.to);
      const wide = bodies.length === 0 || road.legs % 3 === 2;
      road.to = wide ? null : bodies.sort((a, b) => b.radius - a.radius)[Math.floor(Math.random() * Math.min(bodies.length, ROAD_BODIES))];
      const near = road.to ? Math.log((between(ROAD_RADIUS) * this.height) / road.to.radius) : -Infinity;
      road.zoom = Math.min(Math.max(near, this.fit + Math.log(ROAD_WIDE)), this.fit + Math.log(ROAD_NEAREST));
      road.tilt = between(ROAD_TILT);
      road.left = LEG_S;
      road.legs++;
    }
    const lean = 1 - Math.exp(-dt / ROAD_S);
    const [x, z] = road.to ? [road.to.x, road.to.z] : [0, 0];
    const far = Math.max(Math.hypot(x - this.camera.cx, z - this.camera.cz), 1e-6);
    const zoom = Math.max(Math.min(road.zoom, Math.log((ROAD_SIGHT * this.height) / far)), this.fit + Math.log(ROAD_WIDE));
    aim.cx += (x - aim.cx) * lean;
    aim.cz += (z - aim.cz) * lean;
    aim.zoom += (zoom - aim.zoom) * lean;
    aim.tilt += (road.tilt - aim.tilt) * lean;
    aim.turn += ROAD_TURN * dt;
  }

  /** Moves the camera toward its aim (steered while exploring). Returns whether it is still moving. */
  private steerCamera(dt: number): boolean {
    const aim = this.aim;
    let steered = false;
    const { journey } = this.layout;
    if (journey) this.travel(dt);
    else if (this.layout.exploring) {
      const input = steer();
      steered = input.x !== 0 || input.y !== 0 || input.zoom !== 0;
      steered = steered || input.turn !== 0 || input.tilt !== 0;
      const finger = dragged();
      steered = steered || Object.values(finger).some((by) => by !== 0);
      if (steered) this.found = null;
      const found = this.found && this.lives.find((live) => live.body.game.id === this.found);
      if (found) {
        Object.assign(aim, { cx: found.x, cz: found.z });
        aim.zoom = Math.log((FOUND_RADIUS * this.height) / found.radius);
        // It moves on all the while: carried along with it, the camera comes to it exactly, never left behind.
        if (this.foundAt) {
          this.camera.cx += found.x - this.foundAt.x;
          this.camera.cz += found.z - this.foundAt.z;
        }
        this.foundAt = { x: found.x, z: found.z };
      }
      aim.zoom = this.clampZoom(aim.zoom + input.zoom * Math.log(ZOOM_SPEED) * dt);
      // As a camera going round: right takes it round to the right, the near side sliding left.
      // Settings can turn the right stick the other way round.
      const way = settings.invertRotation ? -1 : 1;
      aim.turn -= way * input.turn * TURN_SPEED * dt + finger.turn * FINGER_TURN;
      aim.tilt = Math.min(Math.max(aim.tilt + way * input.tilt * TILT_SPEED * dt + finger.tilt * FINGER_TILT, TILT_LOW), TILT_HIGH);
      // The stick moves across and into the screen as it is turned now.
      const k = Math.exp(aim.zoom);
      // A finger on a touchpad holds what is under it, so that goes with it.
      const across = ((input.x * PAN_SPEED * dt - finger.x) * this.height) / k;
      const deep = -((input.y * PAN_SPEED * dt - finger.y) * this.height) / (k * Math.sin(aim.tilt));
      const [ct, st] = [Math.cos(aim.turn), Math.sin(aim.turn)];
      // No further out than the system, or than a wanderer gone to out there.
      aim.cx = clamp(aim.cx + across * ct + deep * st, Math.max(this.halfWidth, Math.abs(aim.cx)));
      aim.cz = clamp(aim.cz - across * st + deep * ct, Math.max(this.halfDepth, Math.abs(aim.cz)));
    }

    const camera = this.camera;
    const before = { cx: camera.cx, cz: camera.cz, turn: camera.turn, tilt: camera.tilt };
    const follow = 1 - Math.exp(-dt / (journey ? ROAD_S : this.returning ? BACK_S : this.found && this.layout.exploring ? FIND_S : FOLLOW_S));
    camera.cx += (aim.cx - camera.cx) * follow;
    camera.cz += (aim.cz - camera.cz) * follow;
    camera.zoom += (aim.zoom - camera.zoom) * follow;
    camera.ox += (aim.ox - camera.ox) * follow;
    camera.oy += (aim.oy - camera.oy) * follow;
    camera.turn += (aim.turn - camera.turn) * follow;
    camera.tilt += (aim.tilt - camera.tilt) * follow;

    // The stars drift a little with the camera.
    const k = Math.exp(camera.zoom);
    const [ct, st] = [Math.cos(camera.turn), Math.sin(camera.turn)];
    const [dx, dz] = [camera.cx - before.cx, camera.cz - before.cz];
    this.starShift[0] -= (((dx * ct - dz * st) * k) / this.width) * PARALLAX + (camera.turn - before.turn) * TURN_PARALLAX;
    this.starShift[1] +=
      (((dx * st + dz * ct) * Math.sin(camera.tilt) * k) / this.height) * PARALLAX - (camera.tilt - before.tilt) * TURN_PARALLAX;

    // Still moving while any part is more than a tenth of a pixel (or a thousandth of the zoom) away.
    const away =
      Math.max(Math.abs(aim.cx - camera.cx), Math.abs(aim.cz - camera.cz)) * k > 0.1 ||
      Math.abs(aim.zoom - camera.zoom) > 0.001 ||
      Math.abs(aim.turn - camera.turn) > 0.0005 ||
      Math.abs(aim.tilt - camera.tilt) > 0.0005 ||
      Math.max(Math.abs(aim.ox - camera.ox), Math.abs(aim.oy - camera.oy)) > 0.1;
    if (!away) {
      Object.assign(camera, aim);
      this.returning = false;
    }
    return steered || away;
  }

  /** Moves every body along its orbit. Returns whether anything is still changing (gliding, fading, colouring). */
  private move(dt: number): boolean {
    let changing = false;
    const fade = dt / FADE_S;
    const blend = 1 - Math.exp(-dt / (FADE_S / 3));
    this.rankWanderers();
    // Parents come before the bodies circling them, so each goes round where its parent is now.
    for (const live of this.lives) {
      const { body } = live;
      let x = body.x;
      let z = body.z;
      if (body.tier === -1) [x, z] = this.wander(live, dt);
      else if (body.parent >= 0) {
        const orbit = this.orbits[body.orbit];
        const parent = this.lives[body.parent];
        live.angle += orbit.speed * dt;
        x = parent.x + orbit.distance * Math.cos(live.angle);
        z = parent.z + orbit.distance * Math.sin(live.angle);
      }
      let radius = body.radius;
      if (live.from) {
        live.glide = Math.min(live.glide + dt / MOVE_S, 1);
        const t = smoothstep(0, 1, live.glide);
        x = live.from.x + (x - live.from.x) * t;
        z = live.from.z + (z - live.from.z) * t;
        radius = live.from.radius + (radius - live.from.radius) * t;
        if (live.glide >= 1) live.from = null;
        changing = true;
      }
      // (A wanderer keeps its own.)
      if (dt > 0 && body.tier !== -1) {
        live.vx = (x - live.x) / dt;
        live.vz = (z - live.z) / dt;
      }
      live.x = x;
      live.z = z;
      live.radius = radius;
      if (live.alpha < 1) {
        live.alpha = Math.min(live.alpha + fade, 1);
        changing = true;
      }
      const boost = live.body.game.id === this.starting ? 1 : 0;
      if (live.boost !== boost) {
        const step = dt / START_GLOW_S;
        live.boost = boost > live.boost ? Math.min(live.boost + step, 1) : Math.max(live.boost - step, 0);
        changing = true;
      }
      if (live.palette !== live.target) {
        // Blends toward the colours found, a fresh array once, then in place.
        if (live.palette === NEUTRAL) live.palette = Float32Array.from(NEUTRAL);
        let left = 0;
        for (let c = 0; c < live.palette.length; c++) {
          live.palette[c] += (live.target[c] - live.palette[c]) * blend;
          left += Math.abs(live.target[c] - live.palette[c]);
        }
        if (left < 0.003) live.palette = live.target;
        changing = true;
      }
    }
    return changing;
  }

  /** Puts the wanderers in order from left to right (they hardly change places from frame to frame). */
  private rankWanderers() {
    const all = this.wanderers;
    for (let i = 0; i < all.length; i++) {
      const live = all[i];
      let at = i;
      for (; at > 0 && all[at - 1].x > live.x; at--) {
        all[at] = all[at - 1];
        all[at].rank = at;
      }
      all[at] = live;
      live.rank = at;
    }
  }

  /** What a wanderer at `live` could come near: the bodies of the system, and the wanderers no further across than
      `reach`. Looking only there keeps a library of a thousand games as light as a small one. */
  private around(live: Live, reach: number): Live[] {
    const { near, wanderers } = this;
    near.length = 0;
    for (const obstacle of this.obstacles) near.push(obstacle);
    for (let i = live.rank - 1; i >= 0 && live.x - wanderers[i].x < reach; i--) near.push(wanderers[i]);
    for (let i = live.rank + 1; i < wanderers.length && wanderers[i].x - live.x < reach; i++) near.push(wanderers[i]);
    return near;
  }

  /**
   * Moves a wanderer on: straight on its own heading, outside the system,
   * bending softly round it and round the other wanderers so it never comes
   * into the system or touches another. Past the edge of the screen it fades out and comes back in at the
   * other edge. Returns where it is now.
   */
  private wander(live: Live, dt: number): [number, number] {
    const { body } = live;
    const sky = this.sky;
    const width = sky.right - sky.left;
    const depth = sky.far - sky.near;
    // Out of sight past the edge by as much as its glow reaches.
    const margin = body.radius * 5;
    const gap = width * WANDER_CLEAR;
    const sight = width * WANDER_SIGHT;
    const keepOff = (other: Live) => (other.body.tier === -1 ? other.radius : other.body.reach) + body.radius;
    if (!live.placed) {
      // Its own place in the sky, clear of the system: the first of its own
      // places that is, else pushed out to the edge of the system.
      const clearOfAll = (x: number, z: number) =>
        this.lives.every(
          (other) =>
            other.body.tier === -1 ||
            other.body.reach <= 0 ||
            Math.hypot(x - other.x, z - other.z) >= keepOff(other) + gap,
        );
      live.x = sky.left + body.x * width;
      live.z = sky.near + body.z * depth;
      for (let attempt = 0; attempt < 24 && !clearOfAll(live.x, live.z); attempt++) {
        live.x = sky.left + random(body.seed, 10 + attempt * 2) * width;
        live.z = sky.near + random(body.seed, 11 + attempt * 2) * depth;
      }
      for (const other of this.lives) {
        if (other.body.tier === -1 || other.body.reach <= 0) continue;
        const clear = keepOff(other) + gap;
        const distance = Math.hypot(live.x - other.x, live.z - other.z) || 1e-6;
        if (distance >= clear) continue;
        live.x = other.x + ((live.x - other.x) / distance) * clear;
        live.z = other.z + ((live.z - other.z) / distance) * clear;
      }
      live.placed = true;
    }

    // Where it is headed, at its own pace: the same way on screen across as deep.
    const speed = (width / WANDER_CROSS_S) * (0.75 + 0.5 * random(body.seed, 5));
    const heading = Math.hypot(Math.cos(body.phase), Math.sin(body.phase) / SIN);
    let wantX = (Math.cos(body.phase) / heading) * speed;
    let wantZ = (Math.sin(body.phase) / SIN / heading) * speed;

    // Round what is in the way, as seen moving along with it: the part of
    // the way that goes into it fades out as it comes near, so it slides
    // along its edge, and closer than it keeps it is eased back out.
    let { x, z } = live;
    const others = this.around(live, this.widest + body.radius + gap + sight);
    for (const other of others) {
      const reach = keepOff(other);
      const clear = reach + gap;
      let dx = x - other.x;
      let dz = z - other.z;
      // Most are still far off: passed by before anything is worked out.
      const seen = clear + sight;
      if (dx * dx + dz * dz >= seen * seen) continue;
      let distance = Math.hypot(dx, dz);
      if (distance < 1e-6) [dx, dz, distance] = [1, 0, 1];
      const [nx, nz] = [dx / distance, dz / distance];
      // Never inside it.
      if (distance < reach) {
        x = other.x + nx * reach;
        z = other.z + nz * reach;
      }
      let rx = wantX - other.vx;
      let rz = wantZ - other.vz;
      const into = -(rx * nx + rz * nz);
      if (into > 0) {
        const near = smoothstep(seen, clear, distance);
        rx += nx * into * near;
        rz += nz * into * near;
        // Headed straight at it: round the side it is already going.
        const left = Math.hypot(rx, rz);
        if (left < 0.2 * into) {
          const side = Math.sign(live.vz * nx - live.vx * nz) || (random(body.seed, 6) < 0.5 ? 1 : -1);
          rx += -nz * side * into * 0.5;
          rz += nx * side * into * 0.5;
        }
      }
      if (distance < clear) {
        const out = ((clear - distance) / gap) * speed;
        rx += nx * out;
        rz += nz * out;
      }
      wantX = rx + other.vx;
      wantZ = rz + other.vz;
    }
    // Never much faster than its own pace.
    const fast = Math.hypot(wantX, wantZ) / (speed * 1.6);
    if (fast > 1) {
      wantX /= fast;
      wantZ /= fast;
    }

    const follow = 1 - Math.exp(-dt / WANDER_TURN_S);
    let vx = live.vx + (wantX - live.vx) * follow;
    let vz = live.vz + (wantZ - live.vz) * follow;
    // Inside the room it keeps, the way in slows to nothing at the edge, so
    // it never gets there, however late it turned.
    for (const other of others) {
      const reach = keepOff(other);
      const dx = x - other.x;
      const dz = z - other.z;
      if (dx * dx + dz * dz >= (reach + gap) * (reach + gap)) continue;
      const distance = Math.hypot(dx, dz);
      if (distance < 1e-6) continue;
      const [nx, nz] = [dx / distance, dz / distance];
      const into = -((vx - other.vx) * nx + (vz - other.vz) * nz);
      if (into <= 0) continue;
      const allowed = into * Math.min(Math.max((distance - reach) / gap, 0), 1);
      vx += nx * (into - allowed);
      vz += nz * (into - allowed);
    }
    x += vx * dt;
    z += vz * dt;

    // Out past one edge, in at the other.
    const [left, right] = [sky.left - margin, sky.right + margin];
    const [near, far] = [sky.near - margin / SIN, sky.far + margin / SIN];
    if (x > right) x -= right - left;
    else if (x < left) x += right - left;
    if (z > far) z -= far - near;
    else if (z < near) z += far - near;
    // One gone to is seen wherever it is.
    const edge =
      this.found === body.game.id
        ? 1
        : Math.min((x - left) / margin, (right - x) / margin, ((z - near) * SIN) / margin, ((far - z) * SIN) / margin, 1);
    live.edge += Math.min(Math.max(edge - live.edge, -dt / FADE_S), dt / FADE_S);
    live.vx = vx;
    live.vz = vz;
    return [x, z];
  }
}

/**
 * Whether a body has a new place or size (the games changed under it): another
 * class, another body to circle, another orbit or size, or a new place in the cluster.
 */
function moved(before: Body, was: Placing, after: Body, now: Placing): boolean {
  const place = (body: Body, { bodies, orbits }: Placing) =>
    [body.tier, body.radius, body.x, body.z, body.phase, bodies[body.parent]?.game.id, orbits[body.orbit]?.distance].join();
  return place(before, was) !== place(after, now);
}

type Placing = Pick<System, "bodies" | "orbits">;

/** The same turn, less than half way round. */
function shortWay(turn: number): number {
  return Math.atan2(Math.sin(turn), Math.cos(turn));
}

function clamp(value: number, limit: number): number {
  return Math.min(Math.max(value, -limit), limit);
}

/** A body's turn on its own axis (radians a second, negative: the other way round). */
function spinOf(body: Body): number {
  const size = Math.min(Math.max(body.radius, 0), 1);
  const pace = SPIN_SMALLEST + (SPIN_LARGEST - SPIN_SMALLEST) * Math.sqrt(size);
  const own = SPIN_SPREAD[0] + (SPIN_SPREAD[1] - SPIN_SPREAD[0]) * random(body.seed, 40);
  return pace * own * (random(body.seed, 41) < SPIN_BACKWARDS ? -1 : 1);
}

/** How strongly a body glows: by its hours, more while its game starts. */
function glowOf(live: Live): number {
  return live.body.glow + START_GLOW * smoothstep(0, 1, live.boost);
}

function smoothstep(from: number, to: number, value: number): number {
  const t = Math.min(Math.max((value - from) / (to - from), 0), 1);
  return t * t * (3 - 2 * t);
}
