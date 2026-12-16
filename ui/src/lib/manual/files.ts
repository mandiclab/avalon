// A manual's files, read and drawn a side at a time. PDFs are read by pdf.js,
// which works and draws in threads of its own, so leafing never waits for it.

import { getDocument, GlobalWorkerOptions, type PDFDocumentProxy } from "pdfjs-dist/legacy/build/pdf.mjs";
import rendererSrc from "pdfjs-dist/legacy/build/pdf.renderer.min.mjs?url";
import workerSrc from "pdfjs-dist/legacy/build/pdf.worker.min.mjs?url";
import { fold, type Face, type Size } from "./fold";

GlobalWorkerOptions.workerSrc = workerSrc;
GlobalWorkerOptions.rendererSrc = rendererSrc;

// What some PDFs need and do not carry: standard fonts, character maps of Asian
// languages, decoders of scans. Each is loaded only when one asks for it.
const extras = import.meta.glob<string>(
  ["./wasm/*.wasm", "./standard_fonts/*.{pfb,ttf}", "./cmaps/*.bcmap"],
  { base: "../../../../node_modules/pdfjs-dist/", query: "?url&no-inline", import: "default" },
);

class Extras {
  async fetch({ filename }: { kind: string; filename: string }): Promise<Uint8Array> {
    const path = Object.keys(extras).find((path) => path.endsWith(`/${filename}`));
    if (!path) throw new Error(`${filename} is not part of avalon`);
    return new Uint8Array(await read(await extras[path]()));
  }
}

async function read(url: string): Promise<ArrayBuffer> {
  const answer = await fetch(url);
  if (!answer.ok) throw new Error(`could not read ${url}`);
  return answer.arrayBuffer();
}

/** The pages of a file, or the pictures that are the pages. */
interface Source {
  sizes: Size[];
  /** Draws a whole page `height` px high. */
  draw(page: number, height: number): Promise<CanvasImageSource & Size>;
  close(): void;
}

async function openPdf(url: string): Promise<Source> {
  const task = getDocument({ data: await read(url), BinaryDataFactory: Extras, useWorkerFetch: false, verbosity: 0 });
  const pdf: PDFDocumentProxy = await task.promise;
  const pages = await Promise.all(Array.from({ length: pdf.numPages }, (_, i) => pdf.getPage(i + 1)));
  return {
    sizes: pages.map((page) => page.getViewport({ scale: 1 })),
    async draw(index, height) {
      const page = pages[index];
      const viewport = page.getViewport({ scale: height / page.getViewport({ scale: 1 }).height });
      const canvas = document.createElement("canvas");
      canvas.width = Math.round(viewport.width);
      canvas.height = height;
      await page.render({ canvas, viewport }).promise;
      page.cleanup();
      return canvas;
    },
    close: () => void task.destroy(),
  };
}

async function openPictures(urls: string[]): Promise<Source> {
  const files = await Promise.all(urls.map(async (url) => new Blob([await read(url)])));
  const sizes: Size[] = [];
  for (const file of files) {
    const picture = await createImageBitmap(file);
    sizes.push({ width: picture.width, height: picture.height });
    picture.close();
  }
  return {
    sizes,
    draw: (page, height) => createImageBitmap(files[page], { resizeHeight: height, resizeQuality: "high" }),
    close() {},
  };
}

export interface Manual {
  faces: Face[];
  /** Width of a side to its height. */
  ratio: number;
  /** Draws a side to fill `width` x `height` px. */
  draw(face: Exclude<Face, null>, width: number, height: number): Promise<ImageBitmap>;
  close(): void;
}

/** Enough to see whether there is anything on a page. */
const GLANCE = 240;

