// Names beside the bodies while exploring, once zoomed in: the biggest first.
// A name only shows where it has room (beside its body, or
// under or over it), so none ever covers another or a large body, and each
// fades in and out softly as room comes and goes. Each name is drawn once into
// its own small picture and then only placed.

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
  alpha: number;
  placed: boolean;
  side: Side;
}

const NAME_VH = 2;
const LINE_VH = 1.7;
/** Between the name and the line under it. */
const LINES_GAP_VH = 0.3;
/** Between a body and its name. */
const BESIDE_VH = 0.8;
/** Clear room around every name. */
const MARGIN_VH = 0.7;
/** Bodies at least this big (CSS px) are never covered by a name. */
const OBSTACLE_PX = 4;
const MAX_TITLE = 34;
const FADE_S = duration.element / 1000;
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
   * Places the names of `labels` and draws them. `visible` (0 to 1) shows or
   * hides them all.
   */
  update(labels: Label[], visible: number, band: Band, discs: Disc[], dt: number): void {
    const margin = MARGIN_VH * (this.height / 100);
    const taken: Box[] = [];
    const obstacles = discs.filter((disc) => disc.r >= OBSTACLE_PX);

    for (const entry of this.shown.values()) entry.placed = false;
    if (visible > 0) {
      // The sun and the planets first. Then names already showing keep their place, so they do not flicker.
      const order = [...labels].sort(
        (a, b) =>
          Number(b.main) - Number(a.main) ||
          Number(this.shown.has(b.id)) - Number(this.shown.has(a.id)) ||
          b.priority - a.priority,
      );
      for (const label of order) {
        const entry = this.shown.get(label.id);
        const sides = entry ? [entry.side, ...SIDES.filter((side) => side !== entry.side)] : SIDES;
        const side = sides.find((side) => {
          const box = this.boxOf(label, side);
          if (box.top < band.top || box.bottom > band.bottom || box.left < margin || box.right > this.width - margin) return false;
          const padded = { left: box.left - margin, right: box.right + margin, top: box.top - margin, bottom: box.bottom + margin };
          if (taken.some((other) => overlaps(padded, other))) return false;
          if (obstacles.some((disc) => covers(box, disc, label))) return false;
          taken.push(padded);
          return true;
        });
        if (side) this.shown.set(label.id, { label, alpha: entry?.alpha ?? 0, placed: true, side });
        // Not placed: a name still showing follows its body while it fades.
        else if (entry) entry.label = label;
      }
    }

    const step = dt / FADE_S;
    for (const [id, entry] of this.shown) {
      const target = entry.placed ? visible : 0;
      entry.alpha = entry.alpha < target ? Math.min(target, entry.alpha + step) : Math.max(target, entry.alpha - step);
      if (entry.alpha <= 0 && !entry.placed) this.shown.delete(id);
    }

    if (this.shown.size === 0 && !this.painted) return;
    const context = this.context;
    const pad = this.pad();
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.clearRect(0, 0, this.canvas.width, this.canvas.height);
    for (const entry of this.shown.values()) {
      if (entry.alpha <= 0) continue;
      const box = this.boxOf(entry.label, entry.side);
      context.globalAlpha = entry.alpha;
      context.drawImage(
        this.picture(entry.label, entry.side),
        Math.round((box.left - pad) * this.dpr),
        Math.round((box.top - pad) * this.dpr),
      );
    }
    context.globalAlpha = 1;
    if (this.painted !== this.shown.size > 0) this.paint(this.shown.size > 0);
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
    const key = `${label.id}:${label.line}`;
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
    const align: CanvasTextAlign = side.startsWith("right") ? "left" : side.startsWith("left") ? "right" : "center";
    const key = `${label.id}:${align}:${label.line}`;
    let picture = this.pictures.get(key);
    if (picture) return picture;

    const vh = this.height / 100;
    const scale = this.dpr;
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
