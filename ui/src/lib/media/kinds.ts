// The four parts of Media, by the names the user sees. Each has its own folders.

import { say } from "../lang";
import type { Kind } from "./library.svelte";

export const KINDS: Kind[] = ["films", "series", "music", "videos"];

const ICONS: Record<Kind, string> = {
  // A strip of film.
  films: "M4 4h16v16H4zM8 4v16M16 4v16M4 8h4M4 12h4M4 16h4M16 8h4M16 12h4M16 16h4",
  // Screens, one behind the other.
  series: "M3 9h14v11H3zM6 9V6.5h14V17h-3M9 6.5V4h12v10.5",
  music: "M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
  // A camera.
  videos: "M3 7h12v10H3zM15 11l6-3.5v9L15 13",
};

const about = (kind: Kind) => ({ ...say.media.kinds[kind], icon: ICONS[kind] });
export const KIND: Record<Kind, ReturnType<typeof about>> = { films: about("films"), series: about("series"), music: about("music"), videos: about("videos") };

export const FOLDER = "M3 5.5h6l2 2.5h10v11H3z";
