<script lang="ts" module>
  /** What a hint asks for: the confirm button, the back button, or left/right. */
  export type Button = "confirm" | "back" | "move";
</script>

<script lang="ts">
  import { input } from "../input";

  let { button }: { button: Button } = $props();
</script>

<!--
  The button as it looks on the controller in use: Xbox Series (colored letters),
  DualSense (cross / circle) or the keyboard. Drawn here, sized by the font.
-->
{#if input.device === "keyboard"}
  <span class="key">{button === "confirm" ? "Enter" : button === "back" ? "Esc" : "← →"}</span>
{:else if button === "move"}
  <svg class="glyph" viewBox="0 0 24 24" aria-label="D-pad left or right">
    {#if input.device === "playstation"}
      <!-- DualSense: four separate arrow buttons. -->
      <path class="pad" d="M9.5 2h5v4.5L12 9 9.5 6.5zM9.5 22h5v-4.5L12 15l-2.5 2.5z" />
      <path class="lit" d="M2 9.5v5h4.5L9 12 6.5 9.5zM22 9.5v5h-4.5L15 12l2.5-2.5z" />
    {:else}
      <!-- Xbox: one cross-shaped pad. -->
      <path class="pad" d="M8.5 2h7v6.5h-7zM8.5 15.5h7V22h-7zM8.5 8.5h7v7h-7z" />
      <path class="lit" d="M2 8.5h6.5v7H2zM15.5 8.5H22v7h-6.5z" />
    {/if}
  </svg>
{:else}
  <svg class="glyph" viewBox="0 0 24 24" aria-label={button}>
    <circle class="face" cx="12" cy="12" r="11" />
    {#if input.device === "playstation"}
      {#if button === "confirm"}
        <path class="symbol" d="M7.5 7.5l9 9M16.5 7.5l-9 9" />
      {:else}
        <circle class="symbol" cx="12" cy="12" r="5" />
      {/if}
    {:else}
      <text class="letter {button}" x="12" y="12.5">{button === "confirm" ? "A" : "B"}</text>
    {/if}
  </svg>
{/if}

<style>
  .glyph {
    width: 1.45em;
    height: 1.45em;
    vertical-align: -0.38em;
    overflow: visible;
  }

  .face {
    fill: #161616;
    stroke: rgb(255 255 255 / 0.35);
    stroke-width: 0.8;
  }

  .letter {
    font-size: 13px;
    font-weight: 700;
    text-anchor: middle;
    dominant-baseline: central;
  }

  /* Xbox Series face button colors. */
  .letter.confirm {
    fill: #4fbf3a;
  }

  .letter.back {
    fill: #e5332a;
  }

  /* DualSense symbols are light grey line art. */
  .symbol {
    fill: none;
    stroke: #d9dde3;
    stroke-width: 1.8;
    stroke-linecap: round;
  }

  .pad {
    fill: #161616;
    stroke: rgb(255 255 255 / 0.35);
    stroke-width: 0.6;
  }

  .lit {
    fill: var(--text);
  }

  .key {
    display: inline-block;
    min-width: 1.45em;
    padding: 0.1em 0.45em;
    border: 0.1em solid rgb(255 255 255 / 0.55);
    background: #161616;
    font-size: 0.8em;
    font-weight: 600;
    line-height: 1.3;
    text-align: center;
    vertical-align: 0.1em;
  }
</style>
