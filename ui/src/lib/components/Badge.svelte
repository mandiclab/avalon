<script lang="ts">
  // A white square in the corner of a game, with the Home tile's house (it is on
  // the home row) or a tick (it is on the shelf games are being put on) cut out
  // of it, so the art shows through its line. Putting it on, the square appears,
  // then the sign rises out of its floor into place; taking it off, it sinks back
  // before the square goes. Transforms only. A soft shadow round it, and a
  // darker floor under the cut-out line, keep both in sight on a white cover.
  let { on, mark = "home" }: { on: boolean; mark?: "home" | "tick" } = $props();

  // Each badge's own cut-out (an SVG mask needs an id unique on the page).
  const cutout = $props.id();
</script>

<svg class="badge" class:on viewBox="0 0 24 24" aria-hidden="true">
  <mask id={cutout}>
    <rect width="24" height="24" fill="#fff" />
    <g class="sign">
      <path d={mark === "home" ? "M2 11.5L12 3l10 8.5M5.5 8.5v12h13v-12" : "M2.5 12l6.5 6.5L21.5 5"} transform="translate(12 12.2) scale(0.6) translate(-12 -11.75)" />
    </g>
  </mask>
  <rect width="24" height="24" fill="var(--accent)" mask="url(#{cutout})" />
</svg>

<style>
  .badge {
    position: absolute;
    top: 0;
    right: 0;
    z-index: 3;
    width: 26%;
    height: auto;
    aspect-ratio: 1;
    background: rgb(0 0 0 / 0.6);
    box-shadow: 0 0 1.4vh rgb(0 0 0 / 0.45);
    opacity: 0;
    transform: scale(0.6);
    transform-origin: top right;
    transition:
      opacity var(--motion-element) var(--ease-out) 220ms,
      transform var(--motion-element) var(--ease-out) 220ms;
  }

  .on {
    opacity: 1;
    transform: none;
    transition-delay: 0ms;
  }

  .sign {
    fill: none;
    stroke: #000;
    stroke-width: 1.6;
    stroke-linejoin: miter;
    transform: translateY(3px) scale(0);
    transform-origin: 12px 18px;
    transform-box: view-box;
    transition: transform 220ms var(--ease-in-out);
  }

  .on .sign {
    transform: none;
    transition: transform var(--motion-glide) var(--ease-out) 160ms;
  }
</style>
