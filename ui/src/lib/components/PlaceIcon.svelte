<script lang="ts" module>
  /** The places of the home row that are not games, each with its line icon. */
  export type Place = "addons" | "settings" | "library" | "home" | "add";

  /** Pieces that lock onto the icon's own at most: a square of four in all. */
  const MOST_ADDONS = 3;
  /** With no addons, this many come to show how it works, and go again. */
  const DEMO_PIECES = 2;

  // The icon's own piece and the three that lock onto it, each its own shape
  // like real pieces: the icon's has knobs up and right and holes down and
  // left; where two meet, one has the knob and the other the hole, and the
  // outer edges have knobs and holes too, so more could always lock on. The
  // icon's piece is the bottom left of a square of four.
  // Edges in order top, right, bottom, left: 1 a knob out, -1 a hole. In the
  // order they come: the icon's piece, then right of it, then the two above.
  const CELL = 13;
  const KNOB = 2.6;
  const PIECES = [
    { x: 4, y: 6.8, edges: [1, 1, -1, -1], from: [0, 0] },
    { x: 17, y: 6.8, edges: [-1, -1, 1, -1], from: [7, 3] },
    { x: 4, y: -6.2, edges: [-1, -1, -1, 1], from: [-6, -6] },
    { x: 17, y: -6.2, edges: [1, -1, 1, 1], from: [7, -6] },
  ];

  /** A piece's outline, drawn clockwise; a knob bulges out, a hole bites in. */
  function piecePath({ x, y, edges }: (typeof PIECES)[number]): string {
    const ways = [
      [1, 0],
      [0, 1],
      [-1, 0],
      [0, -1],
    ];
    const straight = CELL / 2 - KNOB;
    const sides = edges.map((edge, side) => {
      const [dx, dy] = ways[side];
      if (edge === 0) return `l${dx * CELL} ${dy * CELL}`;
      const sweep = edge > 0 ? 1 : 0;
      return (
        `l${dx * straight} ${dy * straight}` +
        `a${KNOB} ${KNOB} 0 0 ${sweep} ${dx * 2 * KNOB} ${dy * 2 * KNOB}` +
        `l${dx * straight} ${dy * straight}`
      );
    });
    return `M${x} ${y}${sides.join("")}z`;
  }

  const PIECE_PATHS = PIECES.map(piecePath);
</script>

<script lang="ts">
  // The line icon of a place: on its tile in the home row and beside the title
  // of its screen, so both read as the same place. Thin white lines on a 24
  // grid, sharp joins; sized by whoever places it (stroke width: --stroke).
  //
  // On its tile, while chosen (`active`), it shows what the place is for, once
  // and quietly, and comes back to itself when the cursor leaves:
  //   addons:   the icon's piece stays as it is and one piece per installed
  //             addon (`pieces`, up to three) glides in and locks on: white
  //             for an addon switched on (`on`), grey for one switched off.
  //             With no addons, two grey ones come to show how, then go
  //   settings: the sliders' knobs glide to new places
  //   library:  two squares swap places, one lifted over the other, like a game
  //             moved on a shelf; then the two below
  //   home:     the house is drawn in one line
  //   add:      the plus is drawn again, from its middle out: the upright
  //             line, then the crossing one
  let { place, active = false, pieces = 0, on = 0 }: { place: Place; active?: boolean; pieces?: number; on?: number } = $props();

  const demo = $derived(pieces === 0);
  /** The pieces drawn: the icon's own, then those that lock on. */
  const shown = $derived(1 + (demo ? DEMO_PIECES : Math.min(pieces, MOST_ADDONS)));
</script>

<svg class="place {place}" class:active viewBox="0 0 24 24" aria-hidden="true">
  {#if place === "addons"}
    <!-- A puzzle piece: the body is the square, its knobs reach out of it.
         Chosen, it stays as it is and the others come and lock onto it. -->
    <g class="pieces" class:demo>
      {#each PIECE_PATHS.slice(0, shown) as d, i (i)}
        <!-- Switched-on addons first (white), then switched-off ones (grey). -->
        <g
          class="piece"
          class:own={i === 0}
          class:off={i > 0 && (demo || i > on)}
          style:--from-x="{PIECES[i].from[0]}px"
          style:--from-y="{PIECES[i].from[1]}px"
          style:--i={i}
        >
          <path {d} />
        </g>
      {/each}
    </g>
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

  /* Addons. Leaving: the pieces that came part and fade at once. */
  .piece:not(.own) {
    opacity: 0;
    transform: translate(var(--from-x), var(--from-y));
    transition:
      opacity var(--motion-micro) var(--ease-out),
      transform var(--motion-element) var(--ease-out);
  }

  /* A piece for an addon switched off, or a demo piece: grey. */
  .piece.off path {
    opacity: 0.4;
  }

  /* Arriving: the icon's piece stays where it is, the others glide in one
     after another and lock onto it. */
  .active .piece:not(.own) {
    opacity: 1;
    transform: none;
    transition:
      opacity var(--motion-element) var(--ease-out) calc(120ms + var(--i) * 110ms),
      transform 700ms var(--ease-glide) calc(120ms + var(--i) * 110ms);
  }

  /* No addons: the grey ones come, lock on for a moment to show how, and go. */
  .active .demo .piece:not(.own) {
    animation: demo 2600ms var(--ease-in-out) calc(120ms + var(--i) * 110ms) both;
  }

  @keyframes demo {
    from {
      opacity: 0;
      transform: translate(var(--from-x), var(--from-y));
    }
    30% {
      opacity: 1;
      transform: none;
    }
    72% {
      opacity: 1;
    }
    to {
      opacity: 0;
      transform: none;
    }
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
