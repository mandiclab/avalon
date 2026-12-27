// Draws the scene with WebGL2, in four draws a frame: the stars, the glow
// round the bodies, every body as a glowing sphere and the orbits as fine
// lines. Colour and light are worked out per pixel, so a body is sharp at any
// zoom and nothing is ever pre-drawn; the CPU only fills two small arrays.
// Out of focus, what was drawn is made small, blurred there and laid back over
// itself, which costs next to nothing. Wholly out of focus nothing sharp is left
// to see, and it can be drawn small to begin with (a canvas of SOFT_LINES).

import { SWATCHES } from "./palette";
import { generator } from "./random";

/** Floats per body: centre x, y, radius, depth | its palette | opacity, glow, depth per radius, seed | beacon, spin, unused. */
export const BODY_FLOATS = 12 + SWATCHES * 4;
/** Floats per orbit: centre x, z, distance | opacity, the angle of its first body, bodies on it. */
export const ORBIT_FLOATS = 6;
/** A game starting shines a beacon this far past its surface (a share of the screen height), whatever its size. */
export const BEACON_REACH = 0.2;

export interface Projection {
  /** The point of the plane the camera looks at (world x, z). */
  cx: number;
  cz: number;
  /** CSS px per world unit. */
  k: number;
  /** Where that point is on screen (CSS px). */
  ox: number;
  oy: number;
  sin: number;
  cos: number;
  /** World depth that maps to the far end of the depth range. */
  depth: number;
  /** How far the plane is turned round the point looked at (radians). */
  turn: number;
  /** One over the camera's distance from that point (world units); 0: from very far away. */
  lens: number;
}

/** The scene as one camera sees it. */
export interface Frame {
  time: number;
  projection: Projection;
  /** The stars' drift (a fraction of the screen) and how bright they are. */
  starShift: [number, number];
  starAlpha: number;
  /** How far the camera has gone by them sideways (a fraction of the screen): some are nearer, so they move more, and are
      larger and brighter. None: they are all as far. */
  starsBy: number | null;
  bodies: Float32Array;
  bodyCount: number;
  orbits: Float32Array;
  orbitCount: number;
}

export interface Renderer {
  resize(width: number, height: number, dpr: number): void;
  /** Starts a new picture, over what is behind the canvas darkened this much (0 to 1); what is drawn until `finish` goes over what is there. */
  begin(dark: number): void;
  draw(frame: Frame): void;
  /** Puts it out of focus this far: 0 sharp, 1 wholly soft. */
  finish(soft: number): void;
  destroy(): void;
}

/** Nothing is drawn nearer to the camera than this (of its distance from the point looked at); it fades out before. */
export const NEAREST = 0.16;
const ORBIT_SEGMENTS = 512;
/** Orbit lines are this wide (CSS px). */
const ORBIT_WIDTH = 1;
/** Stars per million CSS px² of screen. */
const STAR_DENSITY = 520;
/** The blur is worked out on a picture about this many lines high, whatever the screen... */
export const SOFT_LINES = 540;
/** ...with this much between its samples (lines of it); the bell reaches eight of them each way. */
const SOFT_STEP = 0.75;
/** How much brighter the soft picture is made. */
const SOFT_LIGHT = 1.35;

const STARS_VS = `#version 300 es
layout(location = 0) in vec2 a_pos;
layout(location = 1) in vec3 a_star; // size (css px), brightness, twinkle seed
uniform vec2 u_shift;
uniform float u_deep; // 1: some are nearer...
uniform float u_by;   // ...and go by quicker
uniform float u_time;
uniform float u_dpr;
uniform float u_alpha;
out float v_alpha;
void main() {
  float near = fract(a_star.z * 7.31);
  vec2 p = fract(a_pos + u_shift + vec2(u_by * (0.4 + 1.6 * near * near), 0.0));
  gl_Position = vec4(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
  // On a small canvas one smaller than a pixel is drawn larger, and as much fainter.
  float size = a_star.x * mix(1.0, 0.9 + 0.7 * near, u_deep) * u_dpr;
  gl_PointSize = u_dpr < 1.0 ? max(size, 2.0) : size;
  float twinkle = 0.5 + 0.5 * sin(u_time * (0.3 + a_star.z * 0.8) + a_star.z * 113.0);
  v_alpha = min(a_star.y * mix(1.0, 1.1 + 0.8 * near, u_deep), 1.0) * mix(0.45, 1.0, twinkle) * u_alpha;
  if (u_dpr < 1.0) v_alpha *= pow(min(size / 2.0, 1.0), 2.0);
}`;

