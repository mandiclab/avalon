// Steam friends, for those who turned them on (Settings → Friends) and saved
// their Web API key: asked of Steam now and then while avalon is on, so the
// top bar and the Friends screen show who is online and what they play.

import { api } from "./api";
import type { Friend } from "./types";

/** How often they are asked again while turned on. */
const EVERY_MS = 60_000;

export const friends = $state<{ list: Friend[] | null; error: string | null }>({ list: null, error: null });

/** Asks Steam again now (the answer is at most half a minute old). */
export async function refreshFriends(): Promise<void> {
  try {
    friends.list = await api.friends();
    friends.error = null;
  } catch (cause) {
    friends.error = String(cause);
  }
}

/** Keeps them fresh until the returned function is called. */
export function followFriends(): () => void {
  refreshFriends();
  const timer = setInterval(refreshFriends, EVERY_MS);
  return () => clearInterval(timer);
}

/** They were turned off: nothing is kept of them. */
export function forgetFriends(): void {
  friends.list = null;
  friends.error = null;
}

/** Those online (in a game or not). */
export function online(list: Friend[]): Friend[] {
  return list.filter((friend) => friend.status !== "offline");
}

/** What a friend is up to, in a few words. */
export function doing(friend: Friend): string {
  if (friend.playing) return `Playing ${friend.playing}`;
  if (friend.status === "online") return "Online";
  if (friend.status === "busy") return "Busy";
  if (friend.status === "away") return "Away";
  if (!friend.lastOnline) return "Offline";
  const days = Math.floor((Date.now() / 1000 - friend.lastOnline) / 86_400);
  if (days < 1) return "Last online today";
  if (days === 1) return "Last online yesterday";
  if (days < 30) return `Last online ${days} days ago`;
  return "Offline";
}
