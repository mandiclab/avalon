// An open booklet, drawn with WebGL2: its sheets are turned over one by one,
// each bending as paper does, several at once when leafed through quickly. A
// page lying flat falls exactly on the screen's pixels, so it reads as sharp
// as the file allows. Nothing is drawn while nothing moves.

import type { Face } from "./fold";
import type { Manual } from "./files";

/** The booklet's height, and how far its middle is from the screen's top (shares of its height). */
const HEIGHT = 0.8;
const MIDDLE = 0.46;
/** The most of the screen's width an open booklet takes. */
const WIDTH = 0.94;
/** How much bigger it is looked at closely, and the most it can be zoomed. */
const CLOSE = 2;
const CLOSEST = 3;
/** A trigger pulled all the way makes it this many times (as a power of e) bigger or smaller a second. */
const ZOOMING = 1.1;
/** Let go this near to its whole size, it is whole. */
const WHOLE = 1.06;
/** A stick pushed all the way moves the look by this much of the screen's height a second. */
const DRIVE = 1.15;
/** The look lies at an edge this near to it, and has left it this far off (shares of the screen's height). */
const AT_EDGE = 0.006;
const OFF_EDGE = 0.05;
/** Left free round the booklet when looking at its edge (share of the screen's height). */
const MARGIN = 0.07;

/** How quickly a sheet follows the hand, and the look the stick (1/s, critically damped: no bounce). */
const TURN = 4.2;
const LOOK = 9;
/** The same while the stick moves it: close to the hand, only its start and stop are soft. */
const DRIVEN = 18;
/** A sheet this close to lying flat lies flat. */
const FLAT = 0.0006;
/** A page drawn late comes in over this long (s). */
const COMING = 0.2;
/** Sheets kept drawn on each side of the open ones. */
const KEPT = 3;
/** How much of a picture is handed to the graphics card in one frame (px). */
const STRIP = 600_000;
const MAX_SHADOWS = 4;

const VS = `#version 300 es
layout(location = 0) in vec2 a_at; // along the sheet (0: the spine), down it
uniform vec2 u_view;   // px
uniform vec2 u_spine;  // px: the top of the spine on the screen, before looking closer
uniform vec2 u_page;   // px
uniform vec3 u_look;   // zoom, and the point of the screen it keeps in the middle
uniform float u_turned; // 0 lying on the right, 1 on the left
uniform float u_lag;   // how far the spine's side is behind the edge
out vec2 v_at;
out float v_angle;
const float PI = 3.14159265;
const int STEPS = 24;

// The angle at which the paper rises at a share of the way to its edge.
float angle(float s, float turned) {
  float t = clamp(turned * (1.0 + u_lag) - u_lag * (1.0 - s), 0.0, 1.0);
  return PI * t * t * (3.0 - 2.0 * t);
}

void main() {
  // The lower corner, which the hand holds, goes first.
  float turned = clamp(u_turned + (a_at.y - 0.5) * 0.3 * u_lag * u_turned * (1.0 - u_turned), 0.0, 1.0);
  // Along the bent paper, so it never stretches.
  vec2 p = vec2(0.0);
  float ds = a_at.x / float(STEPS);
  for (int i = 0; i < STEPS; i++) {
    float a = angle((float(i) + 0.5) * ds, turned);
    p += vec2(cos(a), sin(a)) * ds;
  }
  v_angle = angle(a_at.x, turned);
  v_at = a_at;
  // Seen from a little above its middle.
  float far = u_page.y * 2.6;
  float nearer = far / (far - p.y * u_page.x);
  vec2 middle = vec2(u_spine.x, u_spine.y + u_page.y * 0.5);
  vec2 flat_ = vec2(u_spine.x + p.x * u_page.x, u_spine.y + a_at.y * u_page.y);
  vec2 seen = middle + (flat_ - middle) * nearer;
  vec2 screen = (seen - u_look.yz) * u_look.x + u_view * 0.5;
  gl_Position = vec4(screen.x / u_view.x * 2.0 - 1.0, 1.0 - screen.y / u_view.y * 2.0, 0.5 - p.y * 0.4, 1.0);
}`;

