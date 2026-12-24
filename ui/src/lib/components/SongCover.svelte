<script lang="ts">
  import { cubicInOut } from "svelte/easing";
  import { imageSources } from "../api";
  import { media, type NowPlaying, type Source, type Tags } from "../media.svelte";
  import { duration } from "../motion";
  import type { Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";
  import TrimmedImage from "./TrimmedImage.svelte";

  // The cover of what is playing, square: the picture inside the song, else its
  // game's art blurred under the game's logo, else a note. Sized by --size.
  interface Props {
    now: NowPlaying;
    game: Game | undefined;
    tags: Tags | undefined;
    /** Whose song it is; the one that has the player, if not told. */
    source?: Source | null;
    /** The picture as large as it is, not made small. */
    whole?: boolean;
  }

  let { now, game, tags, source = media.source, whole = false }: Props = $props();

  // The small one may not be there: then as it is.
  const pictures = $derived(tags?.picture && source ? [...new Set([source.picture(now.file, whole), source.picture(now.file, true)])] : []);

  // The next song's picture comes in over the last one, which stays whole beneath it.
  const over = (_node: Element) => ({ duration: duration.element, easing: cubicInOut, css: (t: number) => `opacity: ${t}; z-index: 1` });
  const under = (_node: Element) => ({ duration: duration.element, css: () => "z-index: 0" });
</script>

<div class="cover">
  {#key now.file}
    <div class="art" in:over out:under>
      {#if pictures.length > 0}
        <FallbackImage sources={pictures} />
      {:else if game}
        <div class="blurred"><FallbackImage sources={imageSources(game.artwork.hero)} /></div>
        <div class="logo"><TrimmedImage sources={imageSources(game.artwork.logo)} alt={game.title} /></div>
      {:else if tags}
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 17.5V6l9-2v11.5M9 17.5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM18 15.5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0z" /></svg>
      {/if}
    </div>
  {/key}
</div>

<style>
  .cover {
    position: relative;
    width: var(--size);
    height: var(--size);
    overflow: hidden;
    background: #000;
  }

  .art,
  .blurred,
  .logo {
    position: absolute;
    inset: 0;
  }

  svg {
    width: 100%;
    height: 100%;
    padding: 28%;
    fill: none;
    stroke: var(--text);
    stroke-width: 1;
    background: linear-gradient(135deg, #1b2340, #0a0d18);
  }

  .blurred {
    inset: -12%;
    filter: blur(calc(var(--size) * 0.05)) brightness(0.7);
  }

  .logo {
    inset: 11%;
  }
</style>
