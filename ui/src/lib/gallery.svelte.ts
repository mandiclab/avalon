// Art others made for games (SteamGridDB): whether the user has a key for it.

import { api } from "./api";

/** Where the key is, once signed in. */
export const KEY_PAGE = "https://www.steamgriddb.com/profile/preferences/api";

class Gallery {
  /** Null until it is known. */
  ready = $state<boolean | null>(null);
}

export const gallery = new Gallery();

export async function readGallery(): Promise<void> {
  gallery.ready = await api.galleryReady();
}

/** Tries a key and keeps it; an empty one forgets it. */
export async function giveKey(key: string): Promise<void> {
  await api.galleryKey(key);
  gallery.ready = key.trim() !== "";
}
