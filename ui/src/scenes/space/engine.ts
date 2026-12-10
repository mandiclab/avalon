// The space scene's engine: one loop that moves the camera, places every body
// and draws. It only runs while the scene can be seen: at the screen's own
// rate while something is steered, settling or lighting up, at about 60 frames
// a second while the system just turns.
//
// It wakes and goes away with avalon. Behind the name the stars come out and
// the system already shows, dimmed; as the name goes it comes up to full
// light. Going away it fades out softly. The game being started glows
// stronger until it comes up.

import { cubicInOut, cubicOut } from "svelte/easing";
import { steer } from "../../lib/input";
import { duration } from "../../lib/motion";
import { settings } from "../../lib/settings.svelte";
import type { Power } from "../../lib/stage.svelte";
import { Labels, type Disc, type Label } from "./labels";
import { knownPalette, findPalettes, NEUTRAL, SWATCHES, type Palette } from "./palette";
import { BEACON_REACH, BODY_FLOATS, createRenderer, ORBIT_FLOATS, type Renderer } from "./renderer";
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

/** While exploring: zoom range, in times the view it starts from. */
const ZOOM_OUT = 0.7;
const ZOOM_IN = 80;
/** Names start to show past this zoom and are all shown by the second. */
const NAMES_FROM = 1.7;
const NAMES_FULL = 2.4;
/** A full tilt pans this many screen heights a second; a full trigger zooms this many times a second. */
const PAN_SPEED = 0.6;
const ZOOM_SPEED = 2.2;
/** A full tilt of the right stick turns the scene this fast across, and tilts it this fast up and down (radians a second). */
const TURN_SPEED = 0.7;
const TILT_SPEED = 0.5;
/** The camera follows with this time constant (s): it eases in and never overshoots. */
const FOLLOW_S = 0.16;

/** Stars drift by this part of the camera's moves, as if very far away... */
const PARALLAX = 0.04;
/** ...and by this part of the screen for each radian it turns or tilts. */
const TURN_PARALLAX = 0.08;
/** Orbit lines at their faintest (they brighten behind their bodies). */
const ORBIT_ALPHA = 0.085;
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
/** While nothing is steered or settling, a frame at most this often (ms): about 60 a second. */
const CALM_FRAME_MS = 12;
/** Longest step of time in one frame (s), so a pause never makes things jump. */
const MAX_STEP_S = 0.1;

/** As avalon starts, the stars come out over this long (s), like eyes getting used to the dark. */
const STARS_S = 2;
/** Behind the name the system already shows, this lit (0 to 1), so it is never an empty wait... */
const BOOT_LIT = 0.45;
/** ...and fading in as avalon wakes, and out as it goes away, takes this long (s). */
const WAKE_S = duration.lightUp / 1000;
const SLEEP_S = duration.sleep / 1000;
export interface Layout {
  exploring: boolean;
  /** Top of the home row (CSS px), or null when there is none. */
  shelfTop: number | null;
  /** How the row moves to it (a motion template); the scene's room moves with it. */
  shelfMotion: "scene" | "descent";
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
  private readonly labels: Labels;
  private lives: Live[] = [];
  private orbits: Orbit[] = [];
  private halfWidth = 2;
  private halfDepth = 2;
  private layout: Layout = { exploring: false, shelfTop: null, shelfMotion: "scene" };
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
  private starting: string | null = null;
  /** How far the stars have come out (0 to 1). */
  private stars = 0;
  /** The view drawn while waking and going away: the camera's, blended with the close-up on the most played game. */

  private awake = false;
  private frameId = 0;
  private last = 0;
  /** Nothing is steered or settling: the loop may go at the calm rate. */
  private calm = false;

  /** The camera has been placed once (it eases only from then on). */
  private framed = false;

  // Reused every frame.
  private bodyData = new Float32Array(0);
  private orbitData = new Float32Array(0);
  /** Per body: where it is on screen (CSS px), its radius there and its depth... */
  private screen = new Float64Array(0);
  /** ...and how strongly it shows. */
  private alphas = new Float32Array(0);
  private readonly order: number[] = [];