const FS = `#version 300 es
precision highp float;
in vec2 v_at;
in float v_angle;
uniform sampler2D u_front;
uniform sampler2D u_back;
uniform vec2 u_come;   // how much of the front and the back has come in
uniform vec3 u_paper;  // what is seen until then
uniform vec2 u_outer;  // the front, the back is the booklet's outside
uniform vec2 u_shadows[${MAX_SHADOWS}]; // where the edge of a sheet above is, how high
uniform int u_shadowCount;
out vec4 o;
void main() {
  bool front = gl_FrontFacing;
  vec2 uv = front ? v_at : vec2(1.0 - v_at.x, v_at.y);
  vec3 c = front ? texture(u_front, uv).rgb : texture(u_back, uv).rgb;
  c = mix(u_paper, c, front ? u_come.x : u_come.y);

  // Light from above the left side: a lying page is as it was printed, a
  // rising one shines a touch and then falls into shade.
  float lit = front ? cos(v_angle) + 0.3 * sin(v_angle) : -cos(v_angle) - 0.3 * sin(v_angle);
  c *= mix(0.5, 1.0, smoothstep(-0.25, 1.0, min(lit, 1.0))) + 0.5 * max(lit - 1.0, 0.0);

  // Pages dip into the spine.
  float outer = front ? u_outer.x : u_outer.y;
  float dip = 0.3 * exp(-v_at.x * 26.0) + 0.1 * exp(-v_at.x * 6.0);
  c *= 1.0 - dip * mix(1.0, 0.35, outer);

  // The soft shadow of the sheets turning above.
  float x = front ? v_at.x : -v_at.x;
  for (int i = 0; i < u_shadowCount; i++) {
    float edge = u_shadows[i].x;
    float high = u_shadows[i].y;
    float soft = 0.03 + 0.45 * high;
    float under = x * edge > 0.0 ? 1.0 - smoothstep(-soft, soft, abs(x) - abs(edge)) : exp(-abs(x) * 14.0) * high;
    c *= 1.0 - 0.42 * under * min(1.0, high * 5.0);
  }
  o = vec4(c, 1.0);
}`;

// The booklet's shadow on what it lies on, and the edges of the sheets beneath the open ones.
const BED_VS = `#version 300 es
layout(location = 0) in vec2 a_at;
uniform vec2 u_view;
uniform vec3 u_look;
uniform vec4 u_rect; // left, top, right, bottom (px)
out vec2 v_p;
void main() {
  v_p = mix(u_rect.xy, u_rect.zw, a_at);
  vec2 screen = (v_p - u_look.yz) * u_look.x + u_view * 0.5;
  gl_Position = vec4(screen.x / u_view.x * 2.0 - 1.0, 1.0 - screen.y / u_view.y * 2.0, 0.9, 1.0);
}`;

const BED_FS = `#version 300 es
precision highp float;
in vec2 v_p;
uniform vec4 u_book; // left, top, right, bottom (px)
uniform float u_soft; // px; 0: the sheets' edges
uniform float u_line; // px between the edges of two sheets
out vec4 o;
void main() {
  if (u_soft > 0.0) {
    vec2 size = (u_book.zw - u_book.xy) * 0.5;
    vec2 d = abs(v_p - (u_book.xy + u_book.zw) * 0.5 - vec2(0.0, u_soft * 0.22)) - size;
    float away = length(max(d, 0.0)) + min(max(d.x, d.y), 0.0);
    float a = 0.6 * (1.0 - smoothstep(-u_soft * 0.5, u_soft, away));
    o = vec4(0.0, 0.0, 0.0, a * a * 1.6);
    return;
  }
  float out_ = max(u_book.x - v_p.x, v_p.x - u_book.z);
  float sheet = 0.5 + 0.5 * cos(out_ / u_line * 6.2831853);
  o = vec4(vec3(0.62 + 0.24 * sheet) * (1.0 - 0.25 * out_ / (u_line * 6.0)), 1.0);
}`;

