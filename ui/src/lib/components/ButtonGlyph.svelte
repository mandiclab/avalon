<script lang="ts" module>
  /** What a hint asks for: the confirm button, the back button, left/right, the
      options button, the left stick (moving freely), the right stick (turning)
      or the triggers (zooming). */
  export type Button = "confirm" | "back" | "move" | "options" | "stick" | "turn" | "zoom";

  // Each glyph's cut-out needs its own mask id on the page.
  let glyphs = 0;
</script>

<script lang="ts">
  import { input } from "../input";

  let { button }: { button: Button } = $props();

  const mask = `glyph-${++glyphs}`;

  const KEYS: Record<Button, string> = {
    confirm: "Enter",
    back: "Esc",
    options: "Tab",
    move: "← →",
    stick: "← ↑ ↓ →",
    turn: "Q E R F",
    zoom: "+ −",
  };
</script>

<!--
  The button of the controller in use, drawn minimal: a solid white shape with
  the symbol cut out. Xbox Series shows A / B, DualSense cross / circle, the
  keyboard its keys. Sized by the surrounding font.
-->
{#if input.device === "keyboard"}
  <span class="key">{KEYS[button]}</span>
{:else if button === "move"}
  <svg class="glyph" viewBox="0 0 24 24" aria-label="Left or right">
    <!-- The pad in white with arrows cut into its left and right arms. -->
    <mask id={mask}>
      <path
        fill="#fff"
        d={input.device === "playstation"
          ? "M9.5 2h5v4.5L12 9 9.5 6.5zM9.5 22h5v-4.5L12 15l-2.5 2.5zM2 9.5v5h4.5L9 12 6.5 9.5zM22 9.5v5h-4.5L15 12l2.5-2.5z"
          : "M8.5 2h7v6.5H22v7h-6.5V22h-7v-6.5H2v-7h6.5z"}
      />
      <path fill="#000" d="M3.6 12l2.6-2v4zM20.4 12l-2.6-2v4z" />
    </mask>
    <rect width="24" height="24" mask="url(#{mask})" />
  </svg>
{:else if button === "zoom"}
  <!-- Both triggers, each sloping outward like the real ones, named on them. -->
  <svg class="glyph wide" viewBox="0 0 46 24" aria-label="Triggers">
    <mask id={mask}>
      <path fill="#fff" d="M0 23V8l6-7h15v22zM25 23V1h15l6 7v15z" />
      <text class="letter small" x="11.5" y="15.8">{input.device === "playstation" ? "L2" : "LT"}</text>
      <text class="letter small" x="34.5" y="15.8">{input.device === "playstation" ? "R2" : "RT"}</text>
    </mask>
    <rect width="46" height="24" mask="url(#{mask})" />
  </svg>
{:else}
  <svg class="glyph" viewBox="0 0 24 24" aria-label={button}>
    <mask id={mask}>
      <circle cx="12" cy="12" r="11" fill="#fff" />
      {#if button === "options"}
        <!-- The menu / options button: three lines, on Xbox and PlayStation alike. -->
        <path d="M7.5 8.5h9M7.5 12h9M7.5 15.5h9" stroke="#000" stroke-width="1.8" />
      {:else if button === "stick" || button === "turn"}
        <!-- A stick seen from above: its cap's rim, and L or R. -->
        <circle cx="12" cy="12" r="7" fill="none" stroke="#000" stroke-width="1.5" />
        <text class="letter small" x="12" y="15.1">{button === "stick" ? "L" : "R"}</text>
      {:else if input.device === "playstation"}
        {#if button === "confirm"}
          <path d="M7.8 7.8l8.4 8.4M16.2 7.8l-8.4 8.4" stroke="#000" stroke-width="2" stroke-linecap="round" />
        {:else}
          <circle cx="12" cy="12" r="4.8" fill="none" stroke="#000" stroke-width="2" />
        {/if}
      {:else}
        <!-- Montserrat, like the rest of Avalon. The baseline sits half a cap
             height below the centre, so the capital is centred exactly. -->
        <text class="letter" x="12" y="17.25">{button === "confirm" ? "A" : "B"}</text>
      {/if}
    </mask>
    <circle cx="12" cy="12" r="11" mask="url(#{mask})" />
  </svg>
{/if}

<style>
  .glyph {
    width: 1.45em;
    height: 1.45em;
    fill: var(--text);
  }

  .wide {
    width: calc(1.45em * 46 / 24);
  }

  .letter {
    fill: #000;
    font-family: "Montserrat Variable", sans-serif;
    font-size: 15px;
    font-weight: 700;
    text-anchor: middle;
  }

  .small {
    font-size: 8.6px;
  }

  .key {
    display: inline-block;
    min-width: 1.45em;
    padding: 0.1em 0.45em;
    background: var(--text);
    color: var(--bg);
    font-size: 0.8em;
    font-weight: 700;
    line-height: 1.3;
    text-align: center;
  }
</style>