  constructor(
    sky: HTMLCanvasElement,
    names: HTMLCanvasElement,
  ) {
    this.renderer = createRenderer(sky);
    this.labels = new Labels(names);
    this.resize();
    window.addEventListener("resize", this.resize);
    document.addEventListener("visibilitychange", this.wake);
    window.addEventListener("focus", this.wake);
    window.addEventListener("blur", this.wake);
  }

  /** The games changed: bodies glide to their new places, new ones fade in. */
  setSystem(system: System): void {
    const before = new Map(this.lives.map((live) => [live.body.game.id, live]));
    const first = this.lives.length === 0;
    const was = { bodies: this.lives.map((live) => live.body), orbits: this.orbits };
    this.lives = system.bodies.map((body) => {
      const old = before.get(body.game.id);
      const palette = old?.palette ?? knownPalette(body.game) ?? NEUTRAL;
      const glides = old !== undefined && moved(old.body, was, body, system);
      const orbit = system.orbits[body.orbit];
      return {
        body,
        angle: old && !glides ? old.angle : body.phase + (orbit?.speed ?? 0) * this.time,
        palette,
        target: old?.target ?? palette,
        alpha: old?.alpha ?? (first ? 1 : 0),
        boost: old?.boost ?? 0,
        // Only what changed glides; the rest goes on as it was.
        from: glides ? { x: old.x, z: old.z, radius: old.radius } : (old?.from ?? null),
        glide: glides ? 0 : (old?.glide ?? 0),
        x: old?.x ?? body.x,
        z: old?.z ?? body.z,
        radius: old?.radius ?? body.radius,
      };
    });
    this.orbits = system.orbits;
    this.halfWidth = system.halfWidth;
    this.halfDepth = system.halfDepth;

    this.stopPalettes();
    this.stopPalettes = findPalettes(
      this.lives.map((live) => live.body.game),
      (game, palette) => {
        const live = this.lives.find((other) => other.body.game.id === game.id);
        if (live) live.target = palette;
        this.calm = false;
      },
    );
    this.frame();
    this.calm = false;
  }

  setLayout(layout: Layout): void {
    const entering = layout.exploring && !this.layout.exploring;
    const from = this.shelfLine();
    this.layout = layout;
    // The room above the row moves as the row does, from wherever it is now.
    this.shelfMove = from !== null && layout.shelfTop !== null && from !== layout.shelfTop ? { from, elapsed: 0 } : null;
    this.frame();
    if (entering) Object.assign(this.aim, { cx: 0, cz: 0, zoom: this.fit, turn: 0, tilt: ELEVATION });
    this.calm = false;
  }

  /** Where avalon is: the scene lights up as it wakes and goes out as it goes away. */
  setPower(power: Power): void {
    // Coming into an avalon already running (the scene was replaced): lit at once.
    if (!this.powered && power === "on") this.lit = this.stars = 1;
    this.powered = true;
    this.power = power;
    this.calm = false;
  }

  /** The game being started (it glows stronger), or null. */
  setStarting(id: string | null): void {
    this.starting = id;
    this.calm = false;
  }

  /** Whether the scene can be seen at all (nothing covers it); it rests otherwise. */
  setAwake(awake: boolean): void {
    this.awake = awake;
    this.wake();
  }

  destroy(): void {
    cancelAnimationFrame(this.frameId);
    this.stopPalettes();
    window.removeEventListener("resize", this.resize);
    document.removeEventListener("visibilitychange", this.wake);
    window.removeEventListener("focus", this.wake);
    window.removeEventListener("blur", this.wake);
    this.renderer?.destroy();
  }

  /** Runs the loop while the scene can be seen; stops it otherwise. */
  private readonly wake = () => {
    const run = this.awake && document.visibilityState === "visible" && document.hasFocus();
    if (run && !this.frameId) {
      this.last = performance.now();
      this.frameId = requestAnimationFrame(this.tick);
    } else if (!run && this.frameId) {
      cancelAnimationFrame(this.frameId);
      this.frameId = 0;
    }
  };

