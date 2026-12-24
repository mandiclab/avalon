// What the engine that plays the user's songs is told of how they are to sound,
// and what its instruments show.

import { Channel, invoke } from "@tauri-apps/api/core";
import { orderDeck } from "../media/deck";
import { pace } from "../pace";
import { setSetting, settings } from "../settings.svelte";
import { gainsOf, withBand, type ChosenSound } from "./sound";

/** Keeps the engine as it is set, for as long as avalon runs. */
export function watchSound(): void {
  $effect(() => orderDeck({ action: "equalizer", gains: gainsOf(settings.songSound, settings.ownSounds) }));
  $effect(() => orderDeck({ action: "want", want: { direct: settings.songsDirect, level: settings.songsLevel } }));
}

export const chooseSound = (chosen: ChosenSound): void => setSetting("songSound", chosen);

/** Moves one band; what comes of it is kept as the user's own by itself. */
export function setBand(band: number, gain: number): void {
  const { chosen, own } = withBand(settings.songSound, settings.ownSounds, band, gain);
  setSetting("ownSounds", own);
  setSetting("songSound", chosen);
}

export function forgetSound(number: number): void {
  if (settings.songSound === number) setSetting("songSound", "flat");
  setSetting("ownSounds", settings.ownSounds.filter((one) => one.number !== number));
}

/** All in dB: 0 is as loud as a file can hold, -100 nothing at all. */
export interface Reading {
  /** Left and right. */
  needles: number[];
  peaks: number[];
  /** The highest peak a moment ago. */
  holds: number[];
  /** Each third of an octave, 20 Hz to 20 kHz, and what stands on it. */
  thirds: number[];
  caps: number[];
}

/** Tells what the instruments show, as often as avalon draws; returns what ends that. */
export function watchMeters(tell: (reading: Reading) => void): () => void {
  const shown = new Channel<Reading>(tell);
  void invoke("song_meters", { times: pace.graphics === "low" ? 30 : 60, shown }).catch(() => {});
  return () => void invoke("song_meters_rest").catch(() => {});
}
