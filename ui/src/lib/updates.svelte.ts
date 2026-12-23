// avalon's own new versions (src-tauri/src/updates.rs): it looks for one now and
// then, says so when there is one, and installs it when it is told to.

import { Channel, invoke } from "@tauri-apps/api/core";

/** Looked for again after this long, once avalon is looked at. */
const AGAIN_MS = 12 * 3600_000;

let own = $state("");
let renewable = $state(false);
let found = $state<string | null>(null);
let doing = $state<"nothing" | "looking" | "looked" | "getting">("nothing");
let percent = $state(0);
let lookedAt = 0;

export const updates = {
  /** The version this is; "" until it is known. */
  get own() {
    return own;
  },
  /** This copy of avalon can renew itself. */
  get renewable() {
    return renewable;
  },
  /** The new version there is. */
  get found() {
    return found;
  },
  /** "looked": there is none newer than this one. */
  get doing() {
    return doing;
  },
  /** How much of it has been downloaded. */
  get percent() {
    return percent;
  },
};

export async function lookForUpdate(): Promise<void> {
  if (doing === "looking" || doing === "getting") return;
  doing = "looking";
  lookedAt = Date.now();
  try {
    found = await invoke<string | null>("update_look");
    doing = found ? "nothing" : "looked";
  } catch (cause) {
    doing = "nothing";
    throw cause;
  }
}

/** By itself: nothing is said if it cannot be found out now. */
export async function lookNowAndThen(): Promise<void> {
  if (!__UPDATES__) return;
  try {
    if (!own) ({ version: own, renewable } = await invoke<{ version: string; renewable: boolean }>("update_own"));
    if (renewable && !found && Date.now() - lookedAt > AGAIN_MS) await lookForUpdate();
  } catch {
    // No internet: another time.
  }
}

/** Downloads it. Then avalon goes away, and `putUpdate` puts it in its place. */
export async function getUpdate(): Promise<void> {
  if (doing === "getting") return;
  doing = "getting";
  percent = 0;
  try {
    await invoke("update_get", { progress: new Channel<number>((now) => (percent = now)) });
  } finally {
    doing = "nothing";
  }
}

export const putUpdate = () => invoke<void>("update_put");
