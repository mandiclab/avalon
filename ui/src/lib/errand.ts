// What is chosen in the left menu over a web page or a film is for avalon's own
// window: that one goes there, or says goodbye, once the one over it has left.

import { emitTo, listen } from "@tauri-apps/api/event";
import type { Destination } from "./components/ViewMenu.svelte";
import type { GoingAway } from "./stage.svelte";

export type Errand = { to: Destination } | { next: GoingAway } | { visit: string };

const EVENT = "errand";

/** From a window over avalon. */
export const sendErrand = (errand: Errand) => emitTo("main", EVENT, errand).catch(() => {});

/** In avalon's own; returns what ends it. */
export function onErrand(run: (errand: Errand) => void): () => void {
  const stop = listen<Errand>(EVENT, ({ payload }) => run(payload));
  return () => void stop.then((unlisten) => unlisten());
}
