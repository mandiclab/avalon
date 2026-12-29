// What the quiet screen (lib/quiet.svelte.ts) can show.
//
//   space: a film of avalon's scene; the scene draws it itself (scenes/space/film.ts)
//   name:  avalon's name going from edge to edge, in another colour after each (bounce)
//
// While the user's own songs play they are seen instead (music), in the picture
// chosen for them in Settings.
// Addons bring more (brought.svelte.ts), each as "<the addon's id>/<its own id>".

export const SAVERS = ["space", "name"] as const;
export type OwnSaver = (typeof SAVERS)[number];
export type Saver = OwnSaver | `${string}/${string}`;
/** What the quiet screen shows: the one that was chosen, or the user's own songs while they play (music). */
export type Shown = Saver | "music";

/** One of avalon's own, or an id an addon's could have: its addon is only known later, if it is still there. */
export const isSaver = (id: unknown): id is Saver => typeof id === "string" && (SAVERS.includes(id as OwnSaver) || id.includes("/"));
