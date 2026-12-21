// The scene that lives on avalon's theme and shows how far you are in your
// games. Each scene is one folder here, complete on its own; switching is
// this one line, and removing a scene is deleting its folder.
//
//   space:  the games as glowing spheres, classes of games circling the class above
//   lights: a small coloured light per game, sized by hours played

import type { Component } from "svelte";
import type { Game } from "../lib/types";
import Space from "./space/Space.svelte";

/** A game can be found in the scene (stage.find): the camera goes to it. */
export const finds = true;
export { drawBody } from "./space/portrait";

/** What a scene draws, as one picture, for the theme at rest (Ambient.svelte). */
export type ScenePicture = { picture: () => HTMLCanvasElement | null };

export const Scene: Component<{ games: Game[]; owned: Game[] }, ScenePicture> | null = Space;
