// Pairing a controller over Bluetooth, while the menu for it is open
// (src-tauri/src/pairing): what the Rust side found, and how far it is with it.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

type Stage = "known" | "pairing" | "paired" | "failed";

interface Told {
  bluetooth: "on" | "off" | "missing" | "settings";
  found: { id: string; name: string; stage: Stage }[];
}

export const pairing = $state<Told>({ bluetooth: "on", found: [] });

/** Looks for controllers and pairs what it finds, until the returned function is called. */
export function pairControllers(paired: () => void): () => void {
  Object.assign(pairing, { bluetooth: "on", found: [] });
  const listening = listen<Told>("pairing", ({ payload }) => {
    const done = (told: Told) => told.found.filter(({ stage }) => stage === "paired").length;
    const more = done(payload) > done(pairing);
    Object.assign(pairing, payload);
    if (more) paired();
  });
  listening.then(() => invoke("pairing_begin")).catch(() => {});
  return () => {
    listening.then((stop) => stop());
    invoke("pairing_end").catch(() => {});
  };
}

/** Pairs one this computer already knew, from the beginning. */
export const pairAgain = (id: string) => invoke<void>("pairing_again", { id });

export const turnBluetoothOn = () => invoke<void>("pairing_bluetooth_on");

const STAGES: Record<Stage, (name: string) => string> = {
  known: () => "Looking for it. One paired before that no longer connects can be paired again",
  pairing: (name) => `Pairing ${name}`,
  paired: (name) => `${name} is paired`,
  failed: (name) => `${name} did not pair. Hold its buttons again`,
};

/** What is said above the choices: how it is done, and what is happening. */
export function pairingLines(): string[] {
  if (pairing.bluetooth === "missing") return ["This computer has no Bluetooth", "A cable works too"];
  if (pairing.bluetooth === "off") return ["Bluetooth is off"];
  if (pairing.bluetooth === "settings") return ["Pair it in the system's Bluetooth settings, which are open now"];
  const last = pairing.found.at(-1);
  return [
    "PlayStation: hold PS and Create until the light blinks fast",
    "Xbox: hold the small button on its top edge until the X blinks fast",
    last ? STAGES[last.stage](last.name) : "Looking for it. It pairs by itself",
  ];
}