const STARS_FS = `#version 300 es
precision mediump float;
in float v_alpha;
out vec4 o;
void main() {
  float a = v_alpha * (1.0 - smoothstep(0.15, 1.0, length(gl_PointCoord * 2.0 - 1.0)));
  o = vec4(vec3(0.86, 0.9, 1.0) * a, a);
}`;

/** The attributes of a body, shared by the spheres and their glow. */
const BODY_ATTRIBUTES = `
layout(location = 0) in vec2 a_corner;
layout(location = 1) in vec4 a_geo;  // centre (css px), radius (css px), depth
layout(location = 2) in vec4 a_c0;   // palette: colour, share
layout(location = 3) in vec4 a_c1;
layout(location = 4) in vec4 a_c2;
layout(location = 5) in vec4 a_c3;
layout(location = 6) in vec4 a_misc; // opacity, glow, depth per radius, seed
layout(location = 7) in vec4 a_light; // beacon (0 to 1, already breathing), spin (radians a second), unused
uniform vec2 u_view;
uniform float u_dpr;
vec4 place(vec2 corner, float radius) {
  vec2 p = a_geo.xy + corner * radius;
  return vec4(p.x / u_view.x * 2.0 - 1.0, 1.0 - p.y / u_view.y * 2.0, a_geo.w, 1.0);
}`;

const BODIES_VS = `#version 300 es
${BODY_ATTRIBUTES}
out vec2 v_uv;
flat out float v_edge;
flat out vec4 v_c0;
flat out vec4 v_c1;
flat out vec4 v_c2;
flat out vec4 v_c3;
flat out vec4 v_misc;
flat out float v_depth;
flat out float v_spin;
void main() {
  // Room around the disc for its soft edge.
  vec2 corner = a_corner * (1.0 + 1.5 / max(a_geo.z * min(u_dpr, 1.0), 0.25));
  gl_Position = place(corner, a_geo.z);
  v_uv = vec2(corner.x, -corner.y);
  v_edge = 1.0 / max(a_geo.z * u_dpr, 0.5);
  v_c0 = a_c0;
  v_c1 = a_c1;
  v_c2 = a_c2;
  v_c3 = a_c3;
  v_misc = a_misc;
  v_depth = a_geo.w;
  v_spin = a_light.y;
}`;

