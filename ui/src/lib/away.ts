// The ways out: the computer asleep or restarted, avalon left, the computer off.
// Each is asked about before it is done, as one press too many would be the end of the evening.

import type { MenuOption } from "./components/Menu.svelte";
import { say } from "./lang";
import { EXIT, POWER, RESTART, SLEEP } from "./shapes";
import type { GoingAway } from "./stage.svelte";

export type Away = GoingAway | "sleep";

export const AWAY_ICONS: Record<Away, string> = { sleep: SLEEP, restart: RESTART, exit: EXIT, shutdown: POWER };

/** Under "Are you sure?": what was chosen, by its name, and to stay. */
export const sureOptions = (away: Away, go: () => void, stay: () => void): MenuOption[] => [
  { label: say.power[away], icon: AWAY_ICONS[away], run: go },
  { label: say.common.cancel, icon: "M5 5l14 14M19 5L5 19", run: stay },
];
/** The cursor starts on staying: A pressed twice leaves nothing. */
export const STAY = 1;
