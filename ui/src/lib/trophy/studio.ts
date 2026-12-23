// Draws trophies (WebGL2), each in one go: polished metal, black stone and the
// game's planet under glass, in a dark room with long soft lights. The room is
// worked out per pixel (a light is seen in the metal where it hangs, the softer
// the rougher the metal), so there is nothing to load and nothing to prepare,
// and a trophy is sharp however near it is held.

import type { Game } from "../types";
import { findPalettes, hash, knownPalette, type Palette } from "../../scenes";
import { engrave, SHEET, type Story } from "./engraving";
import { CORNER_FLOATS, PLANET_R, PLANET_Y, trophyShape } from "./shape";

/** The rarer its rarest achievement (percent of all players), the rarer the metal. */
export type Metal = "silver" | "gold" | "white";
export const metalOf = (percent: number | null): Metal => (percent === null || percent >= 5 ? "silver" : percent >= 1 ? "gold" : "white");

/** Colour (as on a screen, 0 to 255), how rough, how much of a metal, how strongly it shows the room. */
const METALS: Record<Metal, { colour: [number, number, number]; rough: number; metal: number; room: number }> = {
  silver: { colour: [217, 221, 228], rough: 0.16, metal: 1, room: 1.25 },
  gold: { colour: [226, 179, 92], rough: 0.17, metal: 1, room: 1.25 },
  white: { colour: [255, 255, 255], rough: 0.22, metal: 0.1, room: 0.85 },
};

/** A trophy ready to be drawn. */
export interface Made {
  metal: Metal;
  palette: Palette;
  seed: number;
  engraving: OffscreenCanvas;
  texture: WebGLTexture | null;
}

/** How it is looked at. */
export interface View {
  /** Turned round itself and tipped towards the eye (radians). */
  turn: number;
  tilt: number;
  /** 1: the whole of it. */
  near: number;
  /** 0: at the whole of it; 1: down at its block. */
  aim: number;
  /** The planet's own time (ms). */
  time: number;
}

/** The lights of the room: where they hang, turned to the trophy; how large; how bright; their colour. */
const LIGHTS: { at: [number, number, number]; size: [number, number]; bright: number; colour?: [number, number, number] }[] = [
  { at: [0, 9, 1], size: [7, 5], bright: 5 },
  { at: [-8, 2.5, 4], size: [2, 9], bright: 7 },
  { at: [8, 3, 3], size: [1, 8], bright: 5, colour: [191, 208, 255] },
  { at: [5, 2, -8], size: [3, 6], bright: 3, colour: [143, 176, 255] },
  { at: [-5, 1, -8], size: [2, 6], bright: 2 },
  { at: [1.5, 1, 9], size: [0.7, 6], bright: 1.6 },
  { at: [-3, 5, 8], size: [7, 3], bright: 1.1 },
  { at: [3.5, -1, 9], size: [3, 4], bright: 0.5, colour: [191, 208, 255] },
  { at: [0, -6, 5], size: [12, 5], bright: 0.16, colour: [159, 180, 255] },
];

/** The eye is this far away, and sees this much up and down (radians). */
const FAR = 9.6;
const SIGHT = (24 * Math.PI) / 180;
/** The trophy turns round a point this high in it. */
const MIDDLE = 1.5;
/** The face on the front and back of the block: its middle, and its size. */
const FACE = { y: 0.335, width: 1.6, height: 0.5 };
const UNDER = 1.7;

const VS = `#version 300 es
layout(location=0) in vec3 a_place;
layout(location=1) in vec3 a_normal;
layout(location=2) in float a_stuff;
uniform vec4 u_pose;   // cos, sin of its turn; cos, sin of its tilt
uniform vec4 u_eye;    // height and distance of the eye; which way it looks (y, z)
uniform vec4 u_lens;
out vec3 v_place;
out vec3 v_normal;
out vec3 v_own;
out vec3 v_face;
flat out int v_stuff;
vec3 pose(vec3 p) {
  p = vec3(u_pose.x * p.x + u_pose.y * p.z, p.y, u_pose.x * p.z - u_pose.y * p.x);
  return vec3(p.x, u_pose.z * p.y - u_pose.w * p.z, u_pose.w * p.y + u_pose.z * p.z);
}
void main() {
  v_own = a_place;
  v_face = a_normal;
  v_stuff = int(a_stuff + 0.5);
  v_normal = pose(a_normal);
  v_place = pose(a_place - vec3(0.0, ${MIDDLE.toFixed(1)}, 0.0));
  vec2 from = v_place.yz - u_eye.xy;
  float away = dot(from, u_eye.zw);
  gl_Position = vec4(v_place.x * u_lens.x, dot(from, vec2(-u_eye.w, u_eye.z)) * u_lens.y, u_lens.z * away + u_lens.w, away);
}`;