const BODIES_FS = `#version 300 es
precision highp float;
in vec2 v_uv;
flat in float v_edge;
flat in vec4 v_c0;
flat in vec4 v_c1;
flat in vec4 v_c2;
flat in vec4 v_c3;
flat in vec4 v_misc;
flat in float v_depth;
flat in float v_spin;
out vec4 o;
// How many times the bands of colour go round the marble...
const float BANDS = 1.3;
// ...how far they swirl out of line (in two sizes of swirl)...
const float SWIRL = 0.95;
// ...and how wide the soft seams between them are (a share of one band).
const float SEAM = 0.012;
// Each turns on its own axis, upright to the plane, at its own pace (v_spin,
// radians a second: the bigger, the slower).

uniform float u_time;
uniform vec2 u_tilt; // sin and cos of how far the camera looks down
uniform float u_turn; // how far the plane is turned

// Smooth noise in space (value noise), for the swirl.
float hash(vec3 p) {
  p = fract(p * 0.3183099 + 0.1);
  p *= 17.0;
  return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}
float noise(vec3 x) {
  vec3 i = floor(x);
  vec3 f = fract(x);
  f = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(mix(hash(i), hash(i + vec3(1, 0, 0)), f.x), mix(hash(i + vec3(0, 1, 0)), hash(i + vec3(1, 1, 0)), f.x), f.y),
    mix(mix(hash(i + vec3(0, 0, 1)), hash(i + vec3(1, 0, 1)), f.x), mix(hash(i + vec3(0, 1, 1)), hash(i + vec3(1, 1, 1)), f.x), f.y),
    f.z);
}
vec3 swirl(vec3 p) {
  return vec3(noise(p), noise(p + vec3(5.2, 1.3, 2.8)), noise(p + vec3(1.7, 9.2, 3.4))) - 0.5;
}

void main() {
  float r = length(v_uv);
  float cover = (1.0 - smoothstep(1.0 - v_edge, 1.0 + v_edge, r)) * v_misc.x;
  if (cover <= 0.002) discard;
  vec2 uv = v_uv / max(r, 1.0);
  float nz = sqrt(max(1.0 - dot(uv, uv), 0.0));
  vec3 n = vec3(uv, nz);

  // The point of the surface on the marble itself: seen from the camera's
  // height, turned with the plane and with the marble's own spin, so turning
  // the scene shows its other side. The plane turns it the same way round as
  // it turns everything else on screen (hence minus): turning the scene never
  // looks like the marble spinning faster.
  float seed = v_misc.w;
  vec3 up = vec3(0.0, u_tilt.y, u_tilt.x);
  vec3 away = vec3(0.0, u_tilt.x, -u_tilt.y);
  vec3 local = vec3(n.x, dot(n, up), dot(n, away));
  float spin = u_time * v_spin + seed * 6.2832 - u_turn;
  float cs = cos(spin);
  float sn = sin(spin);
  vec3 m = vec3(local.x * cs - local.z * sn, local.y, local.x * sn + local.z * cs);

  // A marble: its colours run round it in bands, each as wide as its share,
  // swirled out of line into irregular streaks and ribbons, meeting in narrow
  // soft seams. The game's seed picks its own swirl and its own way round.
  vec3 p = m * 1.5 + seed * vec3(173.0, 291.0, 97.0);
  vec3 bent = m + SWIRL * swirl(p) + SWIRL * 0.35 * swirl(p * 2.4 + 4.1);
  vec3 axis = normalize(vec3(cos(seed * 40.0), sin(seed * 40.0), 0.6 * cos(seed * 23.0)));
  float t = fract(dot(bent, axis) * BANDS + seed * 7.0);
  // Where each colour starts along a band: after the shares of those before it.
  float s1 = v_c0.a;
  float s2 = s1 + v_c1.a;
  float s3 = s2 + v_c2.a;
  vec3 color = v_c0.rgb;
  color = mix(color, v_c1.rgb, smoothstep(s1 - SEAM, s1 + SEAM, t) * step(0.001, v_c1.a));
  color = mix(color, v_c2.rgb, smoothstep(s2 - SEAM, s2 + SEAM, t) * step(0.001, v_c2.a));
  color = mix(color, v_c3.rgb, smoothstep(s3 - SEAM, s3 + SEAM, t) * step(0.001, v_c3.a));
  // ...and back to the first colour as the band ends.
  color = mix(color, v_c0.rgb, smoothstep(1.0 - SEAM, 1.0, t));

  // It shines by its own light, the more played a little brighter, a touch
  // deeper toward its edge so it reads as round, with the small soft gleam of
  // glass up on its left.
  float glow = v_misc.y;
  color *= (0.72 + 0.28 * sqrt(min(glow, 2.0))) * mix(0.7, 1.0, pow(nz, 0.6));
  float gleam = pow(max(dot(n, normalize(vec3(-0.4, 0.5, 0.77))), 0.0), 48.0);
  color += vec3(0.55) * gleam;
  gl_FragDepth = (v_depth - nz * v_misc.z) * 0.5 + 0.5;
  o = vec4(color * cover, cover);
}`;

