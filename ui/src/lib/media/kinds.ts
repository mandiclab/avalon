// The four parts of Media, by the names the user sees. Each has its own folders.

import type { Kind } from "./library.svelte";

export const KINDS: Kind[] = ["films", "series", "music", "videos"];

export const KIND: Record<Kind, { name: string; one: string; many: string; folders: string; about: string; icon: string }> = {
  films: {
    name: "Films",
    one: "film",
    many: "films",
    folders: "Film folders",
    about: "Posters and stories come by themselves",
    // A strip of film.
    icon: "M4 4h16v16H4zM8 4v16M16 4v16M4 8h4M4 12h4M4 16h4M16 8h4M16 12h4M16 16h4",
  },
  series: {
    name: "Series",
    one: "series",
    many: "series",
    folders: "Series folders",
    about: "By seasons, and it knows where you stopped",
    // Screens, one behind the other.
    icon: "M3 9h14v11H3zM6 9V6.5h14V17h-3M9 6.5V4h12v10.5",
  },
  music: {
    name: "Music",
    one: "song",
    many: "songs",
    folders: "Music folders",
    about: "By albums, with their covers",
    icon: "M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
  },
  videos: {
    name: "Videos",
    one: "video",
    many: "videos",
    folders: "Video folders",
    about: "What you recorded, as it is in its folders",
    // A camera.
    icon: "M3 7h12v10H3zM15 11l6-3.5v9L15 13",
  },
};

export const FOLDER = "M3 5.5h6l2 2.5h10v11H3z";
export const FOLDERS = { one: "folder", many: "folders" };

/** "1 film", "14 films". */
export const counted = (count: number, { one, many }: { one: string; many: string }) => `${count.toLocaleString("en-US")} ${count === 1 ? one : many}`;
