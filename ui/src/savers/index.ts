// The savers (ids.ts) that cover the whole screen: each is one folder here,
// complete on its own. Nothing in any of them may ever stand still, so that no
// picture stays in an OLED screen.

import type { Component } from "svelte";
import Bounce from "./bounce/Bounce.svelte";
import type { Saver } from "./ids";

/** null: the scene behind everything shows it. */
export const SAVER: Record<Saver, Component | null> = { space: null, name: Bounce };