const HALOS_VS = `#version 300 es
${BODY_ATTRIBUTES}
// The glow of the most played game reaches this many radii from its centre; less played ones less
// far, and a game starting further (its glow goes past 1).
const float REACH = 4.5;
// A game starting also shines a beacon: a wide light measured on the screen, not in
// radii, so even the smallest body is plain to see.
const float BEACON_REACH = ${BEACON_REACH.toFixed(3)};
out vec2 v_uv;
flat out float v_reach;
flat out vec2 v_size; // the body's radius and the drawn square's half side (css px)
flat out vec2 v_beacon;
flat out vec4 v_light;
void main() {
  float glow = a_misc.y;
  v_reach = 1.0 + (REACH - 1.0) * glow;
  float beacon = a_light.x * a_misc.x;
  v_beacon = vec2(beacon, BEACON_REACH * u_view.y);
  v_size = vec2(a_geo.z, max(a_geo.z * v_reach, beacon > 0.001 ? a_geo.z + v_beacon.y : 0.0));
  // Nothing to draw for a game that was not played (and is not starting).
  gl_Position = glow * a_misc.x < 0.004 && beacon <= 0.001 ? vec4(2.0, 2.0, 2.0, 1.0) : place(a_corner, v_size.y);
  v_uv = a_corner;
  // The glow takes the body's colours together, a little whiter.
  vec3 color = a_c0.rgb * a_c0.a + a_c1.rgb * a_c1.a + a_c2.rgb * a_c2.a + a_c3.rgb * a_c3.a;
  v_light = vec4(mix(color, vec3(1.0), 0.3), glow * a_misc.x);
}`;

const HALOS_FS = `#version 300 es
precision highp float;
in vec2 v_uv;
flat in float v_reach;
flat in vec2 v_size;
flat in vec2 v_beacon;
flat in vec4 v_light;
out vec4 o;
void main() {
  // Distance from the surface in radii: bright close in, a wide faint haze, gone by the edge.
  // A glow past 1 (a game starting) only makes the haze stronger and wider.
  float radius = v_size.x;
  float px = length(v_uv) * v_size.y;
  float s = max(px / radius, 1.0) - 1.0;
  float light = 0.4 * exp(-2.8 * s) * min(v_light.a, 1.0) + 0.07 * exp(-0.8 * s) * v_light.a;
  light *= 1.0 - smoothstep(0.45, 1.0, s / max(v_reach - 1.0, 1e-3));
  // The beacon, by distance from the surface on screen: a bright close glow and a wide soft one.
  float b = max(px - radius, 0.0) / v_beacon.y;
  light += v_beacon.x * (0.8 * exp(-11.0 * b) + 0.2 * exp(-3.5 * b)) * (1.0 - smoothstep(0.5, 1.0, b));
  // A whisper of noise, so the faint haze never shows bands.
  float noise = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
  light = max(light + (noise - 0.5) / 255.0, 0.0);
  o = vec4(v_light.rgb * light, 0.0);
}`;

const ORBITS_VS = `#version 300 es
layout(location = 0) in vec2 a_vertex; // angle on the orbit, side of the line (-1 or 1)
layout(location = 1) in vec3 a_orbit;  // centre (world x, z), distance
layout(location = 2) in vec3 a_trail;  // opacity, the angle of its first body, bodies on it
uniform vec2 u_view;
uniform float u_dpr;
uniform vec3 u_camera; // the point looked at (world x, z), css px per world unit
uniform vec4 u_frame;  // where that point is on screen (css px), sin and cos of the elevation
uniform vec2 u_turn;   // cos and sin of how far the plane is turned
uniform float u_lens;  // one over the camera's distance from the point looked at
uniform float u_depth;
uniform float u_width;
uniform float u_light;
out float v_across;
out float v_alpha;
void main() {
  float t = a_vertex.x;
  // Turned round the point looked at: across the screen and into it.
  mat2 turn = mat2(u_turn.x, u_turn.y, -u_turn.y, u_turn.x);
  vec2 d = turn * (a_orbit.xy + vec2(cos(t), sin(t)) * a_orbit.z - u_camera.xy);
  // How far away it is, as a share of the point looked at: nearer is larger.
  float away = 1.0 + u_lens * d.y * u_frame.w;
  float scale = u_camera.z / max(away, 0.05);
  vec2 level = vec2(d.x, -d.y * u_frame.z);
  vec2 p = u_frame.xy + level * scale;
  vec2 tangent = turn * vec2(-sin(t), cos(t));
  vec2 along = vec2(tangent.x, -tangent.y * u_frame.z) * away - level * (u_lens * tangent.y * u_frame.w);
  vec2 normal = normalize(vec2(-along.y, along.x));
  float halfWidth = u_width * 0.5 + 1.0 / u_dpr;
  p += normal * a_vertex.y * halfWidth;
  gl_Position = vec4(p.x / u_view.x * 2.0 - 1.0, 1.0 - p.y / u_view.y * 2.0, d.y * u_frame.w / u_depth, 1.0);
  // Brighter just behind each body on it, fading along the way it came.
  float behind = mod(a_trail.y - t, 6.28318531 / a_trail.z);
  v_alpha = u_light * a_trail.x * (0.3 + 0.7 * exp(-behind * 1.2));
  // Orbits too small on screen to follow fade away.
  v_alpha *= smoothstep(5.0, 18.0, a_orbit.z * scale);
  // So does what comes right up to the camera, before it is behind it.
  v_alpha *= smoothstep(${NEAREST.toFixed(3)}, ${(NEAREST * 2).toFixed(3)}, away);
  v_across = a_vertex.y * halfWidth;
}`;

