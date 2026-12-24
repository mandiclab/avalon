<script lang="ts" module>
  /** What a hint asks for: the confirm button, the back button, left/right, the
      options button, the left stick (moving freely), the right stick (turning, or how loud it is),
      both sticks, or the triggers (zooming). */
  export type Button = "confirm" | "back" | "move" | "options" | "stick" | "turn" | "zoom" | "pause" | "bumpers" | "media" | "previous" | "next" | "continue" | "volume" | "sticks" | "loudness";

  // Each glyph's cut-out needs its own mask id on the page.
  let glyphs = 0;
</script>

<script lang="ts">
  import { input } from "../input";
  import { say } from "../lang";

  let { button }: { button: Button } = $props();

  const mask = `glyph-${++glyphs}`;

  // Keys whose symbol is drawn (in avalon's thin lines, on a 24 grid) rather
  // than written: the arrows, Enter, Tab, the page keys, Space, plus and minus.
  const SYMBOLS = {
    left: "M18 12H6.5M11 7.5 6.5 12l4.5 4.5",
    right: "M6 12h11.5M13 7.5l4.5 4.5-4.5 4.5",
    up: "M12 18V6.5M7.5 11 12 6.5l4.5 4.5",
    down: "M12 6v11.5M7.5 13l4.5 4.5 4.5-4.5",
    enter: "M17.5 6v7H7M10.5 9.5 7 13l3.5 3.5",
    tab: "M5 12h11M12.5 8.5 16 12l-3.5 3.5M19 7.5v9",
    pageUp: "M7 5.5h10M12 19V9.5M8 13.5l4-4 4 4",
    pageDown: "M7 18.5h10M12 5v9.5M8 10.5l4 4 4-4",
    plus: "M12 6v12M6 12h12",
    minus: "M6 12h12",
    // Wide, as the bar is.
    space: "M14 10v4.5h20V10",
  };
  type Symbol = keyof typeof SYMBOLS;
  /** A key cap: its drawn symbol, or its name written (Esc, letters). */
  type Key = { symbol: Symbol } | { text: string };
  const draw = (symbol: Symbol): Key => ({ symbol });
  const write = (text: string): Key => ({ text });

  /** The keys for each, every one a key cap of its own. */
  const KEYS: Record<Button, Key[]> = {
    confirm: [draw("enter")],
    back: [write("Esc")],
    options: [draw("tab")],
    move: [draw("left"), draw("right")],
    stick: [draw("left"), draw("up"), draw("down"), draw("right")],
    turn: ["Q", "E", "R", "F"].map(write),
    zoom: [draw("plus"), draw("minus")],
    pause: [draw("space")],
    bumpers: [draw("pageUp"), draw("pageDown")],
    media: [write("M")],
    previous: [draw("pageUp")],
    next: [draw("pageDown")],
    continue: [write("C")],
    volume: [draw("up"), draw("down")],
    loudness: [draw("minus"), draw("plus")],
    sticks: [draw("left"), draw("up"), draw("down"), draw("right")],
  };
</script>

<!--
  The button of the controller in use, drawn minimal: a solid white shape with
  the symbol cut out. Xbox Series shows A / B, DualSense cross / circle, the
  keyboard its keys. Sized by the surrounding font.
