// What the quiet screen (lib/quiet.svelte.ts) can show, as Settings offers it.
//
//   space: a film of avalon's scene; the scene draws it itself (scenes/space/film.ts)
//   name:  avalon's name going from edge to edge, in another colour after each (bounce)

export const SAVERS = ["space", "name"] as const;
export type Saver = (typeof SAVERS)[number];

export const isSaver = (id: unknown): id is Saver => SAVERS.includes(id as Saver);