const ORBITS_FS = `#version 300 es
precision highp float;
in float v_across;
in float v_alpha;
uniform float u_width;
uniform float u_dpr;
out vec4 o;
void main() {
  float soft = 0.5 / u_dpr;
  float a = v_alpha * (1.0 - smoothstep(u_width * 0.5 - soft, u_width * 0.5 + soft, abs(v_across)));
  o = vec4(vec3(0.76, 0.83, 0.97) * a, a);
}`;

const WHOLE_VS = `#version 300 es
layout(location = 0) in vec2 a_corner;
out vec2 v_at;
void main() {
  gl_Position = vec4(a_corner, 0.0, 1.0);
  v_at = a_corner * 0.5 + 0.5;
}`;

/** One way of the blur, across or down: a bell, wide enough that no step of it is seen. */
const BLUR_FS = `#version 300 es
precision highp float;
in vec2 v_at;
uniform sampler2D u_picture;
uniform vec2 u_step;
out vec4 o;
void main() {
  vec4 sum = texture(u_picture, v_at);
  float whole = 1.0;
  for (int i = 1; i <= 8; i++) {
    float x = float(i) / 3.2;
    float share = exp(-0.5 * x * x);
    sum += share * (texture(u_picture, v_at + u_step * float(i)) + texture(u_picture, v_at - u_step * float(i)));
    whole += 2.0 * share;
  }
  o = sum / whole;
}`;

/** The soft picture laid over the sharp one; blurring spreads light thin, so it is given some back. */
const SOFT_FS = `#version 300 es
precision highp float;
in vec2 v_at;
uniform sampler2D u_picture;
uniform float u_soft;
uniform float u_light;
out vec4 o;
void main() {
  vec4 c = min(texture(u_picture, v_at) * u_light, 1.0);
  // A whisper of noise, so faint light never shows bands.
  float noise = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
  o = max(c + (noise - 0.5) / 255.0, 0.0) * u_soft;
}`;

