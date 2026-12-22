// What goes wrong in the interface is written down with the rest (src-tauri/src/log.rs),
// so that it can be looked into afterwards. What a command answers with has been noted there already.

import { invoke } from "@tauri-apps/api/core";
import { settings } from "./settings.svelte";

export function noteFailure(cause: unknown): void {
  if (typeof cause === "string") return;
  const what = cause instanceof Error ? (cause.stack ?? String(cause)) : String(cause);
  invoke("note_failure", { what }).catch(() => {});
}

/** Once for each window: whatever nothing else has caught. */
export function noteFailures(): void {
  window.addEventListener("error", (event) => noteFailure(event.error ?? event.message));
  window.addEventListener("unhandledrejection", (event) => noteFailure(event.reason));
}

const two = (n: number) => String(n).padStart(2, "0");

/** Puts what was written down on the desktop as one text file; returns its name. */
export function saveReport(): Promise<string> {
  const now = new Date();
  const when = `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())} ${two(now.getHours())}-${two(now.getMinutes())}`;
  const about = [
    `screen ${Math.round(screen.width * devicePixelRatio)} x ${Math.round(screen.height * devicePixelRatio)}, scale ${devicePixelRatio}`,
    `graphics card ${graphicsCard()}`,
    `processor threads ${navigator.hardwareConcurrency}`,
    `settings ${JSON.stringify(settings)}`,
  ].join("\n");
  return invoke<string>("save_report", { when, about });
}

function graphicsCard(): string {
  const gl = document.createElement("canvas").getContext("webgl2");
  const named = gl?.getExtension("WEBGL_debug_renderer_info");
  const name = gl && named ? String(gl.getParameter(named.UNMASKED_RENDERER_WEBGL)) : "unknown";
  gl?.getExtension("WEBGL_lose_context")?.loseContext();
  return name;
}