const n = (value: number) => value.toFixed(4);

const FS = `#version 300 es
precision highp float;
in vec3 v_place;
in vec3 v_normal;
in vec3 v_own;
in vec3 v_face;
flat in int v_stuff;
uniform vec4 u_pose;
uniform vec4 u_eye;
uniform vec4 u_metal;     // colour, how rough
uniform vec2 u_kind;      // how much of a metal, how strongly it shows the room
uniform vec4 u_colours[4];
uniform vec2 u_planet;    // its seed, how far it has turned
uniform sampler2D u_cut;
uniform vec4 u_lights[${LIGHTS.length}];   // which way, how far
uniform vec3 u_right[${LIGHTS.length}];
uniform vec3 u_up[${LIGHTS.length}];
uniform vec2 u_size[${LIGHTS.length}];     // half of it
uniform vec3 u_bright[${LIGHTS.length}];
out vec4 o;

const float PI = 3.14159265;
/** How far stray light goes (radians). */
const float STRAY = 0.55;

// The planet's marble: the one of space (scenes/space/renderer.ts).
float corner(vec3 p) { p = fract(p * 0.3183099 + 0.1) * 17.0; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
float noise(vec3 x) {
  vec3 i = floor(x), f = fract(x);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(corner(i), corner(i + vec3(1, 0, 0)), f.x), mix(corner(i + vec3(0, 1, 0)), corner(i + vec3(1, 1, 0)), f.x), f.y),
             mix(mix(corner(i + vec3(0, 0, 1)), corner(i + vec3(1, 0, 1)), f.x), mix(corner(i + vec3(0, 1, 1)), corner(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}
vec3 swirl(vec3 p) { return vec3(noise(p), noise(p + vec3(5.2, 1.3, 2.8)), noise(p + vec3(1.7, 9.2, 3.4))) - 0.5; }
vec3 marble(vec3 m) {
  float seed = u_planet.x;
  vec3 p = m * 1.5 + seed * vec3(173.0, 291.0, 97.0);
  vec3 bent = m + 0.95 * swirl(p) + 0.3325 * swirl(p * 2.4 + 4.1);
  vec3 axis = normalize(vec3(cos(seed * 40.0), sin(seed * 40.0), 0.6 * cos(seed * 23.0)));
  float whole = dot(bent, axis) * 1.3 + seed * 7.0;
  float along = fract(whole);
  float s1 = u_colours[0].a, s2 = s1 + u_colours[1].a, s3 = s2 + u_colours[2].a;
  float w = max(fwidth(whole) * 0.75, 0.002);
  vec3 c = u_colours[0].rgb;
  c = mix(c, u_colours[1].rgb, smoothstep(s1 - w, s1 + w, along) * step(0.001, u_colours[1].a));
  c = mix(c, u_colours[2].rgb, smoothstep(s2 - w, s2 + w, along) * step(0.001, u_colours[2].a));
  c = mix(c, u_colours[3].rgb, smoothstep(s3 - w, s3 + w, along) * step(0.001, u_colours[3].a));
  c = mix(c, u_colours[0].rgb, smoothstep(1.0 - w, 1.0, along));
  return pow(c, vec3(2.2));
}
/** From the world to the trophy's own way of standing. */
vec3 own(vec3 d) {
  d = vec3(d.x, u_pose.z * d.y + u_pose.w * d.z, u_pose.z * d.z - u_pose.w * d.y);
  return vec3(u_pose.x * d.x - u_pose.y * d.z, d.y, u_pose.x * d.z + u_pose.y * d.x);
}
/** The place on the planet that looks this way: its axis leans, and it turns round it. */
vec3 leaning(vec3 way) {
  way = vec3(way.x * ${n(Math.cos(0.32))} + way.y * ${n(Math.sin(0.32))}, way.y * ${n(Math.cos(0.32))} - way.x * ${n(Math.sin(0.32))}, way.z);
  float c = cos(u_planet.y), s = sin(u_planet.y);
  return vec3(c * way.x - s * way.z, way.y, s * way.x + c * way.z);
}

/** How much of a light, "size" across, is seen from "off" its middle when all is spread by "soft" (radians). */
float seenOf(vec2 off, vec2 size, float far, float soft) {
  // The light, spread evenly over what is out of focus: none of it is lost.
  vec2 spread = vec2(far * soft);
  vec2 most = min(2.0 * spread, 2.0 * size);
  vec2 part = clamp(size - off + spread, vec2(0.0), most) / most;
  part = part * part * (3.0 - 2.0 * part) * most / (2.0 * spread);
  return part.x * part.y;
}
/** The room seen along d, out of focus by "soft"; and "stray": how much of the light strays far, as it does on what is not a perfect mirror. */
vec3 room(vec3 d, float soft, float stray) {
  vec3 c = mix(vec3(0.012, 0.014, 0.022), vec3(0.10, 0.13, 0.24), smoothstep(-0.5, 0.9, d.y));
  for (int i = 0; i < ${LIGHTS.length}; i++) {
    float facing = dot(d, u_lights[i].xyz);
    if (facing < 0.05) continue;
    vec3 at = d * (u_lights[i].w / facing);
    vec2 off = abs(vec2(dot(at, u_right[i]), dot(at, u_up[i])));
    float far = u_lights[i].w / facing;
    c += u_bright[i] * mix(seenOf(off, u_size[i], far, soft + 0.018), seenOf(off, u_size[i], far, soft + STRAY), stray);
  }
  return c;
}
/** All the light that falls on a surface facing this way. */
vec3 falling(vec3 way) {
  vec3 c = mix(vec3(0.02, 0.025, 0.045), vec3(0.085, 0.11, 0.2), smoothstep(-1.0, 1.0, way.y));
  for (int i = 0; i < ${LIGHTS.length}; i++) {
    vec2 size = 2.0 * u_size[i];
    c += u_bright[i] * max(dot(way, u_lights[i].xyz), 0.0) * size.x * size.y / (u_lights[i].w * u_lights[i].w * PI);
  }
  return c;
}

/** How much of the room a surface gives back (Karis' fit). */
vec3 mirrored(vec3 f0, float rough, float facing) {
  vec4 r = rough * vec4(-1.0, -0.0275, -0.572, 0.022) + vec4(1.0, 0.0425, 1.04, -0.04);
  float a = min(r.x * r.x, exp2(-9.28 * facing)) * r.x + r.y;
  vec2 ab = vec2(-1.04, 1.04) * a + r.zw;
  return f0 * ab.x + ab.y;
}
/** The shine of a lamp (GGX). */
vec3 shine(vec3 f0, float rough, vec3 normal, vec3 eye, vec3 lamp) {
  float a = rough * rough, a2 = a * a;
  vec3 halfway = normalize(lamp + eye);
  float nl = max(dot(normal, lamp), 0.0), nv = max(dot(normal, eye), 0.001), nh = max(dot(normal, halfway), 0.0);
  float d = nh * nh * (a2 - 1.0) + 1.0;
  float seen = 0.5 / max(nl * sqrt(a2 + (1.0 - a2) * nv * nv) + nv * sqrt(a2 + (1.0 - a2) * nl * nl), 0.0001);
  vec3 fresnel = f0 + (1.0 - f0) * pow(1.0 - max(dot(eye, halfway), 0.0), 5.0);
  return fresnel * (a2 / (PI * d * d)) * seen * nl;
}
const vec3 KEY = normalize(vec3(-3.0, 6.0, 5.0));
const vec3 RIM = normalize(vec3(4.0, 3.0, -5.0));
const vec3 RIM_LIGHT = 0.7 * vec3(0.337, 0.479, 1.0);
/** Out of focus by this much, for how rough it is. */
float blurred(float rough) { return rough * rough * 1.7; }

/** A surface of one stuff. "seen": the room as it shows in it. */
vec3 lit(vec3 colour, float metal, float rough, float strength, vec3 normal, vec3 eye, vec3 seen, vec3 fallen) {
  vec3 f0 = mix(vec3(0.04), colour, metal);
  vec3 flat_ = colour * (1.0 - metal);
  float facing = max(dot(normal, eye), 0.0);
  vec3 c = seen * strength * mirrored(f0, rough, facing) + flat_ * fallen * strength;
  c += 1.6 * (shine(f0, rough, normal, eye, KEY) + flat_ / PI * max(dot(normal, KEY), 0.0));
  return c + RIM_LIGHT * (shine(f0, rough, normal, eye, RIM) + flat_ / PI * max(dot(normal, RIM), 0.0));
}

/** As film sees it (ACES), and as a screen shows it. */
vec3 developed(vec3 c) {
  c *= 1.75;
  c = mat3(0.59719, 0.07600, 0.02840, 0.35458, 0.90834, 0.13383, 0.04823, 0.01566, 0.83777) * c;
  c = (c * (c + 0.0245786) - 0.000090537) / (c * (0.983729 * c + 0.4329510) + 0.238081);
  c = clamp(mat3(1.60475, -0.10208, -0.00327, -0.53108, 1.10813, -0.07276, -0.07367, -0.00605, 1.07602) * c, 0.0, 1.0);
  return mix(1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, c * 12.92, vec3(lessThan(c, vec3(0.0031308))));
}

void main() {
  vec3 eye = normalize(vec3(0.0, u_eye.x, u_eye.y) - v_place);
  vec3 normal = normalize(v_normal);
  vec3 way = reflect(-eye, normal);
  vec3 face = normalize(v_face);

  // What is cut in the stone, or in the plate under it. Read for all of it, as
  // its sharpness comes from what is beside it.
  bool under = v_stuff == 0 && face.y < -0.9 && v_own.y < 0.02;
  bool side = v_stuff == 1 && abs(face.z) > 0.9;
  vec2 at = under ? v_own.xz / ${n(UNDER)} + 0.5 : vec2(v_own.x * sign(face.z) / ${n(FACE.width)}, (v_own.y - ${n(FACE.y)}) / ${n(FACE.height)}) + 0.5;
  bool cut = (under || side) && all(greaterThan(at, vec2(0.0))) && all(lessThan(at, vec2(1.0)));
  at.y = 1.0 - at.y;
  vec2 sheet = under
    ? vec2(at.x * ${n(SHEET.under)}, ${n(SHEET.face * 2)} + at.y * ${n(SHEET.under)})
    : vec2(at.x * ${n(SHEET.width)}, (at.y + (face.z < 0.0 ? 1.0 : 0.0)) * ${n(SHEET.face)});
  vec4 engraved = texture(u_cut, sheet / vec2(${n(SHEET.width)}, ${n(SHEET.height)}));

  // The planet: itself, or as it shows in the metal round it ("shown": how much).
  bool stone = v_stuff == 1 || under;
  bool planet = v_stuff == 2;
  vec3 to = vec3(0.0, u_pose.z, u_pose.w) * ${n(PLANET_Y - MIDDLE)} - v_place;
  float along = dot(to, way);
  float off = length(to - way * along);
  float shown = !stone && !planet && along > 0.0 ? 1.0 - smoothstep(${n(PLANET_R - 0.05)}, ${n(PLANET_R + 0.05)}, off) : 0.0;
  vec3 there = planet ? normal : normalize(way * (along - sqrt(max(${n(PLANET_R * PLANET_R)} - off * off, 0.0))) - to);
  vec3 body = marble(leaning(planet ? face : own(there)));

  vec3 colour = planet ? body : stone ? vec3(0.0033, 0.0037, 0.0052) : u_metal.rgb;
  float rough = planet ? 0.28 : stone ? 0.32 : u_metal.a;
  float metal = planet || stone ? 0.0 : u_kind.x;
  float strength = planet || stone ? 0.9 : u_kind.y;
  // Under glass, or polished.
  float coat = planet ? 0.04 : 0.08;

  float facing = max(dot(normal, eye), 0.0);
  vec3 seen = room(way, blurred(rough), rough * 0.75);
  vec3 fallen = falling(normal);
  seen = mix(seen, body * (0.42 + fallen + 0.5 * max(dot(there, KEY), 0.0)), shown * 0.85);
  vec3 c = lit(colour, metal, rough, strength, normal, eye, seen, fallen);
  if (planet) c += body * 0.42;
  if (planet || stone) {
    c *= 1.0 - (0.04 + 0.96 * pow(1.0 - facing, 5.0));
    c += room(way, blurred(coat), coat * 0.2) * 0.9 * mirrored(vec3(0.04), coat, facing) + 1.6 * shine(vec3(0.04), 0.1, normal, eye, KEY);
  }
  // Not behind an "if": the picture would then only be read inside it, and its edge would show.
  vec3 ink = pow(engraved.rgb / max(engraved.a, 0.001), vec3(2.2));
  c = mix(c, lit(ink, 0.35, 0.45, 1.0, normal, eye, seen, fallen) + ink * 0.32, engraved.a * float(cut));
  o = vec4(developed(c), 1.0);
}`;

