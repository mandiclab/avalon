// What the quiet screen (lib/quiet.svelte.ts) can show.
//
//   space: a film of avalon's scene; the scene draws it itself (scenes/space/film.ts)
//   name:  avalon's name going from edge to edge, in another colour after each (bounce)
//   music: the music in light (music); with no song it moves calmly by itself
//
// While the user's own songs play the last one comes instead of what was chosen,
// unless that is off. Its picture is chosen apart, in Settings.
// Addons bring more (brought.svelte.ts), each as "<the addon's id>/<its own id>".

export const SAVERS = ["space", "name", "music"] as const;
export type OwnSaver = (typeof SAVERS)[number];
export type Saver = OwnSaver | `${string}/${string}`;

/** One of avalon's own, or an id an addon's could have: its addon is only known later, if it is still there. */
export const isSaver = (id: unknown): id is Saver => typeof id === "string" && (SAVERS.includes(id as OwnSaver) || id.includes("/"));