/** Follows its target and settles on it without ever passing it. */
class Follower {
  at: number;
  to: number;
  private speed = 0;
  constructor(
    at: number,
    /** How quickly it follows. */
    public rate: number,
    private readonly near: number,
  ) {
    this.at = this.to = at;
  }
  get resting() {
    return this.at === this.to;
  }
  jump(to: number) {
    this.at = this.to = to;
    this.speed = 0;
  }
  step(dt: number) {
    if (this.resting) return;
    const off = this.at - this.to;
    const pull = (this.speed + this.rate * off) * dt;
    const fade = Math.exp(-this.rate * dt);
    this.speed = (this.speed - this.rate * pull) * fade;
    this.at = this.to + (off + pull) * fade;
    if (Math.abs(this.at - this.to) < this.near && Math.abs(this.speed) < this.near * 20) this.jump(this.to);
  }
}

interface Picture {
  texture: WebGLTexture;
  /** How high it was drawn (px). */
  height: number;
  /** When it came (s), to fade it in. */
  since: number;
}

export class Book {
  /** Sheets lying on the left: what the booklet is open at. */
  turned = 0;
  /** The last place it can be open at. */
  readonly last: number;
  close = false;

  /** Resolves once what it is first open at can be seen. */
  readonly ready: Promise<void>;
  private readyNow = () => {};

