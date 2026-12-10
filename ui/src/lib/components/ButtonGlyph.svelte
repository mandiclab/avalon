<script lang="ts" module>
  /** What a hint asks for: the confirm button, the back button, left/right, the
      options button, the left stick (moving freely), the right stick (turning)
      or the triggers (zooming). */
  export type Button = "confirm" | "back" | "move" | "options" | "stick" | "turn" | "zoom" | "pause" | "bumpers" | "media" | "previous" | "next" | "continue" | "volume";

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
    pause: ["Space"],
    bumpers: ["PgUp", "PgDn"],
    media: ["M"],
    previous: ["PgUp"],
    next: ["PgDn"],
    continue: ["C"],
    volume: ["↑", "↓"],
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
{:else if button === "volume"}
  <!-- The pad again, up and down lit. -->
  <svg class="glyph" viewBox="0 0 24 24" aria-label="Up or down">
    {#if input.device === "playstation"}
      <path class="unused" d="M2 9.5v5h4.5L9 12 6.5 9.5zM22 9.5v5h-4.5L15 12l2.5-2.5z" />
      <path d="M9.5 2h5v4.5L12 9 9.5 6.5zM9.5 22h5v-4.5L12 15l-2.5 2.5z" />
    {:else}
      <path class="unused" d="M2 8.5h20v7H2z" />
      <path d="M8.5 2h7v6.5h-7zM8.5 15.5h7V22h-7z" />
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
{:else if button === "previous" || button === "next"}
  <!-- One bumper from the front, its outer end swept round, the inner corners eased a little. -->
  <svg class="glyph" viewBox="0 0 24 24" aria-label={button === "previous" ? "LB" : "RB"}>
    <mask id={mask}>
      <path
        fill="#fff"
        d={button === "previous"
          ? "M8 5.5H21Q23 5.5 23 7.5v9Q23 18.5 21 18.5H4.5Q1 18.5 1 15v-2.5C1 8.5 3.5 5.5 8 5.5z"
          : "M16 5.5H3Q1 5.5 1 7.5v9Q1 18.5 3 18.5h16.5q3.5 0 3.5-3.5v-2.5c0-4-2.5-7-7-7z"}
      />
      <text class="letter small" x="12" y="15.1">
        {input.device === "playstation" ? (button === "previous" ? "L1" : "R1") : button === "previous" ? "LB" : "RB"}
      </text>
    </mask>
    <rect width="24" height="24" mask="url(#{mask})" />
  </svg>
{:else if button === "bumpers"}
  <!-- Both bumpers from the front: long and low, the outer ends swept round, the inner corners eased a little. -->
  <svg class="glyph wide" viewBox="0 0 46 24" aria-label="Bumpers">
    <mask id={mask}>
      <path
        fill="#fff"
        d="M8 5.5H19Q21 5.5 21 7.5v9Q21 18.5 19 18.5H4.5Q1 18.5 1 15v-2.5C1 8.5 3.5 5.5 8 5.5zM38 5.5H27Q25 5.5 25 7.5v9Q25 18.5 27 18.5h14.5q3.5 0 3.5-3.5v-2.5c0-4-2.5-7-7-7z"
      />
      <text class="letter small" x="12" y="15.1">{input.device === "playstation" ? "L1" : "LB"}</text>
      <text class="letter small" x="34" y="15.1">{input.device === "playstation" ? "R1" : "RB"}</text>
    </mask>
    <rect width="46" height="24" mask="url(#{mask})" />
  </svg>
{:else}
  <svg class="glyph" viewBox="0 0 24 24" aria-label={button}>
    <mask id={mask}>
      <circle cx="12" cy="12" r="11" fill="#fff" />
      {#if button === "media"}
        {#if input.device === "playstation"}
          <!-- Create: three short rays from a point, as printed beside the pad. -->
          <path d="M12 9.2V6.5M9.6 10.6 7.3 9.2M14.4 10.6l2.3-1.4" stroke="#000" stroke-width="1.6" stroke-linecap="round" />
          <circle cx="12" cy="14" r="2.6" fill="#000" />
        {:else}
          <!-- View: two windows, one over the other. -->
          <path d="M9.5 7.5h7v6h-7zM7.5 10.5h7v6h-7z" fill="none" stroke="#000" stroke-width="1.5" />
        {/if}
      {:else if button === "options"}
        <!-- The menu / options button: three lines, on Xbox and PlayStation alike. -->
        <path d="M7.5 8.5h9M7.5 12h9M7.5 15.5h9" stroke="#000" stroke-width="1.8" />
      {:else if button === "stick" || button === "turn"}
        <!-- A stick seen from above: its cap's rim, and L or R. -->
        <circle cx="12" cy="12" r="7" fill="none" stroke="#000" stroke-width="1.5" />
        <text class="letter small" x="12" y="15.1">{button === "stick" ? "L" : "R"}</text>
      {:else if input.device === "playstation"}
        {#if button === "confirm"}
          <path d="M7.8 7.8l8.4 8.4M16.2 7.8l-8.4 8.4" stroke="#000" stroke-width="2" stroke-linecap="round" />
        {:else if button === "pause"}
          <path d="M8 8h8v8H8z" fill="none" stroke="#000" stroke-width="2" />
        {:else if button === "continue"}
          <path d="M12 7l5 8.5H7z" fill="none" stroke="#000" stroke-width="2" stroke-linejoin="round" />
        {:else}
          <circle cx="12" cy="12" r="4.8" fill="none" stroke="#000" stroke-width="2" />
        {/if}
      {:else}
        <!-- Montserrat, like the rest of Avalon. The baseline sits half a cap
             height below the centre, so the capital is centred exactly. -->
        <text class="letter" x="12" y="17.25">{button === "confirm" ? "A" : button === "pause" ? "X" : button === "continue" ? "Y" : "B"}</text>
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
