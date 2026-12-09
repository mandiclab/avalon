<script lang="ts" module>
  /** What a hint asks for: the confirm button, the back button, or left/right. */
  export type Button = "confirm" | "back" | "move";

  // Each glyph's cut-out needs its own mask id on the page.
  let glyphs = 0;

  // Letters as shapes, centred on (12, 12), so they sit exactly in the middle
  // of the circle whatever the font. Inner holes use the even-odd rule.
  const LETTER_A = "M12 5.6 16.8 18h-2.5l-1-2.8h-2.6l-1 2.8H7.2zM12 9.2l-1.6 4.2h3.2z";
  const LETTER_B =
    "M8.4 6h4.5a3 3 0 0 1 1.9 5.3 3.2 3.2 0 0 1-1.7 6.7H8.4zM10.7 8v2.9h2a1.45 1.45 0 0 0 0-2.9zm0 4.9V16h2.3a1.55 1.55 0 0 0 0-3.1z";
</script>

<script lang="ts">
  import { input } from "../input";

  let { button }: { button: Button } = $props();

  const mask = `glyph-${++glyphs}`;
</script>

<!--
  The button of the controller in use, drawn minimal: a solid white shape with
  the symbol cut out. Xbox Series shows A / B, DualSense cross / circle, the
  keyboard its keys. Sized by the surrounding font.
-->
{#if input.device === "keyboard"}
  <span class="key">{button === "confirm" ? "Enter" : button === "back" ? "Esc" : "← →"}</span>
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
{:else}
  <svg class="glyph" viewBox="0 0 24 24" aria-label={button}>
    <mask id={mask}>
      <circle cx="12" cy="12" r="11" fill="#fff" />
      {#if input.device === "playstation"}
        {#if button === "confirm"}
          <path d="M7.8 7.8l8.4 8.4M16.2 7.8l-8.4 8.4" stroke="#000" stroke-width="2" stroke-linecap="round" />
        {:else}
          <circle cx="12" cy="12" r="4.8" fill="none" stroke="#000" stroke-width="2" />
        {/if}
      {:else}
        <path d={button === "confirm" ? LETTER_A : LETTER_B} fill="#000" fill-rule="evenodd" />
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
