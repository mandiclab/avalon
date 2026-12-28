<script lang="ts">
  import { PADS, type PadKind } from "./padShapes";

  // A controller from the front, in thin lines: a DualSense, its light on both sides
  // of the touchpad, or an Xbox one, whose light is round its main button. As wide as what it is
  // put in. What comes and goes on it has a picture of its own over the rest, so
  // only opacity ever moves.
  interface Props {
    kind: PadKind;
    /** Its light: out, blinking as while it is being paired, or on. */
    light: "out" | "blinks" | "on";
    /** What it shines in (a CSS colour). */
    colour: string;
    /** The white lights under the touchpad, from the left (0 to 1); none: not a word of them. */
    row?: number[];
    /** The buttons it is paired with call for a finger. */
    asks?: boolean;
  }

  let { kind, light, colour, row = [], asks = false }: Props = $props();
  const shape = $derived(PADS[kind]);
</script>

<div class="pad {light}" style:--light={colour}>
  <i></i>
  <svg viewBox="-1 2 162 114" aria-hidden="true">
    <path class="body" d={shape.bumpers} /><path class="body" d={shape.body} />
    {#if kind === "playstation"}
      <!-- Also the speaker and the microphone's button. -->
      <path class="seam" d="{shape.seams}M76.5 67.4h7" />
      <path class="holes" d="M71 48.4h18.1M72.8 51.4h14.5" />
      <path class="part" d={shape.touchpad} />
      {#each [-1, 1] as side (side)}
        <rect class="part" x="-2" y="-3.8" width="4" height="7.6" rx="2" transform="translate({80 + side * 36.8} 19.2) rotate({side * 11})" />
      {/each}
      {#each [0, 90, 180, 270] as turn (turn)}
        <path class="part" transform="translate({shape.cross.join()}) rotate({turn})" d="M-4.6-11.2q.2-2.4 2.6-2.6a22 22 0 0 1 4 0q2.4.2 2.6 2.6l.2 3.4q0 1.6-1 2.7l-2.8 2.4q-1 .9-2 0l-2.8-2.4q-1-1.1-1-2.7z" />
      {/each}
    {:else}
      <!-- One disc: the cross goes to its edge, and four lower facets fill the corners between the arms. -->
      <g transform="translate({shape.cross.join()})">
        <path
          class="part"
          d="M-3.9-10.5q0-.7 1.1-.8a11.6 11.6 0 0 1 5.6 0q1.1.1 1.1.8a11.2 11.2 0 0 1 6.6 6.6q.7 0 .8 1.1a11.6 11.6 0 0 1 0 5.6q-.1 1.1-.8 1.1a11.2 11.2 0 0 1-6.6 6.6q0 .7-1.1.8a11.6 11.6 0 0 1-5.6 0q-1.1-.1-1.1-.8a11.2 11.2 0 0 1-6.6-6.6q-.7 0-.8-1.1a11.6 11.6 0 0 1 0-5.6q.1-1.1.8-1.1a11.2 11.2 0 0 1 6.6-6.6zv6.6h-6.6M3.9-10.5v6.6h6.6M10.5 3.9h-6.6v6.6M-3.9 10.5v-6.6h-6.6"
        />
        <path class="seam" d="M-3.2-3.9h6.4M3.9-3.2v6.4M3.2 3.9h-6.4M-3.9 3.2v-6.4" />
      </g>
      <circle class="part" cx="69.2" cy="36.4" r="2.9" /><circle class="part" cx="90.8" cy="36.4" r="2.9" />
      <rect class="part" x="76" y="41.4" width="8" height="4.4" rx="2.2" />
    {/if}
    {#each shape.sticks as [cx, cy], i (i)}<circle class="part" {cx} {cy} r="10.3" /><circle class="part" {cx} {cy} r="7.1" />{/each}
    {#each shape.face as [cx, cy], i (i)}<circle class="part" {cx} {cy} r="5" />{/each}
    <circle class="part" cx={shape.main[0]} cy={shape.main[1]} r={kind === "xbox" ? 6.4 : 3.8} />
  </svg>
  <svg class="light" viewBox="-1 2 162 114" aria-hidden="true">
    <path d={kind === "playstation" ? "M48.5 11L52 33.6c.7 4.6 2.4 7 5.2 8.1M111.5 11L108 33.6c-.7 4.6-2.4 7-5.2 8.1" : "M73.6 23a6.4 6.4 0 1 0 12.8 0 6.4 6.4 0 1 0-12.8 0"} />
  </svg>
  {#if row.length}
    <svg viewBox="-1 2 162 114" aria-hidden="true">
      {#each row as shines, i (i)}
        <g class="white" style:opacity={0.14 + shines * 0.86}><path d="M{71.2 + i * 4.4} 45h.01" /></g>
      {/each}
    </svg>
  {/if}
  <svg class="asks" class:asking={asks} viewBox="-1 2 162 114" aria-hidden="true">
    <!-- Create and PS; the small one on the top edge, by the left bumper. -->
    {#if kind === "playstation"}
      <rect x="-2" y="-3.8" width="4" height="7.6" rx="2" transform="translate(43.2 19.2) rotate(-11)" /><circle cx="80" cy="58.8" r="3.8" />
    {:else}
      <path d="M58 10.7h5" />
    {/if}
  </svg>
</div>

<style>
  .pad {
    position: relative;
    aspect-ratio: 162 / 114;
  }

  /* What the light throws around it. */
  i {
    position: absolute;
    inset: -30% -20% -5%;
    background: radial-gradient(closest-side, var(--light), transparent);
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .on i {
    opacity: 0.3;
  }

  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .body {
    fill: rgb(10 11 18 / 0.72);
    stroke: rgb(244 244 245 / 0.75);
    stroke-width: 0.9;
  }

  .part {
    stroke: rgb(244 244 245 / 0.5);
    stroke-width: 0.8;
  }

  .seam,
  .holes {
    stroke: rgb(244 244 245 / 0.22);
    stroke-width: 0.8;
  }

  .holes {
    stroke-width: 1.1;
    stroke-dasharray: 0.01 3.6;
  }

  .light,
  .asks {
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .light {
    stroke: var(--light);
    stroke-width: 2.4;
  }

  .white {
    stroke: #fff;
    stroke-width: 2;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .on .light {
    opacity: 1;
  }

  .blinks .light {
    animation: blink 300ms var(--ease-in-out) infinite alternate;
  }

  .asks {
    stroke: var(--accent);
    stroke-width: 2;
  }

  .asking {
    animation: blink 900ms var(--ease-in-out) infinite alternate;
  }

  @keyframes blink {
    from {
      opacity: 0.15;
    }
    to {
      opacity: 1;
    }
  }
</style>
