<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { tint } from "../cursors.svelte";
  import { duration } from "../motion";
  import { pearls, startPointer } from "../pointer.svelte";

  // The pearl of each touchpad in use (lib/pointer.svelte.ts), over all there
  // is. It looks and gives as the one over the web pages (browser/Cursor.svelte);
  // where more than one plays, or a colour was chosen for it, it has a rim of its own.
  $effect(() => untrack(startPointer));
</script>

{#each pearls.all as pearl (pearl.id)}
  {#if pearl.awake}
    {@const colour = tint(pearl.id)}
    <div class="cursor" bind:this={pearl.element} {@attach () => untrack(pearl.place)} transition:fade={{ duration: duration.micro, easing: cubicOut }}>
      <div class="give" class:held={pearl.held}>
        <span class="pearl" class:on={pearl.on} class:own={colour} style:--own={colour}></span>
      </div>
    </div>
  {/if}
{/each}

<style>
  /* It presses with its middle: a fingertip, not a point. */
  .cursor {
    position: fixed;
    top: 0;
    left: 0;
    z-index: 100;
    pointer-events: none;
    will-change: transform;
  }

  .give {
    transition: transform var(--motion-micro) var(--ease-out);
  }

  .held {
    transform: scale(0.8);
  }

  .pearl {
    position: absolute;
    top: -1.9vh;
    left: -1.9vh;
    width: 3.8vh;
    height: 3.8vh;
    border-radius: 50%;
    background: radial-gradient(circle at 38% 30%, #fff 35%, #dfe4ef);
    box-shadow:
      0 0 0 0.14vh rgb(8 11 22 / 0.36),
      0 0.5vh 1.5vh rgb(0 0 0 / 0.45);
    transform: scale(0.66);
    will-change: transform, opacity;
    transition:
      transform var(--motion-element) var(--ease-out),
      opacity var(--motion-micro) var(--ease-out);
  }

  .own {
    box-shadow:
      0 0 0 0.45vh var(--own),
      0 0 0 0.6vh rgb(8 11 22 / 0.36),
      0 0.5vh 1.5vh rgb(0 0 0 / 0.45);
  }

  /* On something that can be pressed it opens up, and what is under it is seen through. */
  .on {
    transform: scale(1);
    opacity: 0.78;
  }
</style>
