// What the browser remembers: the sites put on its page, and the pages visited,
// to suggest while an address is written. Kept on this computer; avalon's two
// windows (the browser's page, and the one over the web pages) share them.

import { apps } from "./apps";

export interface Site {
  url: string;
  title: string;
  /** Its icon's address; "" when it has none. */
  icon: string;
}

interface Kept {
  /** On the browser's page, in the order they were put there. */
  sites: Site[];
  /** The latest first. */
  visited: Site[];
  /** Pages larger or smaller than avalon would show them; 1 is as avalon does. */
  zoom: number;
}

const KEY = "avalon.browser";
const MOST_VISITED = 300;
const MOST_SUGGESTED = 5;

export const kept = $state<Kept>(load());

function load(): Kept {
  try {
    return { sites: [], visited: [], zoom: 1, ...JSON.parse(localStorage.getItem(KEY) ?? "{}") };
  } catch {
    return { sites: [], visited: [], zoom: 1 };
  }
}

// The other window changed something.
window.addEventListener("storage", (event) => {
  if (event.key === KEY) Object.assign(kept, load());
});

const save = () => localStorage.setItem(KEY, JSON.stringify(kept));

export function visited(site: Site): void {
  kept.visited = [site, ...kept.visited.filter((other) => other.url !== site.url)].slice(0, MOST_VISITED);
  // A site on the browser's page gets its icon once it is known.
  const own = kept.sites.find((other) => other.url === site.url);
  if (own && site.icon) own.icon = site.icon;
  save();
}

export const isKept = (url: string) => kept.sites.some((site) => site.url === url);

/** Puts a site on the browser's page, or takes it off. */
export function toggleSite(site: Site): void {
  kept.sites = isKept(site.url) ? kept.sites.filter((other) => other.url !== site.url) : [...kept.sites, site];
  save();
}

export function setZoom(zoom: number): void {
  kept.zoom = zoom;
  save();
}

export function forgetVisited(): void {
  kept.visited = [];
  save();
}

/** The site as it is called: "www.youtube.com/watch" is youtube.com. */
export function hostOf(url: string): string {
  try {
    return new URL(url).hostname.replace(/^www\./, "");
  } catch {
    return url;
  }
}

/** Where what was written leads: an address as it is, anything else is searched for. */
export function addressOf(text: string): string {
  return directly(text) ?? `https://www.google.com/search?q=${encodeURIComponent(text.trim())}`;
}

/** Where sites have what is searched for on them; a site that is not here is searched from outside. */
const SEARCHES: Record<string, string> = {
  "youtube.com": "https://www.youtube.com/results?search_query=",
  "music.youtube.com": "https://music.youtube.com/search?q=",
  "tiktok.com": "https://www.tiktok.com/search?q=",
  "twitch.tv": "https://www.twitch.tv/search?term=",
  "netflix.com": "https://www.netflix.com/search?q=",
  "open.spotify.com": "https://open.spotify.com/search/",
  "instagram.com": "https://www.instagram.com/explore/search/keyword/?q=",
  "reddit.com": "https://www.reddit.com/search/?q=",
  "google.com": "https://www.google.com/search?q=",
};

/** Where `text` is searched for on the site of `url`. */
export function searchOn(url: string, text: string): string {
  const host = hostOf(url);
  const written = text.trim();
  return host in SEARCHES ? SEARCHES[host] + encodeURIComponent(written) : addressOf(`site:${host} ${written}`);
}

/** The address that was written; null if it is none. */
export function directly(text: string): string | null {
  const written = text.trim();
  if (/^https?:\/\//i.test(written)) return written;
  // One word with a dot and an ending, perhaps with a path: an address. Localhost and bare numbers go by http.
  const [, host] = written.match(/^([^\s/?#]+)(?:[/?#]\S*)?$/) ?? [];
  if (host && /^(localhost|\d{1,3}(\.\d{1,3}){3})(:\d+)?$/i.test(host)) return `http://${written}`;
  if (host && /^([\p{L}\p{N}-]+\.)+\p{L}{2,}(:\d+)?$/u.test(host)) return `https://${written}`;
  return null;
}

/** What begins or goes on like what was written: the apps, then the sites put here, then the pages visited. */
export function suggestions(text: string): Site[] {
  const written = text.trim().toLowerCase();
  if (!written) return [];
  const known: Site[] = [...apps().map((app) => ({ url: app.url, title: app.name, icon: "" })), ...kept.sites, ...kept.visited];
  const rank = (site: Site) => {
    const [title, host] = [site.title.toLowerCase(), hostOf(site.url)];
    if (title.startsWith(written) || host.startsWith(written)) return 0;
    return title.includes(written) || site.url.toLowerCase().includes(written) ? 1 : 2;
  };
  const seen = new Set<string>();
  return known
    .filter((site) => rank(site) < 2 && !seen.has(site.url) && seen.add(site.url))
    .sort((a, b) => rank(a) - rank(b))
    .slice(0, MOST_SUGGESTED);
}
