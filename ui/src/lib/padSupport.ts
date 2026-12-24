// With which controllers a game can be played, in words, from its store page.

import { say } from "./lang";
import type { StorePage } from "./types";

/** The store has the game (one that is gone from it says nothing). */
export const listed = (store: StorePage | null): store is StorePage => !!store && (store.developers.length > 0 || store.released !== null);

const how = (name: string, reach: "cable" | "bluetooth") => (reach === "cable" ? say.game.byCable : say.game.supported)(name);

/** A line for each family. */
export function padSupport({ controller, dualshock, dualsense }: StorePage): { xbox: string; playstation: string } {
  const own = dualsense ? how("DualSense", dualsense) : dualshock ? how("DualShock 4", dualshock) : null;
  return {
    xbox: controller === "full" ? say.game.fullSupport : controller === "partial" ? say.game.partialSupport : say.game.notListed,
    playstation: own ?? say.game.notListed,
  };
}

/** For one of the PlayStation ones by itself. */
export const reachOf = (reach: "cable" | "bluetooth" | null) => (reach === "bluetooth" ? say.game.cableAndBluetooth : reach === "cable" ? say.game.cableOnly : say.game.notListed);
