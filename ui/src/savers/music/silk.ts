// Silk: the wave of the sound is a line that leaves light behind it, and the
// sound itself carries that light off and folds it. Two draws of the whole
// screen: the light as it was, moved on a little with the line added, and then
// that over the sky.

import { WAVE } from "./ear";
import { GRAIN, HEAD, lights, program, SCREEN, table, texture, type Picture } from "./gl";

const FLOW = `${HEAD}
out vec4 color;
uniform sampler2D before, wave;
uniform vec2 size;
uniform float dt, time, bass, mid, beat, reach, ink, unit;
uniform vec4 lights[3];
float at(float x) {
  float p = clamp(x, 0., 1.) * ${WAVE - 1}.; int i = int(p);
  return mix(texelFetch(wave, ivec2(i, 0), 0).r, texelFetch(wave, ivec2(min(i + 1, ${WAVE - 1}), 0), 0).r, fract(p));
}
float line(float x) {
  return at(x * .94 + .03) * .19 * (.35 + .65 * smoothstep(0., .3, x) * smoothstep(1., .7, x)) + .05 * sin(x * 3.1 + time * .31) + .025 * sin(x * 7.3 - time * .23);
}
void main() {
  vec2 uv = gl_FragCoord.xy / size;
  float wide = size.x / size.y;
  vec2 q = (uv - .5) * vec2(wide, 1.);
  float way = tanh(q.y * 9.);
  // Away from the middle with the bass, and in slow folds with the melody.
  vec2 v = vec2(0., way * (.03 + .225 * bass + .25 * beat));
  v += (.03 + .12 * mid) * vec2(sin(q.y * 7. + time * .43) + .6 * sin(q.y * 13. - time * .31 + q.x * 3.), .8 * sin(q.x * 5.3 + time * .37 + way) + .5 * sin(q.x * 11. - time * .53 + q.y * 5.));
  vec3 c = texture(before, uv - v * dt / vec2(wide, 1.)).rgb * exp(-dt / mix(.75, 1.5, mid));
  float e = 2. / size.x;
  float slope = (line(uv.x + e) - line(uv.x - e)) / (2. * e) / wide;
  float d = abs(uv.y - .5 - line(uv.x)) * size.y / sqrt(1. + slope * slope) / unit;
  float k = fract(uv.x * .6 + time * .021) * 3.; int i = int(k);
  vec3 tint = mix(lights[i % 3].rgb, lights[(i + 1) % 3].rgb, smoothstep(0., 1., fract(k)));
  // It is drawn out from the middle to both sides.
  float there = 1. - smoothstep(reach * .62 - .12, reach * .62, abs(uv.x - .5));
  float ends = .25 + .75 * smoothstep(0., .2, uv.x) * smoothstep(1., .8, uv.x);
  c += tint * exp(-d * d / 7.) * there * ink * ends * dt * (3.5 + 26. * (bass * .5 + mid));
  color = vec4(c, 1.);
}`;

const SHOW = `${HEAD}${GRAIN}
out vec4 color;
uniform sampler2D now;
uniform vec2 size;
uniform float dark, seen;
void main() {
  vec3 s = texture(now, gl_FragCoord.xy / size).rgb;
  float b = max(s.r, max(s.g, s.b)), white = smoothstep(.55, 2.2, b) * .85;
  vec3 c = mix(s * 1.25 / (1. + .55 * b), vec3(1.), white);
  white *= seen;
  color = vec4(c * seen + grain(gl_FragCoord.xy), 1. - (1. - dark) * (1. - white));
}`;

export function silk(gl: WebGL2RenderingContext): Picture {
  gl.getExtension("EXT_color_buffer_float");
  const flow = program(gl, SCREEN, FLOW);
  const show = program(gl, SCREEN, SHOW);
  const wave = table(gl, WAVE);
  let sheets: { light: WebGLTexture; into: WebGLFramebuffer }[] = [];
  let [w, h] = [0, 0];

  return {
    draw({ width, height, time, dt, ear, theme, share, going }) {
      if (w !== width || h !== height) {
        for (const { light, into } of sheets) {
          gl.deleteTexture(light);
          gl.deleteFramebuffer(into);
        }
        [w, h] = [width, height];
        sheets = [0, 1].map(() => {
          const light = texture(gl, gl.RGBA16F, w, h, gl.LINEAR);
          const into = gl.createFramebuffer();
          gl.bindFramebuffer(gl.FRAMEBUFFER, into);
          gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, light, 0);
          return { light, into };
        });
      }
      const [old, fresh] = sheets;
      sheets = [fresh, old];
      wave.put(0, ear.wave);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, old.light);
      gl.bindFramebuffer(gl.FRAMEBUFFER, fresh.into);
      flow.use();
      flow.whole("before", 0);
      flow.whole("wave", 1);
      flow.set("size", w, h);
      flow.set("dt", dt);
      flow.set("time", time);
      flow.set("bass", ear.bass);
      flow.set("mid", ear.mid);
      flow.set("beat", ear.beat);
      // Coming, it is drawn out to the sides; going, no more light is added and what there is fades where it is.
      flow.set("reach", going ? 1 : share);
      flow.set("ink", going ? share * share : 1);
      flow.set("unit", h / 1080);
      flow.set("lights", ...lights(theme));
      gl.disable(gl.BLEND);
      gl.drawArrays(gl.TRIANGLES, 0, 3);

      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, fresh.light);
      show.use();
      show.whole("now", 0);
      show.set("size", w, h);
      show.set("dark", 0.42 * share);
      show.set("seen", going ? share : 1);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    },
  };
}
