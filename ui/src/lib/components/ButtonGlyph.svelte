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

  /** The keys for each, every one a key cap of its own. */
  const KEYS: Record<Button, string[]> = {
    confirm: ["Enter"],
    back: ["Esc"],
    options: ["Tab"],
    move: ["←", "→"],
    stick: ["←", "↑", "↓", "→"],
    turn: ["Q", "E", "R", "F"],
    zoom: ["+", "−"],
  };
</script>

<!--
  The button of the controller in use, drawn minimal: a solid white shape with
  the symbol cut out. Xbox Series shows A / B, DualSense cross / circle, the
  keyboard its keys. Sized by the surrounding font.
-->
{#if input.device === "keyboard"}
  <span class="keys">
    {#each KEYS[button] as key (key)}<span class="key">{key}</span>{/each}
  </span>
{:else if button === "move"}
  <!-- The pad without arrows: the arms in use (left and right) lit, the rest dim. -->
  <svg class="glyph" viewBox="0 0 24 24" aria-label="Left or right">
    {#if input.device === "playstation"}
      <path class="unused" d="M9.5 2h5v4.5L12 9 9.5 6.5zM9.5 22h5v-4.5L12 15l-2.5 2.5z" />
      <path d="M2 9.5v5h4.5L9 12 6.5 9.5zM22 9.5v5h-4.5L15 12l2.5-2.5z" />
    {:else}
      <path class="unused" d="M8.5 2h7v20h-7z" />
      <path d="M2 8.5h6.5v7H2zM15.5 8.5H22v7h-6.5z" />
    {/if}
  </svg>
{:else if button === "zoom"}
  <!-- Both triggers as seen from the front: the outer top swept round, like the
       real ones under the fingers, named on them. -->
  <svg class="glyph wide" viewBox="0 0 46 24" aria-label="Triggers">
    <mask id={mask}>
      <path
        fill="#fff"
        d="M2.5 23H19.5Q21 23 21 21.5V3.5Q21 1.5 19 1.5H11C5 1.5.5 6 .5 12V21Q.5 23 2.5 23zM43.5 23H26.5Q25 23 25 21.5V3.5Q25 1.5 27 1.5H35C41 1.5 45.5 6 45.5 12V21Q45.5 23 43.5 23z"
      />
      <text class="letter small" x="12" y="15.6">{input.device === "playstation" ? "L2" : "LT"}</text>
      <text class="letter small" x="34" y="15.6">{input.device === "playstation" ? "R2" : "RT"}</text>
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

  .unused {
    opacity: 0.3;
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

  .keys {
    display: inline-flex;
    gap: 0.25em;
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
