// Whose turn it is to be heard.

import { web } from "../browser/playing.svelte";
import { media } from "../media.svelte";
import { stage } from "../stage.svelte";

/**
 * The music that goes with the games (Game Music, an addon's) may play: avalon
 * is in front, no game is starting or played, and neither the user's own songs
 * nor a site is heard.
 */
export const gamesMayPlay = (): boolean => stage.front && !stage.quiet && !media.own && !web.now?.playing;