  private readonly resize = () => {
    const dpr = window.devicePixelRatio || 1;
    this.width = window.innerWidth;
    this.height = window.innerHeight;
    this.renderer?.resize(this.width, this.height, dpr);
    this.labels.resize(this.width, this.height, dpr);
    this.frame();
    Object.assign(this.camera, this.aim);
    this.calm = false;
    // Drawn at once, so the canvas is never blank at its new size.
    if (this.frameId) this.draw(0);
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

  /** Where the system sits: centred in the room above the row, as large as fits. */
  private frame() {
    const top = this.height * TOP;
    const bottom = (this.shelfLine() ?? this.height * NO_ROW) - this.height * ABOVE_ROW;
    const room = Math.max(bottom - top, this.height * 0.2);
    const k = Math.min((this.width * (1 - 2 * SIDE)) / (2 * this.halfWidth), room / (2 * this.halfDepth * SIN));
    const wasFit = this.fit;
    this.fit = Math.log(k);
    this.aim.ox = this.width / 2;
    this.aim.oy = top + room / 2;
    if (!this.layout.exploring) {
      Object.assign(this.aim, { cx: 0, cz: 0, zoom: this.fit, turn: 0, tilt: ELEVATION });
      // Turned back the short way, however many times round it went.
      this.camera.turn = Math.atan2(Math.sin(this.camera.turn), Math.cos(this.camera.turn));
    }
    // Exploring: the zoom keeps its place relative to the new framing.
    else this.aim.zoom = this.clampZoom(this.aim.zoom + this.fit - wasFit);
    if (!this.framed) Object.assign(this.camera, this.aim);
    this.framed = true;
  }

  private clampZoom(zoom: number): number {
    return Math.min(Math.max(zoom, this.fit + Math.log(ZOOM_OUT)), this.fit + Math.log(ZOOM_IN));
  }

  private readonly tick = (now: number) => {
    this.frameId = requestAnimationFrame(this.tick);
    const elapsed = now - this.last;
    if (this.calm && elapsed < CALM_FRAME_MS) return;
    this.last = now;
    this.draw(Math.min(elapsed / 1000, MAX_STEP_S));
  };

  /** The beacon of a game starting (0 to 1): it comes up with the stronger glow and breathes slowly. */
  private beaconOf(live: Live): number {
    if (live.boost <= 0) return 0;
    const breath = 0.5 - 0.5 * Math.cos((this.time / BEACON_BREATH_S) * Math.PI * 2);
    return smoothstep(0, 1, live.boost) * (BEACON_LOW + (1 - BEACON_LOW) * breath);
  }

  private draw(dt: number) {
    this.time += dt;
    const following = this.followShelf(dt);
    const settling = this.steerCamera(dt) || following;
    const changing = this.move(dt);
    const lighting = this.light(dt);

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
    const labels: Label[] = [];
    const discs: Disc[] = [];
    for (let i = 0; i < count; i++) {
      const live = this.lives[i];
      const alpha = live.alpha * light;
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
      discs.push({ x, y, r });
      labels.push({ id: live.body.game.id, title: live.body.game.title, line: live.body.line, x, y, r, priority: live.radius });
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
      data.set([this.beaconOf(live), 0, 0, 0], at + 8 + SWATCHES * 4);
    }

    // The orbits, each round where its body is now.
    let orbitCount = 0;
    for (const orbit of this.orbits) {
      const parent = this.lives[orbit.parent];
      const first = this.lives[orbit.first];
      const alpha = ORBIT_ALPHA * Math.min(this.alphas[orbit.parent], this.alphas[orbit.first]);
      if (alpha <= 0.001) continue;
      this.orbitData.set(
        [parent.x, parent.z, orbit.distance, alpha, first.angle % (Math.PI * 2), orbit.count],
        orbitCount * ORBIT_FLOATS,
      );
      orbitCount++;
    }

    this.renderer?.draw({
      time: this.time,
      projection: { cx, cz, k, ox, oy, sin, cos, depth: depthRange, turn: view.turn },
      starShift: this.starShift,
      starAlpha: smoothstep(0, 1, this.stars),
      bodies: data,
      bodyCount: order.length,
      orbits: this.orbitData,
      orbitCount,
    });

    const visible =
      this.layout.exploring && this.lit >= 1 ? smoothstep(NAMES_FROM, NAMES_FULL, Math.exp(this.camera.zoom - this.fit)) : 0;
    const band = {
      top: this.height * NAMES_TOP,
      bottom: (this.shelfLine() ?? this.height * NO_ROW) - this.height * ABOVE_ROW,
    };
    const naming = this.labels.update(labels, visible, band, discs, dt);

    this.calm = !this.layout.exploring && !settling && !changing && !naming && !lighting;
  }

  /** Brings the light toward where avalon is. Returns whether it is still changing. */
  private light(dt: number): boolean {
    const target = this.power === "waking" || this.power === "on" ? 1 : this.power === "booting" ? BOOT_LIT : 0;
    if (this.lit < target) this.lit = Math.min(this.lit + dt / WAKE_S, target);
    else if (this.lit > target) this.lit = Math.max(this.lit - dt / SLEEP_S, target);
    this.stars = Math.min(this.stars + dt / STARS_S, 1);
    return this.lit !== target || this.stars < 1;
  }

  /** Moves the camera toward its aim (steered while exploring). Returns whether it is still moving. */
  private steerCamera(dt: number): boolean {
    const aim = this.aim;
    let steered = false;
    if (this.layout.exploring) {
      const input = steer();
      steered = input.x !== 0 || input.y !== 0 || input.zoom !== 0;
      steered = steered || input.turn !== 0 || input.tilt !== 0;
      aim.zoom = this.clampZoom(aim.zoom + input.zoom * Math.log(ZOOM_SPEED) * dt);
      // As a camera going round: right takes it round to the right, the near side sliding left.
      // Settings can turn the right stick the other way round.
      const way = settings.invertRotation ? -1 : 1;
      aim.turn -= way * input.turn * TURN_SPEED * dt;
      aim.tilt = Math.min(Math.max(aim.tilt + way * input.tilt * TILT_SPEED * dt, TILT_LOW), TILT_HIGH);
      // The stick moves across and into the screen as it is turned now.
      const k = Math.exp(aim.zoom);
      const across = (input.x * PAN_SPEED * this.height * dt) / k;
      const deep = -(input.y * PAN_SPEED * this.height * dt) / (k * Math.sin(aim.tilt));
      const [ct, st] = [Math.cos(aim.turn), Math.sin(aim.turn)];
      aim.cx = clamp(aim.cx + across * ct + deep * st, this.halfWidth);
      aim.cz = clamp(aim.cz - across * st + deep * ct, this.halfDepth);
    }

    const camera = this.camera;
    const before = { cx: camera.cx, cz: camera.cz, turn: camera.turn, tilt: camera.tilt };
    const follow = 1 - Math.exp(-dt / FOLLOW_S);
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
    if (!away) Object.assign(camera, aim);
    return steered || away;
  }

  /** Moves every body along its orbit. Returns whether anything is still changing (gliding, fading, colouring). */
  private move(dt: number): boolean {
    let changing = false;
    const fade = dt / FADE_S;
    const blend = 1 - Math.exp(-dt / (FADE_S / 3));
    // Parents come before the bodies circling them, so each goes round where its parent is now.
    for (const live of this.lives) {
      const { body } = live;
      let x = body.x;
      let z = body.z;
      if (body.parent >= 0) {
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

function clamp(value: number, limit: number): number {
  return Math.min(Math.max(value, -limit), limit);
}

/** How strongly a body glows: by its hours, more while its game starts. */
function glowOf(live: Live): number {
  return live.body.glow + START_GLOW * smoothstep(0, 1, live.boost);
}

function smoothstep(from: number, to: number, value: number): number {
  const t = Math.min(Math.max((value - from) / (to - from), 0), 1);
  return t * t * (3 - 2 * t);
}
