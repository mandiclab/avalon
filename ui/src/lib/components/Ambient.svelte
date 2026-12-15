<script lang="ts">
  import { fade } from "svelte/transition";
  import { Scene } from "../../scenes";
  import { daylight } from "../daylight.svelte";
  import { duration } from "../motion";
  import { settings } from "../settings.svelte";
  import { themeById } from "../themes";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";

  let { games, owned }: { games: Game[]; owned: Game[] } = $props();

  const theme = $derived(themeById(settings.theme));
  const LIGHTS = ["one", "two", "three"] as const;
  /** How much the deepest night darkens the theme. */
  const NIGHT_DEPTH = 0.45;

  // A game's art or a shelf's scene covers the whole theme once it has faded in:
  // all of it rests behind it, and wakes the moment that starts to leave (or a
  // game starts, or avalon goes away: then the theme shows alone).
  let behind = $state(false);
  $effect(() => {
    const alone = stage.starting || stage.power === "exit" || stage.power === "shutdown";
    if (alone || !(stage.game || stage.sceneShows)) {
      behind = false;
      return;
    }
    const covered = setTimeout(() => (behind = true), duration.scene);
    return () => clearTimeout(covered);
  });
  $effect(() => {
    stage.resting = stage.covered || behind;
  });

  // A new theme comes in over the old one, which stays whole beneath it until
  // it is covered, so the screen never dims on the way.
  const hold = (_node: Element) => ({ duration: duration.scene });
</script>

<!--
  Avalon's own theme: what is on screen when no game art is. A deep field in
  the theme's colour (themes.ts) with a few large soft lights drifting very
  slowly, in the spirit of the PS2 menu (behind the space scene they are its
  nebulae). It sits behind every view, so it stays continuous when switching
  views. The night darkens it from above, following the clock. On top of it
  lives the scene that shows the games' progress (ui/src/scenes).

  Every light is a pre-drawn radial gradient moved only with transform and
  opacity, so the drift is composited on the GPU and never repaints. A new
  theme only swaps what is inside the lights, so they drift on undisturbed.
-->
<div class="ambient" class:resting={stage.resting} aria-hidden="true">
  {#key theme}
    <div
      class="field"
      style:--near={theme.field[0]}
      style:--middle={theme.field[1]}
      style:--far={theme.field[2]}
      in:fade={{ duration: duration.scene }}
      out:hold
    ></div>
  {/key}
  {#each LIGHTS as light, i (light)}
    <div class="light {light}">
      {#key theme}
        <div class="glow" style:--light={theme.lights[i]} transition:fade={{ duration: duration.scene }}></div>
      {/key}
    </div>
  {/each}
  <div class="night" style:opacity={(1 - daylight.value) * NIGHT_DEPTH}></div>
  {#if Scene}
    <Scene {games} {owned} />
  {/if}
</div>

<style>
  .ambient {
    position: fixed;
    inset: 0;
    overflow: hidden;
    background: var(--bg);
  }

  .field,
  .glow,
  .night {
    position: absolute;
    inset: 0;
  }

  .field {
    background: radial-gradient(120% 90% at 30% 20%, var(--near) 0%, var(--middle) 55%, var(--far) 100%);
  }

  /* Each light: the theme's colour fading out to its edge. */
  .glow {
    background: radial-gradient(closest-side, rgb(var(--light)), transparent 100%);
  }

  /* The night: it deepens and lifts over the hours, never seen to move. */
  .night {
    background: #000;
    transition: opacity 60s linear;
  }

  .light {
    position: absolute;
    width: 90vmax;
    height: 90vmax;
    left: calc(50% - 45vmax);
    top: calc(50% - 45vmax);
    will-change: transform;
    animation: var(--motion-ambient) var(--ease-in-out) infinite alternate;
  }

  /* Out of sight, or behind glass, which would blur anew with every move. */
  .resting .light {
    animation-play-state: paused;
  }

  /* The main glow. */
  .one {
    animation-name: drift-one;
  }

  /* Smaller and fainter. */
  .two {
    animation-name: drift-two;
    animation-duration: calc(var(--motion-ambient) * 1.3);
  }

  /* Low on the screen. */
  .three {
    animation-name: drift-three;
    animation-duration: calc(var(--motion-ambient) * 1.6);
  }

  @keyframes drift-one {
    from {
      transform: translate(-28vw, -22vh) scale(1);
    }
    to {
      transform: translate(14vw, -6vh) scale(1.15);
    }
  }

  @keyframes drift-two {
    from {
      transform: translate(30vw, -18vh) scale(0.7);
    }
    to {
      transform: translate(6vw, 10vh) scale(0.85);
    }
  }

  @keyframes drift-three {
    from {
      transform: translate(-10vw, 34vh) scale(0.8);
    }
    to {
      transform: translate(24vw, 26vh) scale(0.95);
    }
  }

</style>
