// Which of the user's songs without loss were made from an MP3: their sound
// stops dead where an MP3's does (crates/avalon-audio/src/spectrum.rs). Each is
// looked at once, while the music is on the screen, and it is kept.

import { Channel, invoke } from "@tauri-apps/api/core";
import type { Song } from "../media/library.svelte";
import { settings } from "../settings.svelte";
import { stage } from "../stage.svelte";

/** Where the sound stops, in Hz; null: it fades out by itself, as music does. */
let cliffs = $state.raw<ReadonlyMap<string, number | null>>(new Map());

export const cliffOf = (file: string): number | null => cliffs.get(file) ?? null;

/** Looks at those not known yet, for as long as the component is there and avalon is seen. */
export function watchCliffs(songs: () => Song[]): void {
  // How loud each is comes out of it too, and that is needed of all.
  const files = $derived(songs().flatMap(({ path, format }) => (format?.lossless || settings.songsLevel ? path : [])));
  $effect(() => {
    if (stage.away || files.length === 0) return;
    const found = new Channel<{ file: string; cliff: number | null }[]>((news) => {
      cliffs = new Map([...cliffs, ...news.map(({ file, cliff }) => [file, cliff] as const)]);
    });
    // Not known, a song is only not told apart.
    invoke("song_cliffs", { files, found }).catch(() => {});
    return () => void invoke("song_cliffs_rest").catch(() => {});
  });
}
