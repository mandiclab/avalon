// Names beside the bodies while exploring, once zoomed in: the biggest first.
// A name comes where it has room (beside its body, or under or over it), so none
// ever covers another or a large body, and stays on that side of it, moving with
// it, for as long as it is seen. When its place is taken it goes, and comes back
// where there is room; it never hops over. Coming and going it always fades the
// whole way. Each name is drawn once into its own small picture and then only placed.

import { duration } from "../../lib/motion";

export interface Label {
  id: string;
  title: string;
  line: string;
  /** The body: centre and radius (CSS px). */
  x: number;
  y: number;
  r: number;
  /** Names of bigger bodies are placed first. */
  priority: number;
  /** The sun or a planet: named before any moon is. */
  main: boolean;
}

/** A body a name should not cover. */
export interface Disc {
  x: number;
  y: number;
  r: number;
}

/** The band of the screen names may use (CSS px from the top). */
export interface Band {
  top: number;
  bottom: number;
}

/** Where a name sits around its body. */
type Side = "right" | "left" | "below" | "above" | "right below" | "right above" | "left below" | "left above";
/** Tried in this order: beside first (it reads best), then under, then over, then at its corners. */
const SIDES: Side[] = ["right", "left", "below", "above", "right below", "right above", "left below", "left above"];
/** Where a body's edge is at its corners, of its radius. */
const CORNER = Math.SQRT1_2;

interface Box {
  left: number;
  right: number;
  top: number;
  bottom: number;
}

interface Shown {
  label: Label;
  /** How far it has come up, 0 to 1. */
  alpha: number;
  /** It is on its way out, and out it goes. */
  going: boolean;
  side: Side;
}

const NAME_VH = 2;
const LINE_VH = 1.7;
/** Between the name and the line under it. */
const LINES_GAP_VH = 0.3;
/** Between a body and its name. */
const BESIDE_VH = 0.8;
/** Clear room around a name as it comes. Once there it only goes when something truly touches it. */
const MARGIN_VH = 0.7;
/** No name comes over a body at least this big (CSS px)... */
const OBSTACLE_PX = 4;
/** ...and one that is there goes when one with at least this radius gets under it. A small moon only passes. */
const LARGE_VH = 1.5;
const MAX_TITLE = 34;
/** Coming, and going, which is quicker (s). */
const COME_S = duration.element / 1000;
const GO_S = duration.micro / 1000;
/** Drawing a name takes a moment, so no more than this many come in one frame. */
const NEW_AT_ONCE = 2;
/** Pictures are this much finer than the screen: placed between its pixels, as they glide, they stay as sharp. */
const FINER = 2;
/** The bottom right corner, where it says how to go back, is no place for names (from the right and the bottom). */
const CORNER_VH = { width: 22, height: 10 };
const FONT = '"Montserrat Variable", sans-serif';

export class Labels {
  private readonly context: CanvasRenderingContext2D;
  private width = 1;
  private height = 1;
  private dpr = 1;
  private readonly shown = new Map<string, Shown>();
  private readonly pictures = new Map<string, HTMLCanvasElement>();
  /** Width of each name (the wider of its two lines), CSS px. */
  private readonly widths = new Map<string, number>();
  private painted = false;

  constructor(private readonly canvas: HTMLCanvasElement) {
    this.context = canvas.getContext("2d")!;
    this.paint(false);
  }

  /** Any name is on screen, or fading. */
  get showing(): boolean {
    return this.painted;
  }

  /** Something is on the canvas or nothing is: empty it is not drawn at all, as it is as large as the screen. */
  private paint(painted: boolean) {
    this.painted = painted;
    this.canvas.style.visibility = painted ? "" : "hidden";
  }

  resize(width: number, height: number, dpr: number): void {
    this.width = width;
    this.height = height;
    this.dpr = dpr;
    this.canvas.width = Math.round(width * dpr);
    this.canvas.height = Math.round(height * dpr);
    this.pictures.clear();
    this.widths.clear();
    // At its new size it is empty.
    this.paint(false);
  }