const linear = (value: number) => (value / 255 <= 0.04045 ? value / 255 / 12.92 : ((value / 255 + 0.055) / 1.055) ** 2.4);
const screen = (value: number) => Math.round(255 * (value <= 0.0031308 ? value * 12.92 : 1.055 * value ** (1 / 2.4) - 0.055));
/** The colour of what is written in a metal: paler than itself. */
const inkOf = (metal: Metal) => `rgb(${METALS[metal].colour.map((value) => screen(linear(value) * 0.45 + 0.55)).join(" ")})`;

const paletteOf = (game: Game) =>
  new Promise<Palette>((done) => {
    const known = knownPalette(game);
    if (known) done(known);
    else findPalettes([game], (_, palette) => done(palette));
  });

let line: Promise<unknown> = Promise.resolve();
/**
 * Everything about a trophy but its shape. One is made at a time, so nothing
 * that moves waits long for the work; not `wanted` any more when its turn
 * comes, it is null.
 */
export function make(game: Game, story: Story, metal: Metal, detail: number, wanted: () => boolean): Promise<Made | null> {
  const one = line.then(() => (wanted() ? made(game, story, metal, detail) : null));
  line = one.catch(() => {});
  return one;
}

async function made(game: Game, story: Story, metal: Metal, detail: number): Promise<Made> {
  const [palette, engraving] = await Promise.all([paletteOf(game), engrave(game, story, inkOf(metal), detail)]);
  return { metal, palette, seed: (hash(game.id) % 1000) / 1000, engraving, texture: null };
}

