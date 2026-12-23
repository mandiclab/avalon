<script lang="ts">
  import { cubeWidth, GAP, SIDE, type Cube } from "../cubes";
  import PlaceIcon from "./PlaceIcon.svelte";

  // One of the cubes left of the Home tile (lib/cubes.ts): glass with the line
  // icon of its place, in the same cursor's frame as a tile.
  interface Props {
    cube: Cube;
    focused: boolean;
    /** Not usable right now. */
    dimmed: boolean;
    /** Its icon shows what it is for. */
    active: boolean;
    /** Only the edge of it looks in: its icon is tucked away, never cut in half. */
    aside: boolean;
  }

  let { cube, focused, dimmed, active, aside }: Props = $props();
</script>

<div
  class="cube"
  class:focused
  class:dimmed
  class:aside
  aria-label={cube.name}
  style:left="{cube.col * (SIDE + GAP)}vh"
  style:top="{cube.row * (SIDE + GAP)}vh"
  style:width="{cubeWidth(cube)}vh"
  style:height="{SIDE}vh"
>
  <span class="sign"><PlaceIcon place={cube.place} {active} /></span>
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

  /* The cursor, as on a tile: by its opacity, so it stays on the GPU. */
  .cube::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused {
    transform: scale(1.08);
    z-index: 1;
  }

  .focused::after {
    opacity: 1;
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

  .aside .sign {
    opacity: 0;
  }
</style>
