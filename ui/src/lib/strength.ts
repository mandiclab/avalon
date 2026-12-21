// Which graphics suits this computer, found out once, on avalon's first start:
// the graphics card draws a few pictures as large as the screen while the name
// is on it. A card that takes too long over them could not draw avalon sixty
// times a second.

import type { Graphics } from "./pace";

/** One round of the trial (ms) that is still quick enough. An RX 6600 takes 5 on a 1080p screen, so a GT 1030 should take about 35. */
const ENOUGH_MS = 50;
/** The card wakes up over the first rounds: they go on for this long, and the best one counts. */
const TRIAL_MS = 260;
const PICTURES = 24;
/** So long for one round, and there is no need for another. */
const HOPELESS_MS = 400;
/** With fewer threads than this there is no room for sixty either. */
const THREADS = 3;

export async function suited(): Promise<Graphics> {
  if (navigator.hardwareConcurrency < THREADS) return "low";
  const took = await trial();
  return took !== null && took <= ENOUGH_MS ? "high" : "low";
}

/** The best round (ms); null where nothing can be drawn. */
async function trial(): Promise<number | null> {
  const canvas = document.createElement("canvas");
  const gl = canvas.getContext("webgl2", { antialias: false, depth: false, alpha: false });
  if (!gl) return null;
  const width = Math.round(innerWidth * devicePixelRatio);
  const height = Math.round(innerHeight * devicePixelRatio);
  const program = gl.createProgram()!;
  for (const [type, source] of [
    [gl.VERTEX_SHADER, "void main() { gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4.0 - 1.0, 0.0, 1.0); }"],
    [
      gl.FRAGMENT_SHADER,
      `precision highp float;
       uniform float n;
       out vec4 color;
       void main() {
         vec2 p = gl_FragCoord.xy;
         float a = n;
         for (int i = 0; i < 12; i++) a = fract(sin(a + dot(p, vec2(12.9898, 78.233))) * 43.7585);
         color = vec4(vec3(a) * 0.5, 0.5);
       }`,
    ],
  ] as const) {
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, `#version 300 es\n${source}`);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  const buffer = gl.createFramebuffer();
  const surface = gl.createRenderbuffer();
  gl.bindRenderbuffer(gl.RENDERBUFFER, surface);
  gl.renderbufferStorage(gl.RENDERBUFFER, gl.RGBA8, width, height);
  gl.bindFramebuffer(gl.FRAMEBUFFER, buffer);
  gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, surface);
  gl.viewport(0, 0, width, height);
  gl.useProgram(program);
  gl.enable(gl.BLEND);
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  const n = gl.getUniformLocation(program, "n");
  const pixel = new Uint8Array(4);
  let best = Infinity;
  const began = performance.now();
  // Asking for a pixel waits for all that was drawn; the first round is the shader's.
  for (let round = 0; performance.now() - began < TRIAL_MS || round < 3; round++) {
    const from = performance.now();
    for (let i = 0; i < PICTURES; i++) {
      gl.uniform1f(n, i);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
    const took = performance.now() - from;
    if (round > 0) best = Math.min(best, took);
    if (took > HOPELESS_MS && round > 0) break;
    // The name on the screen goes on coming in.
    await new Promise((next) => setTimeout(next));
  }
  const drawn = gl.getError() === gl.NO_ERROR;
  gl.getExtension("WEBGL_lose_context")?.loseContext();
  return drawn ? best : null;
}
