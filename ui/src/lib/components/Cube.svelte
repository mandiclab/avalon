<script lang="ts">
  import { cubeWidth, GAP, SIDE, type Cube } from "../cubes";
  import type { Cursor } from "../cursors.svelte";
  import { settings } from "../settings.svelte";
  import { themeById, tileFill } from "../themes";
  import FallbackImage from "./FallbackImage.svelte";
  import PlaceIcon from "./PlaceIcon.svelte";
  import Whose from "./Whose.svelte";

  // One of the cubes left of the Home tile (lib/cubes.ts): the theme's colour with the line
  // icon of its place, in the same cursor's frame as a tile. A pinned app has
  // its mark on its colours; a series the picture of the episode it goes on
  // with, and how much of it was seen.
  interface Props {
    cube: Cube;
    /** How far from Home it stands, 0 to 1 (lib/cubes.ts). */
    far: number;
    focused: boolean;
    /** The cursors of the other players that are on it. */
    guests?: Cursor[];
    /** Not usable right now. */
    dimmed: boolean;
    /** Its icon shows what it is for. */
    active: boolean;
    /** Only the edge of it looks in: its icon is tucked away, never cut in half. */
    aside: boolean;
  }

  let { cube, far, focused, guests, dimmed, active, aside }: Props = $props();
</script>

<div
  class="cube framed"
  class:focused
  class:grown={focused || guests?.length}
  class:dimmed
  class:aside
  aria-label={cube.name}
  style:left="{cube.col * (SIDE + GAP)}vh"
  style:top="{cube.row * (SIDE + GAP)}vh"
  style:width="{cubeWidth(cube)}vh"
  style:height="{SIDE}vh"
  style:background={cube.app ? `radial-gradient(120% 120% at 30% 0%, ${cube.app.light}, ${cube.app.depth})` : cube.place && tileFill(themeById(settings.theme), far)}
>
  {#if cube.place}
    <span class="sign"><PlaceIcon place={cube.place} {active} /></span>
  {:else if cube.app}
    <svg class="sign mark" viewBox="0 0 24 24" aria-hidden="true"><path d={cube.app.mark} /></svg>
  {:else if cube.picture}
    <FallbackImage sources={cube.picture} />
    <svg class="sign play" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 4.5v15L19.5 12z" /></svg>
    {#if cube.seen !== undefined}
      <span class="seen"><i style:transform="scaleX({cube.seen})"></i></span>
    {/if}
  {/if}
  <Whose {focused} {guests} />
</div>

<style>
  .cube {
    position: absolute;
    background: rgb(255 255 255 / 0.06);
    will-change: transform;
    transition:
      transform var(--motion-element) var(--ease-out),
      opacity var(--motion-element) var(--ease-out);
  }

  .grown {
    transform: scale(1.08);
    z-index: 1;
  }

  .dimmed {
    opacity: 0.45;
  }

  .sign {
    position: absolute;
    inset: 0;
    width: 6.8vh;
    height: 6.8vh;
    margin: auto;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  svg {
    fill: #fff;
  }

  .mark {
    width: 5.6vh;
    height: 5.6vh;
  }

  .play {
    inset: auto auto 2vh 1.6vh;
    width: 3vh;
    height: 3vh;
    margin: 0;
    filter: drop-shadow(0 0.2vh 0.8vh rgb(0 0 0 / 0.7));
  }

  .seen {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 0.5vh;
    background: rgb(0 0 0 / 0.55);
  }

  i {
    position: absolute;
    inset: 0;
    background: #fff;
    transform-origin: 0 50%;
  }

  .aside .sign {
    opacity: 0;
  }
</style>