  private readonly gl: WebGL2RenderingContext;
  private readonly sheetProgram: Program;
  private readonly bedProgram: Program;
  private readonly sheetMesh: Mesh;
  private readonly bedMesh: Mesh;
  private readonly blank: WebGLTexture;
  private readonly sharpness: EXT_texture_filter_anisotropic | null;
  private readonly sheets: Follower[];
  private readonly zoom = new Follower(1, LOOK, 0.0005);
  private readonly lookX = new Follower(0, LOOK, 0.05);
  private readonly lookY = new Follower(0, LOOK, 0.05);
  private readonly pictures = new Map<number, Picture>();
  /** How the stick moves the look, -1 to 1. */
  private drive = { x: 0, y: 0 };
  /** How the triggers zoom, -1 to 1. */
  private pull = 0;
  /** Where the player has put the look. It stays there while pages turn and the zoom changes, as far as there is something to see. */
  private place = { x: 0, y: 0 };
  /** The edge the look lies at, left or above (-1) or right or below (1), and how far it can go. */
  private readonly edges = { x: { side: 0, least: 0, most: 0 }, y: { side: 0, least: 0, most: 0 } };
  private drawing = false;
  /** What a page not drawn yet looks like: the colour of those around it. */
  private paper: [number, number, number] = [0.93, 0.92, 0.9];
  private page = { width: 2, height: 2 };
  private view = { width: 2, height: 2 };
  private frame = 0;
  private then = 0;
  private gone = false;

  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly manual: Manual,
    /** The look was driven against the booklet's edge: once, until it has left it. */
    private readonly onEdge: () => void,
    /** Zoomed in from the whole booklet, or back out to it. */
    private readonly onClose: (close: boolean) => void,
    /** What it is open at from the start. */
    at = 0,
  ) {
    const gl = canvas.getContext("webgl2", { antialias: true, premultipliedAlpha: true, alpha: true });
    if (!gl) throw new Error("WebGL2 is not available");
    this.gl = gl;
    this.sharpness = gl.getExtension("EXT_texture_filter_anisotropic");
    this.sheetProgram = new Program(gl, VS, FS);
    this.bedProgram = new Program(gl, BED_VS, BED_FS);
    this.sheetMesh = new Mesh(gl, 48, 12);
    this.bedMesh = new Mesh(gl, 1, 1);
    this.blank = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, this.blank);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([255, 255, 255, 255]));
    this.ready = new Promise((resolve) => (this.readyNow = resolve));
    const { faces } = manual;
    // A sheet with nothing after it stays where it is.
    this.last = Math.floor(faces.length / 2);
    this.sheets = Array.from({ length: Math.ceil(faces.length / 2) }, (_, sheet) => new Follower(sheet < at ? 1 : 0, TURN, FLAT));
    this.turned = at;
    this.resize();
  }

  resize() {
    const { canvas, manual } = this;
    if (canvas.clientWidth === 0 || canvas.clientHeight === 0) return;
    const scale = window.devicePixelRatio;
    this.view = {
      width: Math.round(canvas.clientWidth * scale),
      height: Math.round(canvas.clientHeight * scale),
    };
    canvas.width = this.view.width;
    canvas.height = this.view.height;
    const height = Math.min(this.view.height * HEIGHT, (this.view.width * WIDTH) / 2 / manual.ratio);
    // Even, so a closed booklet too stands on whole pixels in the middle.
    this.page = { width: 2 * Math.round((height * manual.ratio) / 2), height: Math.round(height) };
    this.look(true);
    void this.drawPages();
    this.wake();
  }

  /** Turns `by` sheets on or back; false at the end. */
  turn(by: 1 | -1): boolean {
    const next = this.turned + by;
    if (next < 0 || next > this.last) return false;
    this.sheets[by === 1 ? this.turned : next].to = by === 1 ? 1 : 0;
    this.turned = next;
    if (this.close) {
      this.lookX.rate = this.lookY.rate = LOOK;
      this.look();
    }
    void this.drawPages();
    this.wake();
    return true;
  }

  /** Looks closely, from the start of the left page, or at the whole booklet again. */
  lookCloser(close: boolean) {
    this.close = close;
    this.zoom.rate = this.lookX.rate = this.lookY.rate = LOOK;
    this.zoom.to = close ? CLOSE : 1;
    if (close) this.place = { x: -Infinity, y: -Infinity };
    this.look();
    if (close) this.place = { x: this.lookX.to, y: this.lookY.to };
    void this.drawPages();
    this.wake();
  }

  /** Moves the look, when looking closely, for as long as `x` and `y` (-1 to 1) are not 0. */
  steer(x: number, y: number) {
    const still = x === 0 && y === 0;
    if (still && !this.driven) return;
    this.drive = { x, y };
    if (still) this.look();
    else this.lookX.rate = this.lookY.rate = DRIVEN;
    this.wake();
  }

  /** A finger takes the page along, by a part of the view's height. */
  drag(x: number, y: number) {
    if (!this.close) return;
    const by = this.view.height / this.zoom.to;
    this.place = { x: this.lookX.to - x * by, y: this.lookY.to - y * by };
    this.look();
    this.wake();
  }

  /** Zooms for as long as `pull` (-1 to 1) is not 0, from the whole booklet on and back to it. */
  zoomBy(pull: number) {
    if (pull === this.pull) return;
    const wasStill = this.pull === 0;
    this.pull = pull;
    if (wasStill) {
      this.zoom.rate = this.lookX.rate = this.lookY.rate = DRIVEN;
      if (!this.close) this.place = { x: this.view.width / 2, y: this.view.height / 2 };
    }
    if (pull === 0) {
      if (this.zoom.to < WHOLE) this.zoomTo(1);
      this.look();
      void this.drawPages();
    }
    this.wake();
  }

  private zoomTo(zoom: number) {
    this.zoom.to = Math.min(Math.max(zoom, 1), CLOSEST);
    const close = this.zoom.to > 1;
    if (close === this.close) return;
    this.close = close;
    this.onClose(close);
  }

  private get driven() {
    return this.drive.x !== 0 || this.drive.y !== 0;
  }

  /** Feels for the edges: one that is reached by driving is told of. */
  private feelEdges() {
    // The edges move while it is zoomed.
    if (this.pull !== 0) return;
    const { height } = this.view;
    for (const axis of ["x", "y"] as const) {
      const edge = this.edges[axis];
      const { at } = axis === "x" ? this.lookX : this.lookY;
      if (edge.most - edge.least < 1) continue;
      const [before, after] = [at - edge.least, edge.most - at];
      if (edge.side !== 0) {
        if ((edge.side < 0 ? before : after) < height * OFF_EDGE) continue;
        edge.side = 0;
      }
      if (Math.min(before, after) > height * AT_EDGE) continue;
      edge.side = before < after ? -1 : 1;
      if (this.drive[axis] * edge.side > 0) this.onEdge();
    }
  }

  destroy() {
    this.gone = true;
    cancelAnimationFrame(this.frame);
    this.gl.getExtension("WEBGL_lose_context")?.loseContext();
    this.manual.close();
  }

  /** The sides that can be seen at rest, from the one on the left. */
  private open(turned = this.turned): number[] {
    return [2 * turned - 1, 2 * turned].filter((side) => side >= 0 && side < this.manual.faces.length);
  }

  /** Where the booklet is at rest, unzoomed: from its left edge to its right (px from the spine). */
  private extent(): [number, number] {
    const sides = this.open();
    return [
      sides.includes(2 * this.turned - 1) ? -this.page.width : 0,
      sides.includes(2 * this.turned) ? this.page.width : 0,
    ];
  }

  /** Where the spine is when the booklet rests (px from the screen's middle): what is open is in the middle. */
  private spineAt(turned: (sheet: number) => number): number {
    const half = this.page.width / 2;
    const { length } = this.manual.faces;
    const closed = length % 2 === 0 ? turned(this.sheets.length - 1) : 0;
    return half * (turned(0) - 1) + half * closed;
  }

  /** Looks where the player has put the look, but always at the booklet. */
  private look(now = false) {
    const whole = (at: number) => (this.driven || this.pull !== 0 ? at : Math.round(at));
    const { width, height } = this.view;
    const spine = Math.floor(width / 2) + this.spineAt((sheet) => this.sheets[sheet].to);
    const [left, right] = this.extent();
    const top = Math.round(height * MIDDLE - this.page.height / 2);
    const zoom = this.zoom.to;
    const within = (axis: "x" | "y", at: number, from: number, to: number, room: number) => {
      const half = room / zoom / 2;
      const margin = (height * MARGIN) / zoom;
      let [least, most] = [from - margin + half, to + margin - half];
      if (least > most) least = most = (from + to) / 2;
      Object.assign(this.edges[axis], { least, most });
      return Math.min(Math.max(at, least), most);
    };
    if (this.close) {
      this.lookX.to = whole(within("x", this.place.x, spine + left, spine + right, width));
      // The line with the page's number and the buttons stays free below.
      this.lookY.to = whole(within("y", this.place.y, top, top + this.page.height + (height * MARGIN) / zoom, height));
    } else {
      this.lookX.to = width / 2;
      this.lookY.to = height / 2;
    }
    if (now) {
      this.zoom.jump(zoom);
      this.lookX.jump(this.lookX.to);
      this.lookY.jump(this.lookY.to);
    }
  }

  // The pages. The open ones come first, then those about to be leafed to;
  // one at a time, asked anew after each, so leafing on is never kept waiting
  // by pages already passed.
  private async drawPages() {
    if (this.drawing) return;
    this.drawing = true;
    try {
      for (let side = this.wanted(); side !== null && !this.gone; side = this.wanted()) {
        // A page drawn this big is felt: it waits until nothing much moves.
        if (this.heightOf(side) > this.page.height) await this.calm();
        const face = this.manual.faces[side] as Exclude<Face, null>;
        const height = this.heightOf(side);
        const width = Math.round((this.page.width * height) / this.page.height);
        let picture: ImageBitmap;
        try {
          picture = await this.manual.draw(face, width, height);
        } catch (cause) {
          console.warn(`page ${side} of the manual cannot be drawn`, cause);
          picture = await createImageBitmap(new ImageData(new Uint8ClampedArray([255, 255, 255, 255]), 1, 1));
        }
        if (this.gone) return;
        const texture = await this.upload(picture);
        if (!texture) return;
        this.keep(side, texture, height);
        this.wake();
        if (this.open().every((side) => this.pictures.has(side) || !this.manual.faces[side])) this.readyNow();
      }
    } finally {
      this.drawing = false;
    }
  }

  /** Resolves once the sheets and the look are about where they are going. */
  private async calm() {
    const stirring = () => this.pull !== 0 || [...this.sheets, this.zoom].some(({ at, to }) => Math.abs(at - to) > 0.02);
    while (stirring() && !this.gone) await new Promise((resolve) => setTimeout(resolve, 40));
  }

  private heightOf(side: number): number {
    const closely = this.close && this.open().includes(side);
    // Drawn for the size it is seen at, in whole steps.
    return this.page.height * (closely ? Math.ceil(this.zoom.to - 0.01) : 1);
  }

  /** The next side to draw, if any is missing. */
  private wanted(): number | null {
    const { turned } = this;
    const around = [0, 1, -1, 2, -2, 3].flatMap((by) => this.open(turned + by));
    const missing = around.find((side) => {
      if (this.manual.faces[side] === null) return false;
      const picture = this.pictures.get(side);
      return !picture || picture.height < this.heightOf(side) || (!this.close && picture.height !== this.page.height);
    });
    return missing ?? null;
  }

  /** Hands a picture to the graphics card, a strip a frame: a big one at once would be felt. */
  private async upload(bitmap: ImageBitmap): Promise<WebGLTexture | null> {
    const { gl } = this;
    const { width, height } = bitmap;
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texStorage2D(gl.TEXTURE_2D, Math.floor(Math.log2(Math.max(width, height))) + 1, gl.RGBA8, width, height);
    const rows = Math.max(Math.floor(STRIP / width), 1);
    for (let top = 0; top < height; top += rows) {
      const strip = await createImageBitmap(bitmap, 0, top, width, Math.min(rows, height - top));
      if (top > 0) await new Promise(requestAnimationFrame);
      if (this.gone) return null;
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, top, gl.RGBA, gl.UNSIGNED_BYTE, strip);
      strip.close();
    }
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    if (this.sharpness) gl.texParameterf(gl.TEXTURE_2D, this.sharpness.TEXTURE_MAX_ANISOTROPY_EXT, 8);
    this.paper = colourOf(bitmap);
    bitmap.close();
    return texture;
  }

  private keep(side: number, texture: WebGLTexture, height: number) {
    const { gl } = this;
    const before = this.pictures.get(side);
    if (before) gl.deleteTexture(before.texture);
    // Drawn again, sharper: it is simply there.
    this.pictures.set(side, { texture, height, since: before ? -Infinity : performance.now() / 1000 });
    for (const [other, { texture, height }] of this.pictures) {
      const away = Math.abs(other / 2 - this.turned);
      // One drawn for a close look is big: only those at hand are kept.
      if (away <= (height > this.page.height ? 1.5 : KEPT + 1)) continue;
      gl.deleteTexture(texture);
      this.pictures.delete(other);
    }
  }

  private wake() {
    if (this.frame || this.gone) return;
    this.then = performance.now();
    this.frame = requestAnimationFrame(this.tick);
  }

  private readonly tick = (now: number) => {
    const dt = Math.min(Math.max(now - this.then, 0) / 1000, 1 / 30);
    this.then = now;
    const driving = this.close && this.driven;
    if (driving) {
      const step = ((this.view.height * DRIVE) / this.zoom.at) * dt;
      const { x, y } = this.drive;
      if (x !== 0) this.place.x = this.lookX.to + x * step;
      if (y !== 0) this.place.y = this.lookY.to + y * step;
    }
    const zooming = this.pull !== 0;
    if (zooming) this.zoomTo(this.zoom.to * Math.exp(this.pull * ZOOMING * dt));
    if (driving || zooming) this.look();
    const moving = [...this.sheets, this.zoom, this.lookX, this.lookY];
    for (const follower of moving) follower.step(dt);
    if (this.close) this.feelEdges();
    const coming = this.paint();
    this.frame = 0;
    if (coming || driving || zooming || moving.some((follower) => !follower.resting)) this.frame = requestAnimationFrame(this.tick);
  };

  /** Draws it as it is now; true while a page is still coming in. */
  private paint(): boolean {
    const { gl, view, page, sheets } = this;
    const at = (sheet: number) => sheets[sheet].at;
    const spine = [
      Math.floor(view.width / 2) + this.spineAt((sheet) => smooth(at(sheet))),
      Math.round(view.height * MIDDLE - page.height / 2),
    ];
    const look = [this.zoom.at, this.lookX.at, this.lookY.at];
    gl.viewport(0, 0, view.width, view.height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

    // The sheets lying on each side (only the top one is seen), and those in the air.
    const flying = sheets.flatMap(({ at }, sheet) => (at > 0 && at < 1 ? [sheet] : []));
    const unturned = sheets.findIndex(({ at }) => at < 1);
    const onLeft = (unturned < 0 ? sheets.length : unturned) - 1;
    const onRight = sheets.findIndex(({ at }) => at === 0);

    // The shadow, as wide as the booklet is now.
    const reach = flying.map((sheet) => edgeOf(at(sheet), this.lagOf(sheet)));
    const left = onLeft >= 0 ? -1 : Math.min(0, ...reach.map((edge) => edge.x));
    const right = onRight >= 0 ? 1 : Math.max(0, ...reach.map((edge) => edge.x));
    const book = [spine[0] + left * page.width, spine[1], spine[0] + right * page.width, spine[1] + page.height];
    const soft = view.height * 0.07;
    const bed = this.bedProgram;
    bed.use();
    gl.uniform2f(bed.at("u_view"), view.width, view.height);
    gl.uniform3fv(bed.at("u_look"), look);
    gl.uniform4fv(bed.at("u_book"), book);
    gl.uniform1f(bed.at("u_soft"), soft);
    gl.uniform4f(bed.at("u_rect"), book[0] - soft, book[1] - soft, book[2] + soft, book[3] + soft * 1.3);
    this.bedMesh.draw();

    // The edges of the sheets beneath, a hair each.
    const line = Math.max(1.5, view.height / 720);
    gl.uniform1f(bed.at("u_soft"), 0);
    gl.uniform1f(bed.at("u_line"), line);
    const beneath = (count: number) => Math.round(Math.min(count, 5) * line);
    const thickLeft = beneath(onLeft);
    const thickRight = onRight < 0 ? 0 : beneath(sheets.length - 1 - onRight);
    const inset = Math.round(line);
    if (thickLeft > 0) {
      gl.uniform4f(bed.at("u_rect"), book[0] - thickLeft, book[1] + inset, book[0], book[3] - inset);
      this.bedMesh.draw();
    }
    if (thickRight > 0) {
      gl.uniform4f(bed.at("u_rect"), book[2], book[1] + inset, book[2] + thickRight, book[3] - inset);
      this.bedMesh.draw();
    }

    const program = this.sheetProgram;
    program.use();
    gl.uniform2f(program.at("u_view"), view.width, view.height);
    gl.uniform3fv(program.at("u_look"), look);
    gl.uniform2fv(program.at("u_spine"), spine);
    gl.uniform2f(program.at("u_page"), page.width, page.height);
    gl.uniform3fv(program.at("u_paper"), this.paper);
    gl.uniform1i(program.at("u_front"), 0);
    gl.uniform1i(program.at("u_back"), 1);
    const shadows = reach.slice(0, MAX_SHADOWS).flatMap((edge) => [edge.x, edge.z]);
    if (shadows.length > 0) gl.uniform2fv(program.at("u_shadows"), shadows);

    let coming = false;
    const now = performance.now() / 1000;
    const sheet = (index: number, shaded: boolean) => {
      const side = (which: number, unit: number) => {
        const face = this.manual.faces[which];
        const picture = this.pictures.get(which);
        gl.activeTexture(gl.TEXTURE0 + unit);
        gl.bindTexture(gl.TEXTURE_2D, picture?.texture ?? this.blank);
        if (!face) return 1;
        if (!picture) return 0;
        const come = Math.min((now - picture.since) / COMING, 1);
        if (come < 1) coming = true;
        return smooth(Math.max(come, 0));
      };
      gl.uniform2f(program.at("u_come"), side(2 * index, 0), side(2 * index + 1, 1));
      gl.uniform2f(program.at("u_outer"), index === 0 ? 1 : 0, index === sheets.length - 1 ? 1 : 0);
      gl.uniform1f(program.at("u_turned"), at(index));
      gl.uniform1f(program.at("u_lag"), this.lagOf(index));
      gl.uniform1i(program.at("u_shadowCount"), shaded ? shadows.length / 2 : 0);
      // A bent sheet may pass over itself; between sheets the order is enough.
      gl.clear(gl.DEPTH_BUFFER_BIT);
      this.sheetMesh.draw();
    };
    gl.enable(gl.DEPTH_TEST);
    if (onLeft >= 0) sheet(onLeft, true);
    if (onRight >= 0) sheet(onRight, true);
    for (const index of flying.filter((index) => at(index) < 0.5).reverse()) sheet(index, false);
    for (const index of flying.filter((index) => at(index) >= 0.5)) sheet(index, false);
    gl.disable(gl.DEPTH_TEST);
    return coming;
  }

  /** Paper bends; the cover is stiffer. */
  private lagOf(sheet: number): number {
    const cover = sheet === 0 || (sheet === this.sheets.length - 1 && this.manual.faces.length % 2 === 0);
    return cover ? 0.22 : 0.6;
  }
}

