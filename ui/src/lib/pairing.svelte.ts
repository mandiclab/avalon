// Pairing a controller over Bluetooth, while the menu for it is open
// (src-tauri/src/pairing): what the Rust side found, and how far it is with it.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { say } from "./lang";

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
  known: () => say.controllers.known,
  pairing: say.controllers.pairing,
  paired: say.controllers.paired,
  failed: say.controllers.failed,
};

/** What is said above the choices: how it is done, and what is happening. */
export function pairingLines(): string[] {
  if (pairing.bluetooth === "missing") return [say.controllers.noBluetooth, say.controllers.cable];
  if (pairing.bluetooth === "off") return [say.controllers.bluetoothOff];
  if (pairing.bluetooth === "settings") return [say.controllers.inSystem];
  const last = pairing.found.at(-1);
  return [
    say.controllers.playstation,
    say.controllers.xbox,
    last ? STAGES[last.stage](last.name) : say.controllers.looking,
  ];
}
