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
export { BODY, drawBody } from "./space/portrait";
export { findPalettes, knownPalette, type Palette } from "./space/palette";
export { hash } from "./space/random";

/**
 * What a scene draws out of focus, as one small picture, `passed` ms after the
 * last one: behind another screen it moves on only in that (Ambient.svelte). To
 * be copied at once. A scene says when it stands wholly out of focus (stage.softened).
 */
export type ScenePicture = { picture: (passed: number) => HTMLCanvasElement | null };

export const Scene: Component<{ games: Game[]; owned: Game[] }, ScenePicture> | null = Space;
