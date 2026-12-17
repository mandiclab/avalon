<script lang="ts" module>
  /** The places of the home row that are not games (and the addons, found in
      Settings), each with its line icon. */
  export type Place = "addons" | "settings" | "library" | "home" | "add" | "friends" | "store" | "wishlist" | "browser" | "media";
</script>

<script lang="ts">
  // The line icon of a place: on its tile in the home row and beside the title
  // of its screen, so both read as the same place. Thin white lines on a 24
  // grid, sharp joins; sized by whoever places it (stroke width: --stroke).
  //
  // On its tile, while chosen (`active`), it shows what the place is for, once
  // and quietly, and comes back to itself when the cursor leaves:
  //   settings: the sliders' knobs glide to new places
  //   library:  two squares swap places, one lifted over the other, like a game
  //             moved on a shelf; then the two below
  //   home:     the house is drawn in one line
  //   add:      the plus is drawn again, from its middle out: the upright
  //             line, then the crossing one
  //   store:    the bag's handle folds over and lies down on its front, which
  //             leaves the bag open
  import BagHandle from "./BagHandle.svelte";

  let { place, active = false }: { place: Place; active?: boolean } = $props();
</script>

<svg class="place {place}" class:active viewBox="0 0 24 24" aria-hidden="true">
  {#if place === "addons"}
    <!-- A puzzle piece: the body is the square, its knobs reach out of it
         (up and right), its holes bite in (down and left). -->
    <path d="M4 6.8h3.9a2.6 2.6 0 0 1 5.2 0H17v3.9a2.6 2.6 0 0 1 0 5.2v3.9h-3.9a2.6 2.6 0 0 0-5.2 0H4v-3.9a2.6 2.6 0 0 0 0-5.2z" />
  {:else if place === "store"}
    <!-- A shopping bag, its round handle hinged on the mouth. -->
    <path d="M4 9h16l-1.5 12h-13z" />
    <BagHandle {active} />
  {:else if place === "wishlist"}
    <!-- A price tag, with the hole for its string. -->
    <path d="M3.5 3.5h8l9 9-8 8-9-9z" />
    <path d="M7 7h1.8v1.8H7z" />
  {:else if place === "browser"}
    <!-- The globe: its edge, one meridian and the equator. -->
    <path d="M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c2.6 2.5 3.9 5.5 3.9 9s-1.3 6.5-3.9 9c-2.6-2.5-3.9-5.5-3.9-9s1.3-6.5 3.9-9z" />
  {:else if place === "media"}
    <!-- A screen with a play sign. -->
    <path d="M2.5 5h19v14h-19zM10 8.8v6.4l5-3.2z" />
  {:else if place === "friends"}
    <!-- Two people, one a step behind the other. -->
    <path d="M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM2.5 20c0-3.6 2.9-6 6.5-6s6.5 2.4 6.5 6M15.5 4.5a3.5 3.5 0 0 1 0 6.3M18 14.3c2 .7 3.5 2.8 3.5 5.7" />
  {:else if place === "settings"}
    <!-- Two sliders, their square knobs set at different places. Each track
         is two lines meeting the knob, so it can glide along. -->
    <path class="track-a left" d="M3 7.5h10" />
    <path class="track-a right" d="M17 7.5h4" />
    <path class="knob-a" d="M13 5.5h4v4h-4z" />
    <path class="track-b left" d="M3 16.5h4" />
    <path class="track-b right" d="M11 16.5h10" />
    <path class="knob-b" d="M7 14.5h4v4H7z" />
  {:else if place === "library"}
    <rect class="tl" x="3.5" y="3.5" width="7" height="7" />
    <rect class="tr" x="13.5" y="3.5" width="7" height="7" />
    <rect class="bl" x="3.5" y="13.5" width="7" height="7" />
    <rect class="br" x="13.5" y="13.5" width="7" height="7" />
  {:else if place === "home"}
    <path class="house" pathLength="1" d="M2 11.5L12 3l10 8.5M5.5 8.5v12h13v-12" />
  {:else}
    <!-- Four arms out of the middle, so it can be drawn from there. -->
    {#each ["M12 12V4", "M12 12v8"] as d (d)}<path class="upright" pathLength="1" {d} />{/each}
    {#each ["M12 12H4", "M12 12h8"] as d (d)}<path class="crossing" pathLength="1" {d} />{/each}
  {/if}
</svg>

<style>
  .place {
    display: block;
    width: 100%;
    height: 100%;
    overflow: visible;
    fill: none;
    stroke: var(--text);
    stroke-width: var(--stroke, 1);
    stroke-linejoin: miter;
  }

  /* Every moving part turns and scales around points of the 24 grid. */
  .place * {
    transform-box: view-box;
  }

  /* Settings: the knobs glide, their tracks stretching and shrinking with them. */
  .knob-a,
  .knob-b,
  .left,
  .right {
    transition: transform 900ms var(--ease-glide);
  }

  .track-a.left,
  .track-b.left {
    transform-origin: 3px 0;
  }

  .track-a.right,
  .track-b.right {
    transform-origin: 21px 0;
  }

  .active .knob-a {
    transform: translateX(-8px);
  }

  .active .track-a.left {
    transform: scaleX(0.2);
  }

  .active .track-a.right {
    transform: scaleX(3);
  }

  .active .knob-b {
    transform: translateX(8px);
    transition-delay: 120ms;
  }

  .active .track-b.left {
    transform: scaleX(3);
    transition-delay: 120ms;
  }

  .active .track-b.right {
    transform: scaleX(0.2);
    transition-delay: 120ms;
  }

  /* Library: the upper squares swap (the left one lifted over the right),
     then the lower ones; the picture ends as it began. */
  .active .tl {
    animation: lift-right 900ms var(--ease-in-out) 150ms both;
  }

  .active .tr {
    animation: slide-left 900ms var(--ease-in-out) 150ms both;
  }

  .active .bl {
    animation: lift-right 900ms var(--ease-in-out) 450ms both;
  }

  .active .br {
    animation: slide-left 900ms var(--ease-in-out) 450ms both;
  }

  @keyframes lift-right {
    20% {
      transform: translateY(-2px);
    }
    80% {
      transform: translate(10px, -2px);
    }
    to {
      transform: translateX(10px);
    }
  }

  @keyframes slide-left {
    to {
      transform: translateX(-10px);
    }
  }

  /* Home: the house drawn in one stroke. */
  .active .house {
    stroke-dasharray: 1;
    animation: draw 1100ms var(--ease-in-out) 120ms both;
  }

  @keyframes draw {
    from {
      stroke-dashoffset: 1;
    }
    to {
      stroke-dashoffset: 0;
    }
  }

  /* Add games: the plus drawn again from its middle, in lines like the house:
     the upright arms out both ways, then the crossing ones. Drawn, not
     scaled, so the lines stay as sharp as they are at rest. */
  .active .upright,
  .active .crossing {
    stroke-dasharray: 1;
  }

  .active .upright {
    animation: draw 650ms var(--ease-in-out) 120ms both;
  }

  .active .crossing {
    animation: draw 650ms var(--ease-in-out) 320ms both;
  }
</style>
