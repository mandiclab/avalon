<script lang="ts">
  import { api, imageSources } from "../api";
  import { firstDecoded } from "../images";
  import { backdropSwap, duration } from "../motion";
  import type { Game } from "../types";

  let { game }: { game: Game | null } = $props();

  // The images to cycle through, each as a list of candidate URLs. The game's
  // hero art (or its cover) always comes first, then extra backgrounds once
  // the source has delivered them.
  let slides = $state<string[][]>([]);
  let slide = $state(0);

  // What is on screen. It only changes once the next image is decoded, so the
  // swap animation never waits on the decoder.
  let shown = $state<{ key: string; src: string } | null>(null);

  $effect(() => {
    const target = game;
    slide = 0;
    if (!target) {
      slides = [];
      return;
    }
    const main = [...imageSources(target.artwork.hero), ...imageSources(target.artwork.cover)];
    slides = [main];
    let current = true;
    api
      .gameBackgrounds(target.id)
      .then((images) => {
        if (current) slides = [main, ...imageSources(images).map((src) => [src])];
      })
      .catch(() => {
        // Extra backgrounds are a bonus: without them the hero just stays.
      });
    return () => {
      current = false;
    };
  });

  // Next image every `duration.slide`, back to the hero after the last one.
  $effect(() => {
    const count = slides.length;
    if (count < 2) return;
    const timer = setInterval(() => (slide = (slide + 1) % count), duration.slide);
    return () => clearInterval(timer);
  });

  $effect(() => {
    const target = game;
    const index = slide;
    const sources = slides[index];
    if (!target || !sources) {
      shown = null;
      return;
    }
    let current = true;
    firstDecoded(sources).then((src) => {
      if (!current) return;
      // A broken extra image keeps the current one on screen.
      if (src) shown = { key: `${target.id}:${index}`, src };
      else if (index === 0) shown = null;
    });
    return () => {
      current = false;
    };
  });
</script>

<div class="backdrop">
  <!-- The key block must directly wrap the layer: Svelte only plays a
       transition when its own block is the one being created or destroyed. -->
  {#if shown}
    {#key shown.key}
      <div class="layer" in:backdropSwap={{ leaving: false }} out:backdropSwap={{ leaving: true }}>
        <img class="pan" src={shown.src} alt="" />
      </div>
    {/key}
  {/if}
  <div class="shade"></div>
</div>

<style>
  .backdrop,
  .layer,
  .pan,
  .shade {
    position: absolute;
    inset: 0;
  }

  .backdrop {
    overflow: hidden;
  }

  .layer {
    will-change: transform, opacity;
  }

  /* While a game stays selected its art drifts slowly from left to right and back. */
  .pan {
    width: 100%;
    height: 100%;
    object-fit: cover;
    animation: pan var(--motion-pan) var(--ease-drift) infinite alternate;
    will-change: transform;
  }

  @keyframes pan {
    from {
      transform: scale(1.08) translateX(-3%);
    }
    to {
      transform: scale(1.08) translateX(3%);
    }
  }

  /* Darkens the bottom so the shelf and title stay readable on any art. */
  .shade {
    background: linear-gradient(to top, rgb(0 0 0 / 0.9) 0%, rgb(0 0 0 / 0.45) 38%, rgb(0 0 0 / 0) 65%);
  }
</style>