/** Opens the files at `urls` (one PDF, or pictures); `cover` is the game's own, for a manual whose cover is empty. */
export async function openManual(urls: string[], cover: string | null): Promise<Manual> {
  const source = /\.pdf$/i.test(urls[0]) ? await openPdf(urls[0]) : await openPictures(urls);
  const { sizes } = source;
  const first = await source.draw(0, GLANCE);
  const faces = fold(sizes, { left: isEmpty(first, 0), right: isEmpty(first, 0.5) });
  const ratios = faces
    .flatMap((face) => (face && face !== "cover" ? [sideSize(sizes[face.page], face.part)] : []))
    .map(({ width, height }) => width / height)
    .sort((a, b) => a - b);
  const ratio = ratios[ratios.length >> 1];

  // Facing pages are two halves of one: it is drawn once for both.
  let last: { key: string; picture: ReturnType<Source["draw"]> } | null = null;
  const drawn = (page: number, height: number) => {
    const key = `${page} ${height}`;
    if (last?.key !== key) last = { key, picture: source.draw(page, height) };
    return last.picture;
  };

  return {
    faces,
    ratio,
    async draw(face, width, height) {
      const canvas = new OffscreenCanvas(width, height);
      const ctx = canvas.getContext("2d")!;
      ctx.fillStyle = "#fff";
      ctx.fillRect(0, 0, width, height);
      ctx.imageSmoothingQuality = "high";
      if (face === "cover") {
        const art = cover && (await createImageBitmap(new Blob([await read(cover)])).catch(() => null));
        if (art) place(ctx, art, { x: 0, width: art.width, height: art.height }, Math.max);
      } else {
        const picture = await drawn(face.page, height);
        const side = sideSize(picture, face.part);
        place(ctx, picture, { x: face.part === "right" ? picture.width - side.width : 0, ...side }, Math.min);
      }
      return canvas.transferToImageBitmap();
    },
    close: source.close,
  };
}

const sideSize = ({ width, height }: Size, part: "whole" | "left" | "right"): Size => ({
  width: part === "whole" ? width : width / 2,
  height,
});

/** Less out of shape than this, a side is stretched to fill the page: nobody sees it. */
const STRETCH = 0.05;

/** Draws a part of `picture` in the middle: all of it (Math.min) or filling the page (Math.max). */
function place(
  ctx: OffscreenCanvasRenderingContext2D,
  picture: CanvasImageSource,
  from: Size & { x: number },
  fit: (a: number, b: number) => number,
) {
  const { width, height } = ctx.canvas;
  const [x, y] = [width / from.width, height / from.height];
  const even = Math.abs(x / y - 1) < STRETCH;
  const w = even ? width : from.width * fit(x, y);
  const h = even ? height : from.height * fit(x, y);
  if (!even && fit === Math.min) {
    // What is left free beside it takes the colour of its corner.
    ctx.drawImage(picture, from.x + from.width * 0.02, from.height * 0.02, 1, 1, 0, 0, width, height);
  }
  ctx.drawImage(picture, from.x, 0, from.width, from.height, (width - w) / 2, (height - h) / 2, w, h);
}

/** This far in from its edges a page is looked at (a share of it): printers leave their marks there. */
const EDGE = 0.1;

/** Nothing on the half of `page` that starts at `from` (0: the left one): one colour, but for a speck. */
function isEmpty(page: CanvasImageSource & Size, from: 0 | 0.5): boolean {
  const [x, y] = [(page.width / 2) * EDGE, page.height * EDGE];
  const width = Math.floor(page.width / 2 - 2 * x);
  const height = Math.floor(page.height - 2 * y);
  const ctx = new OffscreenCanvas(width, height).getContext("2d")!;
  ctx.drawImage(page, -Math.round(page.width * from + x), -Math.round(y));
  const { data } = ctx.getImageData(0, 0, width, height);
  const light = new Uint8Array(data.length / 4);
  for (let i = 0; i < light.length; i++) light[i] = (data[4 * i] * 2 + data[4 * i + 1] * 5 + data[4 * i + 2]) >> 3;
  const paper = [...light].sort((a, b) => a - b)[light.length >> 1];
  const marks = light.reduce((count, value) => count + (Math.abs(value - paper) > 40 ? 1 : 0), 0);
  return marks < light.length * 0.004;
}
