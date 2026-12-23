// The screens connected to the computer, and the one the user chose for avalon
// (src-tauri/src/screens): while avalon runs, only that one is on.

import { api } from "./api";
import { say } from "./lang";
import type { Screen } from "./types";

export const screens = $state<{ connected: Screen[]; chosen: Screen | null }>({ connected: [], chosen: null });

/** Asks Windows again: screens come and go. */
export async function readScreens(): Promise<void> {
  Object.assign(screens, await api.screens());
}

/** There is something to choose: another screen, or a choice to take back. */
export function canChooseScreen(): boolean {
  return screens.connected.length > 1 || screens.chosen !== null;
}

/** Its name; two of the same kind are told apart by a number. */
export function screenName(screen: Screen): string {
  // One without a name of its own comes as "Screen".
  const name = screen.name === "Screen" ? say.asked.screen : screen.name;
  const alike = screens.connected.filter((other) => other.name === screen.name);
  const place = alike.findIndex((other) => other.id === screen.id);
  return alike.length > 1 && place >= 0 ? `${name} ${place + 1}` : name;
}

/** The chosen one is connected (by its connector, or moved to another). */
export function chosenIsThere(): boolean {
  const { chosen, connected } = screens;
  return chosen !== null && connected.some((screen) => screen.id === chosen.id || screen.name === chosen.name);
}
