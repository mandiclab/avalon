// What is cut into a trophy's block, as one picture: the game's logo in front,
// the story of the trophy in the back, and its number underneath.

import { imageSources } from "../api";
import { say } from "../lang";
import { drawnPart } from "../trim";
import type { Game } from "../types";

/** What the block says. */
export interface Story {
  /** The day the last achievement was unlocked, if it is known. */
  day: string | null;
  achievements: number;
  last: string | null;
  rarest: { name: string; percent: string } | null;
  /** Time played, with its unit. */
  played: string;
  /** Which one it was of all of them, the first is 1. */
  number: number;
}

/** The picture: the front and the back one under the other, then the underside (in units of its detail). */
export const SHEET = { width: 1024, height: 1152, face: 320, under: 512 };
/** The logo is no larger than this on its face. */
const LOGO = { width: 800, height: 232 };
const FONT = "'Montserrat Variable'";

/** `ink`: the colour of its metal, paler. `detail`: 1 to stand on a shelf, 2 to be read from near. */
export async function engrave(game: Game, story: Story, ink: string, detail: number): Promise<OffscreenCanvas> {
  const [logo] = await Promise.all([engravedLogo(game, detail), document.fonts.load(`600 40px ${FONT}`, "№ čć"), document.fonts.load(`300 40px ${FONT}`, "№ 1")]);
  const sheet = new OffscreenCanvas(SHEET.width * detail, SHEET.height * detail);
  const c = sheet.getContext("2d")!;
  c.scale(detail, detail);

  if (logo) {
    const [w, h] = [logo.width / detail, logo.height / detail];
    c.drawImage(logo, (SHEET.width - w) / 2, (SHEET.face - h) / 2, w, h);
    // Of the same metal as the rest of it, but only just.
    c.globalCompositeOperation = "source-atop";
    c.globalAlpha = 0.28;
    c.fillStyle = ink;
    c.fillRect(0, 0, SHEET.width, SHEET.face);
    c.globalCompositeOperation = "source-over";
    c.globalAlpha = 1;
  } else {
    c.fillStyle = ink;
    c.textAlign = "center";
    c.textBaseline = "middle";
    c.font = `600 84px ${FONT}`;
    c.fillText(cut(c, game.title, LOGO.width), SHEET.width / 2, SHEET.face / 2);
    c.textBaseline = "alphabetic";
  }

  c.fillStyle = ink;
  const [LEFT, RIGHT] = [70, 954];
  const line = (text: string, y: number, size: number, weight: number, room = RIGHT - LEFT) => {
    c.font = `${weight} ${size}px ${FONT}`;
    c.textAlign = "left";
    c.fillText(cut(c, text, room), LEFT, SHEET.face + y);
  };
  /** Returns how wide it is, with some room before it. */
  const right = (text: string, y: number, size: number) => {
    c.font = `600 ${size}px ${FONT}`;
    c.textAlign = "right";
    c.fillText(text, RIGHT, SHEET.face + y);
    return c.measureText(text).width + 40;
  };
  const hours = right(story.played, 92, 62);
  line(story.day ?? say.trophies.completed, 92, 62, 600, RIGHT - LEFT - hours);
  line(say.counted.achievements(story.achievements), 160, 38, 500);
  if (story.last) line(say.trophies.last(story.last), 216, 34, 500);
  if (story.rarest) {
    const percent = right(`${story.rarest.percent}%`, 266, 34);
    line(say.trophies.rarest(story.rarest.name), 266, 34, 500, RIGHT - LEFT - percent);
  }

  // The underside: a number, as things that are few have.
  const [middle, top] = [SHEET.under / 2, SHEET.face * 2];
  c.fillStyle = "#e9ebf0";
  c.textAlign = "center";
  c.font = `300 150px ${FONT}`;
  c.fillText(`№ ${story.number}`, middle, top + 276, SHEET.under - 100);
  c.font = `600 44px ${FONT}`;
  c.fillText("avalon", middle, top + 372);
  c.strokeStyle = "rgb(255 255 255 / 0.35)";
  c.lineWidth = 3;
  c.strokeRect(30, top + 30, SHEET.under - 60, SHEET.under - 60);
  return sheet;
}

/** As much of `text` as there is room for. */
function cut(c: OffscreenCanvasRenderingContext2D, text: string, room: number): string {
  if (c.measureText(text).width <= room) return text;
  let shorter = text;
  while (shorter && c.measureText(`${shorter}…`).width > room) shorter = shorter.slice(0, -1);
  return `${shorter.trimEnd()}…`;
}

/** The logo as it would be engraved: no colours, nothing dark, no empty room round it. */
async function engravedLogo(game: Game, detail: number): Promise<OffscreenCanvas | null> {
  for (const source of imageSources(game.artwork.logo)) {
    const drawn = await drawnPart(source);
    if (!drawn) continue;
    const image = new Image();
    // Its pixels are read.
    image.crossOrigin = "anonymous";
    image.src = source;
    try {
      await image.decode();
    } catch {
      continue;
    }
    const scale = Math.min(LOGO.width / drawn.aspect, LOGO.height) * detail;
    const [w, h] = [Math.max(Math.round(scale * drawn.aspect), 1), Math.max(Math.round(scale), 1)];
    const canvas = new OffscreenCanvas(w, h);
    const c = canvas.getContext("2d", { willReadFrequently: true })!;
    c.imageSmoothingQuality = "high";
    const { naturalWidth: whole, naturalHeight: tall } = image;
    c.drawImage(image, drawn.x * whole, drawn.y * tall, drawn.width * whole, drawn.height * tall, 0, 0, w, h);
    const picture = c.getImageData(0, 0, w, h);
    lighten(picture.data);
    c.putImageData(picture, 0, 0);
    return canvas;
  }
  return null;
}

/** Greys, from its darkest to its lightest part; one of a single tone is all light. */
function lighten(d: Uint8ClampedArray): void {
  let [low, high] = [255, 0];
  const light = (i: number) => d[i] * 0.35 + d[i + 1] * 0.5 + d[i + 2] * 0.15;
  for (let i = 0; i < d.length; i += 4) {
    if (d[i + 3] <= 200) continue;
    low = Math.min(low, light(i));
    high = Math.max(high, light(i));
  }
  const flat = high - low < 60;
  for (let i = 0; i < d.length; i += 4) {
    const tone = flat ? 235 : 70 + 185 * Math.min(Math.max((light(i) - low) / (high - low), 0), 1) ** 0.7;
    d[i] = d[i + 1] = d[i + 2] = tone;
    // Shadows and glows round it are not cut in stone.
    if (d[i + 3] <= 120) d[i + 3] *= 0.4;
  }
}
