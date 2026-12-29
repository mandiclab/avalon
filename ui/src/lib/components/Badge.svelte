<script lang="ts">
  import HomeMark from "./HomeMark.svelte";

  // The sign in the corner of a game: the house (it is on the home row) or a tick
  // (it is on the shelf games are being put on). It stands on the art itself, in
  // a soft shade that keeps it in sight on a white cover. Putting it on, it
  // rises into place and the house unfolds its other side; taking it off, that
  // side folds back as it goes. Transforms and opacity only.
  let { on, mark = "home" }: { on: boolean; mark?: "home" | "tick" } = $props();
</script>

<div class="badge" class:on aria-hidden="true">
  <div class="sign">
    {#if mark === "home"}
      <HomeMark {on} />
    {:else}
      <svg viewBox="0 0 24 24"><path d="M1.5 12.6L4.2 9.9L9.6 15.3L20.1 4.8L22.8 7.5L9.6 20.7z" /></svg>
    {/if}
  </div>
</div>

<style>
  .badge {
    position: absolute;
    top: 0;
    right: 0;
    z-index: 3;
    width: 54%;
    aspect-ratio: 1;
    background: radial-gradient(
      circle at 78% 22%,
      rgb(8 10 18 / 0.62),
      rgb(8 10 18 / 0.5) 22%,
      rgb(8 10 18 / 0.2) 46%,
      rgb(8 10 18 / 0.05) 62%,
      transparent 74%
    );
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out) 120ms;
  }

  .on {
    opacity: 1;
    transition-delay: 0ms;
  }

  .sign {
    position: absolute;
    top: 11%;
    right: 11%;
    width: 34%;
    aspect-ratio: 1;
    transform: translateY(18%);
    transition: transform var(--motion-element) var(--ease-out) 120ms;
  }

  .on .sign {
    transform: none;
    transition: transform var(--motion-glide) var(--ease-out);
  }

  svg {
    display: block;
    fill: var(--accent);
  }
</style>