/** The renderer for `canvas`, or null where WebGL2 is not available. */
export function createRenderer(canvas: HTMLCanvasElement): Renderer | null {
  const context = canvas.getContext("webgl2", {
    alpha: true,
    premultipliedAlpha: true,
    antialias: false,
    depth: true,
    stencil: false,
    powerPreference: "low-power",
  });
  if (!context) return null;
  const gl: WebGL2RenderingContext = context;

  let width = 1;
  let height = 1;
  let dpr = 1;
  let starCount = 0;
  let lost = false;
  /** The picture made smaller and smaller, half each time; the last has a twin, to blur back and forth. */
  let small: { texture: WebGLTexture; frame: WebGLFramebuffer; width: number; height: number }[] = [];
  /** The blur has been drawn once: the graphics card is ready for it. */
  let warm = false;
  let parts = build();

  /** Programs, buffers and vertex layouts; made again if the GPU drops them. */
  function build() {
    const stars = program(STARS_VS, STARS_FS);
    const bodies = program(BODIES_VS, BODIES_FS);
    const halos = program(HALOS_VS, HALOS_FS);
    const orbits = program(ORBITS_VS, ORBITS_FS);
    const blur = program(WHOLE_VS, BLUR_FS);
    const softened = program(WHOLE_VS, SOFT_FS);

    const quad = buffer(new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    const ring = new Float32Array((ORBIT_SEGMENTS + 1) * 4);
    for (let i = 0; i <= ORBIT_SEGMENTS; i++) {
      const angle = (i / ORBIT_SEGMENTS) * Math.PI * 2;
      ring.set([angle, -1, angle, 1], i * 4);
    }
    const ringBuffer = buffer(ring, gl.STATIC_DRAW);
    const starBuffer = buffer(new Float32Array(0), gl.STATIC_DRAW);
    const bodyBuffer = buffer(new Float32Array(0), gl.DYNAMIC_DRAW);
    const orbitBuffer = buffer(new Float32Array(0), gl.DYNAMIC_DRAW);

    const starsLayout = layout(() => {
      gl.bindBuffer(gl.ARRAY_BUFFER, starBuffer);
      attribute(0, 2, 5, 0, 0);
      attribute(1, 3, 5, 2, 0);
    });
    // The spheres and their glow read the same bodies.
    const bodiesLayout = layout(() => {
      gl.bindBuffer(gl.ARRAY_BUFFER, quad);
      attribute(0, 2, 2, 0, 0);
      gl.bindBuffer(gl.ARRAY_BUFFER, bodyBuffer);
      for (let i = 0; i < BODY_FLOATS / 4; i++) attribute(1 + i, 4, BODY_FLOATS, i * 4, 1);
    });
    const wholeLayout = layout(() => {
      gl.bindBuffer(gl.ARRAY_BUFFER, quad);
      attribute(0, 2, 2, 0, 0);
    });
    const orbitsLayout = layout(() => {
      gl.bindBuffer(gl.ARRAY_BUFFER, ringBuffer);
      attribute(0, 2, 2, 0, 0);
      gl.bindBuffer(gl.ARRAY_BUFFER, orbitBuffer);
      attribute(1, 3, ORBIT_FLOATS, 0, 1);
      attribute(2, 3, ORBIT_FLOATS, 3, 1);
    });

    return {
      stars: { ...stars, layout: starsLayout, buffer: starBuffer },
      bodies: { ...bodies, layout: bodiesLayout, buffer: bodyBuffer },
      halos,
      orbits: { ...orbits, layout: orbitsLayout, buffer: orbitBuffer },
      blur,
      softened,
      whole: wholeLayout,
      all: [stars.program, bodies.program, halos.program, orbits.program, blur.program, softened.program],
      buffers: [quad, ringBuffer, starBuffer, bodyBuffer, orbitBuffer],
      layouts: [starsLayout, bodiesLayout, orbitsLayout, wholeLayout],
    };
  }

  function program(vertex: string, fragment: string) {
    const made = gl.createProgram()!;
    for (const [type, source] of [
      [gl.VERTEX_SHADER, vertex],
      [gl.FRAGMENT_SHADER, fragment],
    ] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS) && !gl.isContextLost()) {
        throw new Error(`space: ${gl.getShaderInfoLog(shader)}`);
      }
      gl.attachShader(made, shader);
      gl.deleteShader(shader);
    }
    gl.linkProgram(made);
    if (!gl.getProgramParameter(made, gl.LINK_STATUS) && !gl.isContextLost()) {
      throw new Error(`space: ${gl.getProgramInfoLog(made)}`);
    }
    const uniforms = new Map<string, WebGLUniformLocation | null>();
    const at = (name: string) => {
      if (!uniforms.has(name)) uniforms.set(name, gl.getUniformLocation(made, name));
      return uniforms.get(name)!;
    };
    return { program: made, at };
  }

  function buffer(data: Float32Array, usage: number): WebGLBuffer {
    const made = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, made);
    gl.bufferData(gl.ARRAY_BUFFER, data, usage);
    return made;
  }

  function layout(describe: () => void): WebGLVertexArrayObject {
    const made = gl.createVertexArray()!;
    gl.bindVertexArray(made);
    describe();
    gl.bindVertexArray(null);
    return made;
  }

  function attribute(location: number, size: number, stride: number, offset: number, divisor: number) {
    gl.enableVertexAttribArray(location);
    gl.vertexAttribPointer(location, size, gl.FLOAT, false, stride * 4, offset * 4);
    gl.vertexAttribDivisor(location, divisor);
  }

  /** A fresh sky for this screen size: the same stars every time. */
  function scatterStars() {
    const next = generator(0x5eed);
    starCount = Math.round(((width * height) / 1e6) * STAR_DENSITY);
    const data = new Float32Array(starCount * 5);
    for (let i = 0; i < starCount; i++) {
      // Most stars are faint pinpricks; a few are brighter and a little larger.
      const bright = next() ** 3;
      data.set([next(), next(), 1.1 + bright * 1.6, 0.18 + bright * 0.7, next()], i * 5);
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, parts.stars.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
  }

  function dropSmall() {
    for (const { texture, frame } of small) {
      gl.deleteTexture(texture);
      gl.deleteFramebuffer(frame);
    }
    small = [];
  }

  /** The small pictures for this screen size, made when first needed. */
  function makeSmall() {
    let [w, h] = [canvas.width, canvas.height];
    const large = () => h > SOFT_LINES * 1.4;
    const add = () => {
      const texture = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, w, h);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      const frame = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, frame);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
      small.push({ texture, frame, width: w, height: h });
    };
    do {
      if (large()) [w, h] = [Math.max(Math.round(w / 2), 1), Math.max(Math.round(h / 2), 1)];
      add();
    } while (large());
    add();
  }

  /** Puts what is on the canvas out of focus. */
  function soften(soft: number) {
    if (small.length === 0) makeSmall();
    let from = { frame: null as WebGLFramebuffer | null, width: canvas.width, height: canvas.height };
    for (const to of small.slice(0, -1)) {
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, from.frame);
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, to.frame);
      gl.blitFramebuffer(0, 0, from.width, from.height, 0, 0, to.width, to.height, gl.COLOR_BUFFER_BIT, gl.LINEAR);
      from = to;
    }

    const [last, twin] = small.slice(-2);
    const { blur, softened, whole } = parts;
    const step = (SOFT_STEP * soft * last.height) / SOFT_LINES;
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.bindVertexArray(whole);
    gl.activeTexture(gl.TEXTURE0);
    gl.viewport(0, 0, last.width, last.height);
    gl.useProgram(blur.program);
    for (const [picture, into, x, y] of [
      [last, twin, step / last.width, 0],
      [twin, last, 0, step / last.height],
    ] as const) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, into.frame);
      gl.bindTexture(gl.TEXTURE_2D, picture.texture);
      gl.uniform2f(blur.at("u_step"), x, y);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }

    // The sharp picture gives way to it as it softens.
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.bindTexture(gl.TEXTURE_2D, last.texture);
    gl.enable(gl.BLEND);
    gl.blendColor(0, 0, 0, 1 - soft);
    gl.blendFunc(gl.ONE, gl.CONSTANT_ALPHA);
    gl.useProgram(softened.program);
    gl.uniform1f(softened.at("u_soft"), soft);
    gl.uniform1f(softened.at("u_light"), 1 + (SOFT_LIGHT - 1) * soft);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    warm = true;
  }

  const onLost = (event: Event) => {
    event.preventDefault();
    lost = true;
  };
  const onRestored = () => {
    small = [];
    warm = false;
    parts = build();
    scatterStars();
    lost = false;
  };
  canvas.addEventListener("webglcontextlost", onLost);
  canvas.addEventListener("webglcontextrestored", onRestored);

  return {
    resize(nextWidth, nextHeight, nextDpr) {
      width = nextWidth;
      height = nextHeight;
      dpr = nextDpr;
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
      if (lost) return;
      dropSmall();
      scatterStars();
    },

    begin(dark) {
      if (lost) return;
      gl.viewport(0, 0, canvas.width, canvas.height);
      gl.clearColor(0, 0, 0, dark);
      gl.clearDepth(1);
      gl.clear(gl.COLOR_BUFFER_BIT);
    },

    draw(frame) {
      if (lost) return;
      const { stars, bodies, halos, orbits } = parts;
      const p = frame.projection;
      gl.depthMask(true);
      gl.clear(gl.DEPTH_BUFFER_BIT);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      gl.disable(gl.DEPTH_TEST);
      gl.depthMask(false);

      if (frame.starAlpha > 0) {
        gl.useProgram(stars.program);
        gl.uniform2f(stars.at("u_shift"), frame.starShift[0], frame.starShift[1]);
        gl.uniform1f(stars.at("u_deep"), frame.starsBy === null ? 0 : 1);
        gl.uniform1f(stars.at("u_by"), frame.starsBy ?? 0);
        gl.uniform1f(stars.at("u_time"), frame.time);
        gl.uniform1f(stars.at("u_dpr"), dpr);
        gl.uniform1f(stars.at("u_alpha"), frame.starAlpha);
        gl.bindVertexArray(stars.layout);
        gl.drawArrays(gl.POINTS, 0, starCount);
      }

      if (frame.bodyCount > 0) {
        gl.bindBuffer(gl.ARRAY_BUFFER, bodies.buffer);
        // A fresh store each frame, so the GPU never waits on the last one.
        gl.bufferData(gl.ARRAY_BUFFER, frame.bodies, gl.DYNAMIC_DRAW, 0, frame.bodyCount * BODY_FLOATS);
        gl.bindVertexArray(bodies.layout);

        // The glow first, added to the sky; the spheres then cover it where they are.
        gl.useProgram(halos.program);
        gl.uniform2f(halos.at("u_view"), width, height);
        gl.uniform1f(halos.at("u_dpr"), dpr);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, frame.bodyCount);

        gl.enable(gl.DEPTH_TEST);
        gl.depthFunc(gl.LESS);
        gl.depthMask(true);
        gl.useProgram(bodies.program);
        gl.uniform2f(bodies.at("u_view"), width, height);
        gl.uniform1f(bodies.at("u_dpr"), dpr);
        gl.uniform1f(bodies.at("u_time"), frame.time);
        gl.uniform2f(bodies.at("u_tilt"), frame.projection.sin, frame.projection.cos);
        gl.uniform1f(bodies.at("u_turn"), frame.projection.turn);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, frame.bodyCount);
      }
      gl.enable(gl.DEPTH_TEST);

      if (frame.orbitCount > 0) {
        // Seen through, never hiding anything: the bodies in front cover them.
        gl.depthMask(false);
        gl.useProgram(orbits.program);
        gl.uniform2f(orbits.at("u_view"), width, height);
        gl.uniform1f(orbits.at("u_dpr"), dpr);
        gl.uniform3f(orbits.at("u_camera"), p.cx, p.cz, p.k);
        gl.uniform4f(orbits.at("u_frame"), p.ox, p.oy, p.sin, p.cos);
        gl.uniform2f(orbits.at("u_turn"), Math.cos(p.turn), Math.sin(p.turn));
        gl.uniform1f(orbits.at("u_lens"), p.lens);
        gl.uniform1f(orbits.at("u_depth"), p.depth);
        // Never thinner than a pixel of the canvas: as much fainter instead.
        const orbitWidth = Math.max(ORBIT_WIDTH, 1 / dpr);
        gl.uniform1f(orbits.at("u_width"), orbitWidth);
        gl.uniform1f(orbits.at("u_light"), ORBIT_WIDTH / orbitWidth);
        gl.bindBuffer(gl.ARRAY_BUFFER, orbits.buffer);
        gl.bufferData(gl.ARRAY_BUFFER, frame.orbits, gl.DYNAMIC_DRAW, 0, frame.orbitCount * ORBIT_FLOATS);
        gl.bindVertexArray(orbits.layout);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, (ORBIT_SEGMENTS + 1) * 2, frame.orbitCount);
      }

    },

    finish(soft) {
      if (lost) return;
      // Drawn once unseen as avalon starts, so the first screen that needs it does not wait for it.
      if (soft > 0 || !warm) soften(soft);
      gl.bindVertexArray(null);
    },

    destroy() {
      canvas.removeEventListener("webglcontextlost", onLost);
      canvas.removeEventListener("webglcontextrestored", onRestored);
      if (lost) return;
      dropSmall();
      parts.all.forEach((made) => gl.deleteProgram(made));
      parts.buffers.forEach((made) => gl.deleteBuffer(made));
      parts.layouts.forEach((made) => gl.deleteVertexArray(made));
      gl.getExtension("WEBGL_lose_context")?.loseContext();
    },
  };
}