type Vector = [number, number, number];
const cross = (a: Vector, b: Vector): Vector => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (v: Vector): Vector => v.map((value) => value / Math.hypot(...v)) as Vector;

export class Studio {
  private readonly canvas = document.createElement("canvas");
  private readonly gl: WebGL2RenderingContext;
  private readonly sharpness: EXT_texture_filter_anisotropic | null;
  private readonly program: WebGLProgram;
  private readonly places = new Map<string, WebGLUniformLocation | null>();
  private readonly count: number;
  private closed = false;

  /**
   * Opens one, or throws where there is no WebGL2. The very first time the
   * graphics card takes half a second to prepare how to draw it; that is waited
   * for, not stood still for. `onLost`: the card let go of everything, so
   * nothing can be drawn here any more.
   */
  static async open(onLost: () => void): Promise<Studio> {
    const studio = new Studio(onLost);
    const { gl, program } = studio;
    const parallel = gl.getExtension("KHR_parallel_shader_compile");
    while (parallel && !gl.isContextLost() && !gl.getProgramParameter(program, parallel.COMPLETION_STATUS_KHR)) await new Promise((then) => setTimeout(then, 16));
    if (!gl.getProgramParameter(program, gl.LINK_STATUS) && !gl.isContextLost()) {
      const log = gl.getAttachedShaders(program)?.map((shader) => gl.getShaderInfoLog(shader));
      throw new Error(`trophy: ${[gl.getProgramInfoLog(program), ...(log ?? [])].join(" ")}`);
    }
    studio.furnish();
    return studio;
  }

