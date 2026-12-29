// How full the controllers are, for the screens that show it. Not all of them
// tell: over Bluetooth a DualSense does so only as a full PlayStation controller.

import { padBatteries, type Charge } from "./input";
import { cursors } from "./cursors.svelte";
import { stage } from "./stage.svelte";

const LOW = 20;
const EVERY_MS = 30_000;

/** Time to plug it in. */
export const isLow = ({ percent, charging }: Pick<Charge, "percent" | "charging">) => percent !== null && percent <= LOW && !charging;

/** Those that are played with: a phone sees to its own battery. */
export const realPads = (all: Charge[]) => all.filter(({ family }) => family !== "phone");

/** To be made while a component is; asked for again now and then, and not while avalon is away. */
export function batteryWatch(): { readonly all: Charge[] } {
  let all = $state.raw<Charge[]>([]);
  $effect(() => {
    if (stage.away || !stage.front) return;
    // At once when one comes or goes.
    void cursors.there;
    const read = () =>
      padBatteries().then(
        (told) => {
          if (JSON.stringify(told) !== JSON.stringify(all)) all = told;
        },
        () => {},
      );
    read();
    const timer = setInterval(read, EVERY_MS);
    return () => clearInterval(timer);
  });
  return {
    get all() {
      return all;
    },
  };
}
