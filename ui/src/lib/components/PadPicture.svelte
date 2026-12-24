<script lang="ts" module>
  export type PadKind = "playstation" | "xbox";

  /** What each looks like from above, on a grid of 160 by 104. */
  export const PAD_BODY: Record<PadKind, string> = {
    playstation: "M36 9c8-2 15-3 20-3l3 3h42l3-3c5 0 12 1 20 3 7 2 11 6 14 14l12 46c3 14 2 27-8 29-7 1-12-4-16-12l-8-16c-2-4-5-6-9-6H51c-4 0-7 2-9 6l-8 16c-4 8-9 13-16 12-10-2-11-15-8-29l12-46c3-8 7-12 14-14z",
    xbox: "M50 10c6-2 12-2.500 17-2.500h26c5 0 11 .5 17 2.500 8 2.500 12 6 15 14l13 40c5 16 3 31-7 34-7 2-13-3-20-11l-8-9c-3-3.500-6-5-11-5H68c-5 0-8 1.500-11 5l-8 9c-7 8-13 13-20 11-10-3-12-18-7-34l13-40c3-8 7-11.500 15-14z",
  };
</script>

<script lang="ts">
  // A controller from above, in thin lines: a DualSense, its light on both sides
  // of the touchpad, or an Xbox one, whose light is the X. As wide as what it is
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
</script>

<div class="pad {light}" style:--light={colour}>
  <i></i>
  <svg viewBox="0 0 160 104" aria-hidden="true">
    <path class="body" d={PAD_BODY[kind]} />
    {#if kind === "playstation"}
      <path class="part" d="M55 11h50l-3 25c-.4 2.5-1.5 3.5-4 3.5H62c-2.5 0-3.600-1-4-3.5z" />
      <circle class="part" cx="59" cy="54" r="8.5" /><circle class="part" cx="101" cy="54" r="8.5" />
      <path class="part" d="M34 22h5v6h6v5h-6v6h-5v-6h-6v-5h6z" />
      <circle class="part" cx="123" cy="21.5" r="3.200" /><circle class="part" cx="123" cy="39.5" r="3.200" /><circle class="part" cx="114" cy="30.5" r="3.200" /><circle class="part" cx="132" cy="30.5" r="3.200" />
    {:else}
      <circle class="part" cx="80" cy="19" r="5" />
      <circle class="part" cx="50" cy="31" r="8.5" /><circle class="part" cx="97" cy="54" r="8.5" />
      <path class="part" d="M60.500 45.500h5v6h6v5h-6v6h-5v-6h-6v-5h6z" />
      <circle class="part" cx="110" cy="22" r="3.200" /><circle class="part" cx="110" cy="40" r="3.200" /><circle class="part" cx="101" cy="31" r="3.200" /><circle class="part" cx="119" cy="31" r="3.200" />
    {/if}
  </svg>
  <svg class="light" viewBox="0 0 160 104" aria-hidden="true">
    <path d={kind === "playstation" ? "M51.5 11.5l3.200 26.5M108.5 11.5l-3.200 26.5" : "M77.500 16.500l5 5M82.500 16.500l-5 5"} />
  </svg>
  {#if row.length}
    <svg viewBox="0 0 160 104" aria-hidden="true">
      {#each row as shines, i (i)}
        <g class="white" style:opacity={0.14 + shines * 0.86}><path d="M{71.2 + i * 4.4} 43h.01" /></g>
      {/each}
    </svg>
  {/if}
  <svg class="asks" class:asking={asks} viewBox="0 0 160 104" aria-hidden="true">
    <!-- Create and PS; the small one on the top edge, by the left bumper. -->
    {#if kind === "playstation"}
      <path d="M46.500 12.500l.6 5" /><circle cx="80" cy="54" r="3.400" />
    {:else}
      <path d="M61 5h6" />
    {/if}
  </svg>
</div>

<style>
  .pad {
    position: relative;
    aspect-ratio: 160 / 104;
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
    stroke: rgb(244 244 245 / 0.4);
    stroke-width: 0.8;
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