  private constructor(onLost: () => void) {
    const gl = this.canvas.getContext("webgl2", { alpha: true, antialias: true, premultipliedAlpha: true });
    if (!gl) throw new Error("WebGL2 is not available");
    this.gl = gl;
    this.canvas.addEventListener("webglcontextlost", () => !this.closed && onLost());
    this.sharpness = gl.getExtension("EXT_texture_filter_anisotropic");
    this.program = gl.createProgram();
    for (const [type, source] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, FS]] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(this.program, shader);
      gl.deleteShader(shader);
    }
    gl.linkProgram(this.program);

    const { corners, triangles } = trophyShape();
    this.count = triangles.length;
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, corners, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, triangles, gl.STATIC_DRAW);
    for (const [place, size, from] of [[0, 3, 0], [1, 3, 3], [2, 1, 6]]) {
      gl.enableVertexAttribArray(place);
      gl.vertexAttribPointer(place, size, gl.FLOAT, false, CORNER_FLOATS * 4, from * 4);
    }
    gl.enable(gl.DEPTH_TEST);
    gl.clearColor(0, 0, 0, 0);
  }

  /** The lights are hung. */
  private furnish(): void {
    const { gl } = this;
    gl.useProgram(this.program);
    const of = LIGHTS.map(({ at, size, bright, colour = [255, 255, 255] }) => {
      const way = unit(at);
      const right = unit(cross([0, 1, 0], [-way[0], -way[1], -way[2]]));
      return { way, far: Math.hypot(...at), right, up: cross([-way[0], -way[1], -way[2]], right), half: size.map((side) => side / 2), bright: colour.map((value) => linear(value) * bright) };
    });
    gl.uniform4fv(this.at("u_lights"), of.flatMap(({ way, far }) => [...way, far]));
    gl.uniform3fv(this.at("u_right"), of.flatMap(({ right }) => right));
    gl.uniform3fv(this.at("u_up"), of.flatMap(({ up }) => up));
    gl.uniform2fv(this.at("u_size"), of.flatMap(({ half }) => half));
    gl.uniform3fv(this.at("u_bright"), of.flatMap(({ bright }) => bright));
  }

  private at(name: string): WebGLUniformLocation | null {
    if (!this.places.has(name)) this.places.set(name, this.gl.getUniformLocation(this.program, name));
    return this.places.get(name)!;
  }

  /** Draws it over the whole of `onto`, which has the size it is to be drawn in. */
  draw(made: Made, onto: HTMLCanvasElement, { turn, tilt, near, aim, time }: View): void {
    const { gl, canvas } = this;
    const { width, height } = onto;
    if (width === 0 || height === 0 || gl.isContextLost()) return;
    // Only ever larger: many sizes in turn would each make it anew.
    if (canvas.width < width || canvas.height < height) {
      canvas.width = Math.max(canvas.width, width);
      canvas.height = Math.max(canvas.height, height);
    }
    gl.viewport(0, canvas.height - height, width, height);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);

    const { colour, rough, metal, room } = METALS[made.metal];
    gl.uniform4f(this.at("u_metal"), linear(colour[0]), linear(colour[1]), linear(colour[2]), rough);
    gl.uniform2f(this.at("u_kind"), metal, room);
    gl.uniform4fv(this.at("u_colours"), made.palette);
    gl.uniform2f(this.at("u_planet"), made.seed, made.seed * Math.PI * 2 + time * 0.00022);
    gl.uniform4f(this.at("u_pose"), Math.cos(turn), Math.sin(turn), Math.cos(tilt), Math.sin(tilt));

    const [eyeY, eyeZ] = [0.95 - 1.85 * aim, FAR / near];
    const down = 0.02 - 1.17 * aim - eyeY;
    const length = Math.hypot(down, eyeZ);
    gl.uniform4f(this.at("u_eye"), eyeY, eyeZ, down / length, -eyeZ / length);
    const [first, last] = [0.3, 30];
    const zoom = 1 / Math.tan(SIGHT / 2);
    gl.uniform4f(this.at("u_lens"), (zoom * height) / width, zoom, (last + first) / (last - first), (-2 * last * first) / (last - first));

    if (made.texture) gl.bindTexture(gl.TEXTURE_2D, made.texture);
    else {
      made.texture = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, made.texture);
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, made.engraving);
      gl.generateMipmap(gl.TEXTURE_2D);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      if (this.sharpness) gl.texParameterf(gl.TEXTURE_2D, this.sharpness.TEXTURE_MAX_ANISOTROPY_EXT, 8);
    }
    gl.drawElements(gl.TRIANGLES, this.count, gl.UNSIGNED_SHORT, 0);
    const context = onto.getContext("2d")!;
    context.globalCompositeOperation = "copy";
    context.drawImage(canvas, 0, 0, width, height, 0, 0, width, height);
  }

  /** It is not drawn any more, for now. */
  drop(made: Made): void {
    this.gl.deleteTexture(made.texture);
    made.texture = null;
  }

  /** The graphics card gets everything back at once. */
  close(): void {
    this.closed = true;
    this.gl.getExtension("WEBGL_lose_context")?.loseContext();
  }
}