  /**
   * Places the names of `labels` (the bodies on screen) and draws them. `on`:
   * they are to be seen; otherwise those that are there go. `moving`: the
   * view is, and a name slides out over the edge of the screen with its body;
   * at rest none is left cut off there.
   */
  update(labels: Label[], on: boolean, moving: boolean, band: Band, discs: Disc[], dt: number): void {
    const vh = this.height / 100;
    const margin = MARGIN_VH * vh;
    const { shown } = this;
    const first = (a: Label, b: Label) => Number(b.main) - Number(a.main) || b.priority - a.priority;

    // Those there move with their bodies, also on their way out. One whose body has left the screen is out of it too.
    const now = new Map(labels.map((label) => [label.id, label]));
    for (const [id, entry] of shown) {
      const label = now.get(id);
      if (label) entry.label = label;
      else this.drop(id);
    }

    const corner = { left: this.width - CORNER_VH.width * vh, right: this.width, top: this.height - CORNER_VH.height * vh, bottom: this.height };
    const taken: Box[] = [corner];
    const large = discs.filter((disc) => disc.r >= LARGE_VH * vh);
    for (const entry of [...shown.values()].sort((a, b) => Number(a.going) - Number(b.going) || first(a.label, b.label))) {
      const box = this.boxOf(entry.label, entry.side);
      entry.going ||=
        !on ||
        !(moving ? this.seen(box) : this.within(box, band, 0)) ||
        taken.some((other) => overlaps(box, other)) ||
        large.some((disc) => covers(box, disc, entry.label));
      // Until it is gone nothing else comes there.
      taken.push(box);
    }

    if (on) {
      const obstacles = discs.filter((disc) => disc.r >= OBSTACLE_PX);
      let room = NEW_AT_ONCE;
      for (const label of labels.filter(({ id }) => !shown.has(id)).sort(first)) {
        for (const side of SIDES) {
          const box = this.boxOf(label, side);
          const padded = { left: box.left - margin, right: box.right + margin, top: box.top - margin, bottom: box.bottom + margin };
          if (!this.within(box, band, margin) || taken.some((other) => overlaps(padded, other)) || obstacles.some((disc) => covers(box, disc, label))) continue;
          taken.push(padded);
          shown.set(label.id, { label, alpha: 0, going: false, side });
          room--;
          break;
        }
        if (room === 0) break;
      }
    }

    for (const [id, entry] of shown) {
      entry.alpha = entry.going ? entry.alpha - dt / GO_S : Math.min(entry.alpha + dt / COME_S, 1);
      if (entry.alpha <= 0) this.drop(id);
    }

    if (shown.size === 0 && !this.painted) return;
    const context = this.context;
    const pad = this.pad();
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.clearRect(0, 0, this.canvas.width, this.canvas.height);
    context.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
    for (const { label, alpha, side } of shown.values()) {
      const box = this.boxOf(label, side);
      const picture = this.picture(label, side);
      context.globalAlpha = alpha * alpha * (3 - 2 * alpha);
      // Between the pixels too: whole ones would have it step along beside a body that glides.
      context.drawImage(picture, box.left - pad, box.top - pad, picture.width / (this.dpr * FINER), picture.height / (this.dpr * FINER));
    }
    context.globalAlpha = 1;
    if (this.painted !== shown.size > 0) this.paint(shown.size > 0);
  }

  /** It is gone, and its pictures with it. */
  private drop(id: string) {
    const entry = this.shown.get(id);
    if (!entry) return;
    this.shown.delete(id);
    this.pictures.delete(pictureKey(entry.label, entry.side));
  }

  private seen(box: Box): boolean {
    return box.right > 0 && box.left < this.width && box.bottom > 0 && box.top < this.height;
  }

  /** In the band, and `margin` from the sides of the screen. */
  private within(box: Box, band: Band, margin: number): boolean {
    return box.top >= band.top && box.bottom <= band.bottom && box.left >= margin && box.right <= this.width - margin;
  }

