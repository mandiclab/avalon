<script lang="ts">
  import { imageSources } from "../api";
  import type { Disc } from "../shelfThemes.svelte";
  import type { Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";
  import TrimmedImage from "./TrimmedImage.svelte";

  // A game's disc, as large as its parent: the game's art and logo printed on
  // it, then whatever the theme draws over them. The print turns (`platter`);
  // the light on it stays where the light is, so it is seen to spin.
  interface Props {
    game: Game;
    disc: Disc;
    platter?: HTMLElement;
  }

  let { game, disc, platter = $bindable() }: Props = $props();
</script>

<div class="platter" bind:this={platter}>
  {#if disc.print === "art"}
    <FallbackImage sources={[...imageSources(game.artwork.hero), ...imageSources(game.artwork.cover)]} />
  {/if}
  <div class="logo">
    <TrimmedImage sources={imageSources(game.artwork.logo)} alt={game.title} lit>
      {#snippet fallback()}<span>{game.title}</span>{/snippet}
    </TrimmedImage>
  </div>
  {#if disc.face}<img class="face" src={disc.face} alt="" />{:else}<div class="face hub"></div>{/if}
</div>
<div class="light"></div>

<style>
  .platter,
  .light {
    position: absolute;
    inset: 0;
    border-radius: 50%;
    /* The hole: 15 mm of 120. */
    mask: radial-gradient(closest-side, transparent 12.2%, #000 12.8%);
  }

  .platter {
    overflow: hidden;
    background: #17181c;
  }

  .logo {
    position: absolute;
    left: 24%;
    right: 24%;
    top: 12%;
    height: 22%;
  }

  .logo span {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    text-align: center;
    font-size: calc(var(--mm) * 8);
    font-weight: 700;
  }

  .face {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  /* Without a drawing of its own: a clear hub and a thin rim. */
  .hub {
    background: radial-gradient(closest-side, rgb(205 210 218) 29%, rgb(120 124 132) 30%, transparent 31%, transparent 97.5%, rgb(220 224 230 / 0.8) 98.5%);
  }

  .light {
    background: conic-gradient(
      from 20deg,
      transparent 0deg,
      rgb(255 255 255 / 0.34) 24deg,
      transparent 52deg,
      transparent 180deg,
      rgb(255 255 255 / 0.26) 206deg,
      transparent 236deg
    );
  }
</style>