const smooth = (t: number) => t * t * (3 - 2 * t);

/** Where the edge of a turning sheet is: across, and how high (shares of its width). Mirrors the shader. */
function edgeOf(turned: number, lag: number): { x: number; z: number } {
  const steps = 24;
  let [x, z] = [0, 0];
  for (let i = 0; i < steps; i++) {
    const t = Math.min(Math.max(turned * (1 + lag) - lag * (1 - (i + 0.5) / steps), 0), 1);
    x += Math.cos(Math.PI * smooth(t)) / steps;
    z += Math.sin(Math.PI * smooth(t)) / steps;
  }
  return { x, z };
}

/** The colour of a page seen from afar. */
function colourOf(bitmap: ImageBitmap): [number, number, number] {
  const ctx = new OffscreenCanvas(1, 1).getContext("2d")!;
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(bitmap, 0, 0, 1, 1);
  const [r, g, b] = ctx.getImageData(0, 0, 1, 1).data;
  return [r / 255, g / 255, b / 255];
}

class Program {
  private readonly program: WebGLProgram;
  private readonly places = new Map<string, WebGLUniformLocation | null>();
  constructor(
    private readonly gl: WebGL2RenderingContext,
    vertex: string,
    fragment: string,
  ) {
    this.program = gl.createProgram();
    for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(this.program, shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? "shader");
    }
    gl.linkProgram(this.program);
  }
  use() {
    this.gl.useProgram(this.program);
  }
  at(name: string): WebGLUniformLocation | null {
    let place = this.places.get(name);
    if (place === undefined) this.places.set(name, (place = this.gl.getUniformLocation(this.program, name)));
    return place;
  }
}

/** A unit square cut into `across` x `down` cells. */
class Mesh {
  private readonly array: WebGLVertexArrayObject;
  private readonly count: number;
  constructor(
    private readonly gl: WebGL2RenderingContext,
    across: number,
    down: number,
  ) {
    const points: number[] = [];
    for (let j = 0; j < down; j++) {
      for (let i = 0; i < across; i++) {
        const [l, r, t, b] = [i / across, (i + 1) / across, j / down, (j + 1) / down];
        // Counterclockwise on the screen: facing us until it is turned over.
        points.push(l, t, l, b, r, t, r, t, l, b, r, b);
      }
    }
    this.count = points.length / 2;
    this.array = gl.createVertexArray();
    gl.bindVertexArray(this.array);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(points), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  }
  draw() {
    this.gl.bindVertexArray(this.array);
    this.gl.drawArrays(this.gl.TRIANGLES, 0, this.count);
  }
}