  /** Where the name of `label` would be on `side` of its body. */
  private boxOf(label: Label, side: Side): Box {
    const vh = this.height / 100;
    const width = this.measure(label);
    const height = this.lineHeight(NAME_VH) + LINES_GAP_VH * vh + this.lineHeight(LINE_VH);
    const corner = side.includes(" ");
    const away = label.r * (corner ? CORNER : 1) + (corner ? 0.5 : 1) * BESIDE_VH * vh;
    const left = side.startsWith("right") ? label.x + away : side.startsWith("left") ? label.x - away - width : label.x - width / 2;
    const top = side.endsWith("below") ? label.y + away : side.endsWith("above") ? label.y - away - height : label.y - height / 2;
    return { left, right: left + width, top, bottom: top + height };
  }

  private lineHeight(vh: number): number {
    return Math.round(vh * (this.height / 100) * 1.2);
  }

  /** Room around the text in its picture, for the shadow. */
  private pad(): number {
    return Math.ceil((this.height / 100) * 1.2);
  }

  private fonts() {
    const vh = this.height / 100;
    return { name: `600 ${NAME_VH * vh}px ${FONT}`, line: `500 ${LINE_VH * vh}px ${FONT}` };
  }

  private measure(label: Label): number {
    const key = `${label.id}:${label.title}:${label.line}`;
    let width = this.widths.get(key);
    if (width === undefined) {
      const fonts = this.fonts();
      this.context.font = fonts.name;
      const name = this.context.measureText(shorten(label.title)).width;
      this.context.font = fonts.line;
      width = Math.ceil(Math.max(name, this.context.measureText(label.line).width));
      this.widths.set(key, width);
    }
    return width;
  }

  /** The name and its line, drawn once, aligned toward the body. */
  private picture(label: Label, side: Side): HTMLCanvasElement {
    const align = alignOf(side);
    const key = pictureKey(label, side);
    let picture = this.pictures.get(key);
    if (picture) return picture;

    const vh = this.height / 100;
    const scale = this.dpr * FINER;
    const pad = this.pad();
    const fonts = this.fonts();
    const width = this.measure(label);

    picture = document.createElement("canvas");
    picture.width = Math.ceil((width + pad * 2) * scale);
    picture.height = Math.ceil((this.lineHeight(NAME_VH) + LINES_GAP_VH * vh + this.lineHeight(LINE_VH) + pad * 2) * scale);
    const context = picture.getContext("2d")!;
    context.scale(scale, scale);
    context.textBaseline = "top";
    context.textAlign = align;
    // The same soft shadow as every text on the theme.
    context.shadowColor = "rgb(0 0 0 / 0.6)";
    context.shadowBlur = vh * scale;
    context.shadowOffsetY = 0.2 * vh * scale;
    const x = align === "left" ? pad : align === "right" ? pad + width : pad + width / 2;
    context.font = fonts.name;
    context.fillStyle = "#f4f4f5";
    context.fillText(shorten(label.title), x, pad);
    context.font = fonts.line;
    context.fillStyle = "rgb(244 244 245 / 0.6)";
    context.fillText(label.line, x, pad + this.lineHeight(NAME_VH) + LINES_GAP_VH * vh);
    this.pictures.set(key, picture);
    return picture;
  }
}

/** The text is aligned toward its body. */
function alignOf(side: Side): CanvasTextAlign {
  return side.startsWith("right") ? "left" : side.startsWith("left") ? "right" : "center";
}

const pictureKey = (label: Label, side: Side) => `${label.id}:${alignOf(side)}:${label.title}:${label.line}`;

/** Very long names end in an ellipsis. */
function shorten(title: string): string {
  return title.length > MAX_TITLE ? `${title.slice(0, MAX_TITLE - 1).trimEnd()}…` : title;
}

function overlaps(a: Box, b: Box): boolean {
  return a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
}

/** Whether `box` covers `disc` (other than the label's own body). */
function covers(box: Box, disc: Disc, own: Label): boolean {
  if (disc.x === own.x && disc.y === own.y) return false;
  const nearestX = Math.max(box.left, Math.min(disc.x, box.right));
  const nearestY = Math.max(box.top, Math.min(disc.y, box.bottom));
  return (nearestX - disc.x) ** 2 + (nearestY - disc.y) ** 2 < disc.r ** 2;
}