-->
{#if input.device === "keyboard"}
  <span class="keys">
    {#each KEYS[button] as key, k (k)}
      {#if "symbol" in key}
        {@const wide = key.symbol === "space"}
        <span class="key drawn" class:wide><svg viewBox="0 0 {wide ? 48 : 24} 24" aria-label={key.symbol}><path d={SYMBOLS[key.symbol]} /></svg></span>
      {:else}
        <span class="key">{key.text}</span>
      {/if}
    {/each}
  </span>
{:else if button === "move"}
  <!-- The pad without arrows: the arms in use (left and right) lit, the rest dim. -->
  <svg class="glyph" viewBox="0 0 24 24" aria-label={say.buttons.leftOrRight}>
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
  <svg class="glyph" viewBox="0 0 24 24" aria-label={say.buttons.upOrDown}>
    {#if input.device === "playstation"}
      <path class="unused" d="M2 9.5v5h4.5L9 12 6.5 9.5zM22 9.5v5h-4.5L15 12l2.5-2.5z" />
      <path d="M9.5 2h5v4.5L12 9 9.5 6.5zM9.5 22h5v-4.5L12 15l-2.5 2.5z" />
    {:else}
      <path class="unused" d="M2 8.5h20v7H2z" />
      <path d="M8.5 2h7v6.5h-7zM8.5 15.5h7V22h-7z" />
    {/if}
  </svg>
{:else if button === "sticks"}
  <!-- Both sticks seen from above. -->
  <svg class="glyph wide" viewBox="0 0 46 24" aria-label={say.buttons.sticks}>
    <mask id={mask}>
      <circle cx="11.5" cy="12" r="11" fill="#fff" />
      <circle cx="34.5" cy="12" r="11" fill="#fff" />
      <circle cx="11.5" cy="12" r="7" fill="none" stroke="#000" stroke-width="1.5" />
      <circle cx="34.5" cy="12" r="7" fill="none" stroke="#000" stroke-width="1.5" />
      <text class="letter small" x="11.5" y="15.1">L</text>
      <text class="letter small" x="34.5" y="15.1">R</text>
    </mask>
    <rect width="46" height="24" mask="url(#{mask})" />
  </svg>
{:else if button === "zoom"}
  <!-- Both triggers as seen from the front: the outer top swept round, like the
       real ones under the fingers, named on them. -->
  <svg class="glyph wide" viewBox="0 0 46 24" aria-label={say.buttons.triggers}>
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
  <svg class="glyph wide" viewBox="0 0 46 24" aria-label={say.buttons.bumpers}>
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
      {:else if button === "stick" || button === "turn" || button === "loudness"}
        <!-- A stick seen from above: its cap's rim, and L or R. -->
        <circle cx="12" cy="12" r="7" fill="none" stroke="#000" stroke-width="1.5" />
        <text class="letter small" x="12" y="15.1">{button === "stick" ? "L" : "R"}</text>
      {:else if input.device === "playstation"}
        {#if button === "confirm"}
          <path d="M7.8 7.8l8.4 8.4M16.2 7.8l-8.4 8.4" stroke="#000" stroke-width="2" stroke-linecap="round" />
        {:else if button === "pause"}
          <path d="M7.8 7.8h8.4v8.4H7.8z" fill="none" stroke="#000" stroke-width="2" />
        {:else if button === "continue"}
          <path d="M12 6.6l5.4 9.2H6.6z" fill="none" stroke="#000" stroke-width="2" stroke-linejoin="round" />
        {:else}
          <!-- The largest of the four, as on the pad: a small one is taken for a dot. -->
          <circle cx="12" cy="12" r="6.2" fill="none" stroke="#000" stroke-width="2" />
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
    align-items: center;
    gap: 0.25em;
    vertical-align: middle;
  }

  /* Every cap the same height, square at the least; the written ones as wide as their name. */
  .key {
    display: inline-grid;
    place-items: center;
    box-sizing: border-box;
    min-width: 1.5em;
    height: 1.5em;
    padding: 0 0.4em;
    background: var(--text);
    color: var(--bg);
    font-size: 0.8em;
    font-weight: 700;
    line-height: 1;
  }

  /* A drawn symbol, in the cap's dark like the written ones. */
  .key.drawn {
    padding: 0;
  }

  .key.drawn svg {
    width: 1.25em;
    height: 1.25em;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: square;
    stroke-linejoin: miter;
  }

  .key.drawn.wide {
    padding: 0 0.3em;
  }

  .key.drawn.wide svg {
    width: 2.5em;
  }
</style>
