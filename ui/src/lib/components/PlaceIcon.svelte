<script lang="ts" module>
  /** The places of the home row that are not games (and the addons, found in
      Settings), each with its line icon. */
  export type Place = "addons" | "settings" | "library" | "home" | "add" | "store" | "wishlist" | "browser" | "media" | "search" | "trophies" | "downloads";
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
  //   browser:  the globe turns half a turn and comes to rest
  //   media:    the clapperboard's arm is lifted and comes down
  //   store:    the shop's shutter rolls up, and there stands a game
  //   trophies: a glint at the cup's edge
  //   add:      the plus reaches out and turns a quarter, to a plus again
  import Clapper from "./Clapper.svelte";
  import Globe from "./Globe.svelte";
  import ShopFront from "./ShopFront.svelte";

  interface Props {
    place: Place;
    active?: boolean;
  }

  let { place, active = false }: Props = $props();
</script>

<svg class="place {place}" class:active viewBox="0 0 24 24" aria-hidden="true">
  {#if place === "addons"}
    <!-- A puzzle piece: the body is the square, its knobs reach out of it
         (up and right), its holes bite in (down and left). -->
    <path d="M4 6.8h3.9a2.6 2.6 0 0 1 5.2 0H17v3.9a2.6 2.6 0 0 1 0 5.2v3.9h-3.9a2.6 2.6 0 0 0-5.2 0H4v-3.9a2.6 2.6 0 0 0 0-5.2z" />
  {:else if place === "store"}
    <ShopFront {active} />
  {:else if place === "wishlist"}
    <!-- A price tag, with the hole for its string. -->
    <path d="M3.5 3.5h8l9 9-8 8-9-9z" />
    <path d="M7 7h1.8v1.8H7z" />
  {:else if place === "search"}
    <path d="M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.3 15.3L21 21" />
  {:else if place === "trophies"}
    <!-- A cup with its two handles; the glint is seen only as it passes. -->
    <path d="M6.5 7.5h11v2.2c0 3-2 5.1-4.4 5.6v2.2c0 1.1.6 1.8 1.7 1.8h1.4v2.2H7.8v-2.2h1.4c1.1 0 1.7-.7 1.7-1.8v-2.2C8.5 14.8 6.5 12.7 6.5 9.7z" />
    <path d="M6.5 9H3.2c.1 2.7 1.5 4.3 4.3 4.7M17.5 9h3.3c-.1 2.7-1.5 4.3-4.3 4.7" />
    <path class="glint" d="M20.5 0l.75 3.25L24.5 4l-3.25.75L20.5 8l-.75-3.25L16.5 4l3.25-.75z" />
  {:else if place === "downloads"}
    <!-- An arrow down, onto a tray. -->
    <path d="M12 3v12M7 10.5l5 5 5-5M3.5 16v4.5h17V16" />
  {:else if place === "browser"}
    <Globe {active} />
  {:else if place === "media"}
    <Clapper {active} />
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
    <path class="across" d="M5 12h14" />
    <path class="down" d="M12 5v14" />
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

  /* Trophies: the glint flares up turning a little, then fades as it keeps turning. */
  .glint {
    fill: var(--text);
    stroke: none;
    opacity: 0;
    transform-origin: 20.5px 4px;
  }

  .active .glint {
    animation: glint 1400ms var(--ease-in-out) 200ms both;
  }

  @keyframes glint {
    0% {
      opacity: 0;
      transform: scale(0.2) rotate(-40deg);
    }
    40% {
      opacity: 1;
      transform: none;
    }
    100% {
      opacity: 0;
      transform: scale(0.5) rotate(35deg);
    }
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

  /* Add: each arm grows along itself only, so its line stays as fine. */
  .add,
  .across,
  .down {
    transition: transform 900ms var(--ease-glide);
  }

  .across,
  .down {
    transform-origin: 12px 12px;
  }

  .add.active {
    transform: rotate(90deg);
  }

  .active .across {
    transform: scaleX(1.4);
  }

  .active .down {
    transform: scaleY(1.4);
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
</style>
