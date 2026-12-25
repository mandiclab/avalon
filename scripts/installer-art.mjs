// Draws the pictures of the Windows installer (src-tauri/installer/*.bmp): the
// tall one on its first and last page, and the small one at the top of the
// others. To be run when they change: `node scripts/installer-art.mjs`. Edge
// draws them, with avalon's own font; the installer takes only plain BMP.
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { inflateSync } from "node:zlib";

const root = new URL("../", import.meta.url);
const font = new URL("node_modules/@fontsource-variable/montserrat/files/montserrat-latin-wght-normal.woff2", root);

/** The mark of mandiclab, as in ui/src/lib/components/MadeBy.svelte. */
const MADE_BY = `<b>mandiclab</b>`;
/** The sizes the installer has for them; `x`: where each is drawn on the page. */
const PICTURES = [
  { name: "side", x: 0, width: 164, height: 314, inside: `<i>avalon</i>${MADE_BY}` },
  { name: "top", x: 200, width: 150, height: 57, inside: `<i>avalon</i>` },
];

const page = `<!doctype html><meta charset="utf-8"><style>
  @font-face { font-family: M; src: url("${font.href}"); font-weight: 100 900; }
  body { margin: 0; background: #000; font-family: M; color: #fff; }
  div { position: absolute; top: 0; overflow: hidden; text-align: center; }
  i { position: absolute; left: 0; right: 0; font-style: normal; font-weight: 300; letter-spacing: .36em; padding-left: .36em; line-height: 1; }
  b { position: absolute; left: 0; right: 0; bottom: 20px; font-size: 13px; font-weight: 600; line-height: 1; }
  .side { background: radial-gradient(110% 60% at 30% 25%, #234a9e, transparent), radial-gradient(90% 50% at 90% 60%, #0d3c54, transparent), #05070f; }
  .side i { top: 128px; font-size: 21px; }
  .top { background: radial-gradient(90% 160% at 20% 0, #234a9e, transparent), #05070f; }
  .top i { top: 20px; font-size: 16px; }
</style>${PICTURES.map(({ name, x, width, height, inside }) => `<div class="${name}" style="left:${x}px;width:${width}px;height:${height}px">${inside}</div>`).join("")}`;

/** The pixels of a PNG of eight bits a colour: `at(x, y)` is its red, green and blue. */
function pixels(png) {
  const [width, colours] = [png.readUInt32BE(16), png[25] === 6 ? 4 : 3];
  const parts = [];
  for (let at = 8; at < png.length; at += png.readUInt32BE(at) + 12) {
    if (png.toString("latin1", at + 4, at + 8) === "IDAT") parts.push(png.subarray(at + 8, at + 8 + png.readUInt32BE(at)));
  }
  const raw = inflateSync(Buffer.concat(parts));
  const line = width * colours;
  const lines = [];
  for (let y = 0; y * (line + 1) < raw.length; y++) {
    const [how, now, up] = [raw[y * (line + 1)], raw.subarray(y * (line + 1) + 1, (y + 1) * (line + 1)), lines[y - 1]];
    for (let i = 0; i < line; i++) {
      const [a, b, c] = [i < colours ? 0 : now[i - colours], up?.[i] ?? 0, i < colours ? 0 : (up?.[i - colours] ?? 0)];
      const [pa, pb, pc] = [Math.abs(b - c), Math.abs(a - c), Math.abs(a + b - 2 * c)];
      now[i] += [0, a, b, (a + b) >> 1, pa <= pb && pa <= pc ? a : pb <= pc ? b : c][how];
    }
    lines.push(now);
  }
  return (x, y) => lines[y].subarray(x * colours, x * colours + 3);
}

/** A BMP of 24 bits, the lowest line first. */
function bmp(width, height, at) {
  const line = Math.ceil((width * 3) / 4) * 4;
  const file = Buffer.alloc(54 + line * height);
  file.write("BM");
  file.writeUInt32LE(file.length, 2);
  file.writeUInt32LE(54, 10);
  file.writeUInt32LE(40, 14);
  file.writeInt32LE(width, 18);
  file.writeInt32LE(height, 22);
  file.writeUInt16LE(1, 26);
  file.writeUInt16LE(24, 28);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const [red, green, blue] = at(x, y);
      file.set([blue, green, red], 54 + (height - 1 - y) * line + x * 3);
    }
  }
  return file;
}

const edge = [process.env["ProgramFiles(x86)"], process.env.ProgramFiles].map((folder) => join(folder ?? "", "Microsoft/Edge/Application/msedge.exe")).find((path) => existsSync(path));
if (!edge) throw new Error("Edge is not where it usually is");
const folder = mkdtempSync(join(tmpdir(), "avalon-art-"));
try {
  const [html, png] = [join(folder, "art.html"), join(folder, "art.png")];
  writeFileSync(html, page);
  execFileSync(edge, ["--headless", "--disable-gpu", "--disable-lcd-text", "--hide-scrollbars", "--allow-file-access-from-files", "--force-device-scale-factor=1", `--user-data-dir=${join(folder, "edge")}`, "--window-size=600,400", "--virtual-time-budget=2000", `--screenshot=${png}`, pathToFileURL(html).href], { stdio: "ignore" });
  const at = pixels(readFileSync(png));
  for (const { name, x, width, height } of PICTURES) {
    writeFileSync(fileURLToPath(new URL(`src-tauri/installer/${name}.bmp`, root)), bmp(width, height, (column, y) => at(x + column, y)));
  }
} finally {
  // Edge may still be letting go of its folder.
  rmSync(folder, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
}
