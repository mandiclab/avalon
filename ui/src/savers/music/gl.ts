// The few things both pictures of the music need from WebGL2. What they draw is
// laid over avalon's own sky: colour is light added to it, opacity takes from it.

import type { Theme } from "../../lib/themes";
import type { Ear } from "./ear";

export interface Moment {
  /** In the screen's own pixels. */
  width: number;
  height: number;
  /** Seconds since it began, and since the last time. */
  time: number;
  dt: number;
  ear: Ear;
  theme: Theme;
  /** How far this picture has come in (0 to 1). */
  share: number;
  /** It is on its way out. */
  going: boolean;
}

export interface Picture {
  draw(moment: Moment): void;
}

/** One triangle over the whole screen. */
export const SCREEN = `#version 300 es
void main() { vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(p * 2. - 1., 0., 1.); }`;
export const HEAD = `#version 300 es
precision highp float; precision highp int; precision highp sampler2D;
`;
/** Less than one step of colour, so soft light never shows bands. */
export const GRAIN = `
float grain(vec2 p) { return (fract(52.9829189 * fract(dot(p, vec2(.06711056, .00583715)))) - .5) / 255.; }`;

export function program(gl: WebGL2RenderingContext, vertex: string, fragment: string) {
  const made = gl.createProgram();
  for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(made, shader);
  }
  gl.linkProgram(made);
  if (!gl.getProgramParameter(made, gl.LINK_STATUS)) throw new Error(gl.getAttachedShaders(made)!.map((shader) => gl.getShaderInfoLog(shader)).join("\n"));
  const places = new Map<string, WebGLUniformLocation | null>();
  const at = (name: string) => {
    if (!places.has(name)) places.set(name, gl.getUniformLocation(made, name));
    return places.get(name)!;
  };
  return {
    use: () => gl.useProgram(made),
    whole: (name: string, value: number) => gl.uniform1i(at(name), value),
    set: (name: string, ...v: number[]) => {
      if (v.length === 1) gl.uniform1f(at(name), v[0]);
      else if (v.length === 2) gl.uniform2f(at(name), v[0], v[1]);
      else if (v.length === 3) gl.uniform3f(at(name), v[0], v[1], v[2]);
      else gl.uniform4fv(at(name), v);
    },
  };
}

/** Numbers for a shader to read, one row of them or more. */
export function table(gl: WebGL2RenderingContext, width: number, height = 1) {
  const made = texture(gl, gl.R32F, width, height, gl.NEAREST);
  return {
    put(row: number, values: Float32Array) {
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, made);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, row, width, 1, gl.RED, gl.FLOAT, values);
    },
    /** Texture unit 1 is for tables. */
    use() {
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, made);
    },
  };
}

export function texture(gl: WebGL2RenderingContext, format: number, width: number, height: number, filter: number): WebGLTexture {
  const made = gl.createTexture();
  gl.activeTexture(gl.TEXTURE0);
  gl.bindTexture(gl.TEXTURE_2D, made);
  gl.texStorage2D(gl.TEXTURE_2D, 1, format, width, height);
  for (const name of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, name, filter);
  for (const name of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, name, gl.CLAMP_TO_EDGE);
  return made;
}

export const rgb = (hex: string): number[] => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
/** The theme's three lights, as colours. */
export const lights = (theme: Theme): number[] => theme.lights.flatMap((light) => [...light.split("/")[0].trim().split(" ").map((v) => Number(v) / 255), 1]);
