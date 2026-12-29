// The savers (ids.ts) that cover the whole screen: each of avalon's own is one
// folder here, complete on its own; an addon's is a page of it (Page.svelte).
// Nothing in any of them may ever stand still, so that no picture stays in an
// OLED screen.

import type { Component } from "svelte";
import Bounce from "./bounce/Bounce.svelte";
import type { OwnSaver } from "./ids";

/** null: the scene behind everything shows it (space), or it draws itself in (music, App.svelte). */
export const SAVER: Record<OwnSaver, Component | null> = { space: null, name: Bounce, music: null };
