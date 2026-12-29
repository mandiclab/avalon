// Ridges: every line is one moment of the song, the deep notes in its middle
// and the high ones out to the sides. It is born at the screen's edge and goes
// off into the distance, one behind another, like a land the song has made.

import { BANDS } from "./ear";
import { GRAIN, HEAD, program, rgb, SCREEN, table, type Picture } from "./gl";

const ROWS = 64;
const POINTS = 449;
/** Moments a second. */
const PACE = 9;

const LAND = `${HEAD}
uniform sampler2D past;
uniform float newest, along, thick, turn;
uniform vec2 size;
uniform int body, age;
out float far, side, high, under;
float tall(int row, float s) {
  float x = clamp(s, 0., 1.) * ${POINTS - 1}.; int i = int(x);
  return mix(texelFetch(past, ivec2(i, row), 0).r, texelFetch(past, ivec2(min(i + 1, ${POINTS - 1}), row), 0).r, fract(x));
}
vec2 place(float s, float z, float y) {
  float d = 1. + z * .115;
  return vec2(((s - .5) * 5.2 + turn * (d - 1.) * .5) / d, -1.42 + 1.95 * (1. - 1. / d) + y * 1.5 / d);
}
void main() {
  float z = float(age) + along; int row = int(mod(newest - float(age) + ${ROWS}., ${ROWS}.));
  float s = float(gl_VertexID / 2) / ${POINTS - 1}., up = float(gl_VertexID & 1), y = tall(row, s);
  vec2 p = place(s, z, y);
  far = z / ${ROWS}.; high = y; side = 0.; under = up;
  if (body == 1) p.y -= up * (y * 1.5 + .5) / (1. + z * .115);
  else {
    float e = 1. / ${POINTS - 1}.;
    vec2 n = normalize(((place(s + e, z, tall(row, s + e)) - place(s - e, z, tall(row, s - e))) * size).yx * vec2(-1., 1.));
    side = up * 2. - 1.;
    under = thick * mix(1.5, .8, min(1., far * 2.)) + 1.;
    p += n * side * under / size;
  }
  gl_Position = vec4(p, far * 1.9 - .95 - (body == 1 ? 0. : .008), 1.);
}`;

const LOOK = `${HEAD}${GRAIN}
in float far, side, high, under;
out vec4 color;
uniform vec3 light;
uniform float share;
uniform int body;
void main() {
  if (body == 1) {
    // The land hides what is behind it, and the sky shows through it, darker the nearer it is.
    vec3 c = light * .62 * smoothstep(.02, .5, high) * pow(1. - under, 2.) * (1. - far);
    color = vec4(c + grain(gl_FragCoord.xy), mix(.72, 0., smoothstep(0., .9, far))) * share;
  } else {
    vec3 c = mix(mix(light, vec3(1.), .25), vec3(1.), smoothstep(.05, .5, high) * (1. - far));
    float a = clamp((1. - abs(side)) * under, 0., 1.) * smoothstep(1., .5, far) * mix(.35, 1., smoothstep(0., .3, high)) * mix(1., .5, far);
    color = vec4(c * a, a) * share;
  }
}`;

const NIGHT = `${HEAD} out vec4 color; uniform float dark; void main() { color = vec4(0., 0., 0., dark); }`;

export function ridges(gl: WebGL2RenderingContext): Picture {
  const land = program(gl, LAND, LOOK);
  const night = program(gl, SCREEN, NIGHT);
  const past = table(gl, POINTS, ROWS);
  const line = new Float32Array(POINTS);
  const soft = new Float32Array(BANDS);
  let [newest, along, born] = [0, 0, 1];

  return {
    draw({ width, height, time, dt, ear, theme, share }) {
      along += dt * PACE;
      while (along >= 1) {
        along -= 1;
        newest = (newest + 1) % ROWS;
        born = Math.min(born + 1, ROWS);
      }
      form(ear.bands, soft, line);
      past.put(newest, line);

      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      night.use();
      night.set("dark", 0.4 * share);
      gl.drawArrays(gl.TRIANGLES, 0, 3);

      past.use();
      land.use();
      land.whole("past", 1);
      land.set("newest", newest);
      land.set("along", along);
      land.set("size", width, height);
      land.set("thick", (1.25 * height) / 1080);
      land.set("turn", 0.25 * Math.sin(time * 0.09));
      land.set("light", ...rgb(theme.tile[0]));
      land.set("share", share);
      // The land first, the nearest of it before all, so nothing is painted that a nearer one hides; then the lines.
      gl.enable(gl.DEPTH_TEST);
      gl.depthFunc(gl.LEQUAL);
      gl.clear(gl.DEPTH_BUFFER_BIT);
      const strip = (age: number) => {
        land.whole("age", age);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, POINTS * 2);
      };
      land.whole("body", 1);
      for (let age = 0; age < born; age++) strip(age);
      gl.depthMask(false);
      land.whole("body", 0);
      for (let age = born - 1; age >= 0; age--) strip(age);
      gl.depthMask(true);
      gl.disable(gl.DEPTH_TEST);
    },
  };
}

/** The line of this moment: its neighbours softened into slopes, high in the middle and calm at the sides. */
function form(bands: Float32Array, soft: Float32Array, line: Float32Array): void {
  let deep = 0;
  for (let i = 0; i < BANDS; i++) {
    let [sum, all] = [0, 0];
    for (let k = -5; k <= 5; k++) {
      const weight = Math.exp((-k * k) / 7);
      sum += (bands[Math.abs(i + k)] ?? 0) * weight;
      all += weight;
    }
    soft[i] = sum / all;
    if (i < BANDS * 0.2) deep = Math.max(deep, soft[i]);
  }
  for (let i = 0; i < POINTS; i++) {
    const s = Math.abs(i / (POINTS - 1) - 0.5) * 2;
    const at = Math.min(1, s / 0.8) ** 1.15 * (BANDS - 6) + 4 * Math.exp(-s * 30);
    const k = Math.floor(at);
    const middle = Math.exp(-((s / 0.13) ** 2));
    const height = soft[k] + (soft[k + 1] - soft[k]) * (at - k);
    const calm = 1 - Math.min(1, Math.max(0, (s - 0.75) / 0.25)) ** 2;
    line[i] = (height * (1 - middle * 0.85) + deep * middle) * (0.1 + 0.95 * Math.exp(-((s / 0.33) ** 2))) * calm;
  }
}
