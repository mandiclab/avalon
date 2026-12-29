<script lang="ts">
  import type { PadFamily, PadModel } from "../input/pads";
  import { modelOf, PADS } from "./padShapes";

  // A controller from the front, in thin lines, with its light: on both sides of
  // a DualSense's touchpad, along a DualShock 4's, round the main button of an
  // Xbox one. As wide as what it is put in. What comes and goes on it has a
  // picture of its own over the rest, so only opacity ever moves.
  interface Props {
    /** The very one, or where that is not known whose it is. */
    kind: Exclude<PadFamily, "phone"> | PadModel;
    /** Its light: out, blinking as while it is being paired, or on. */
    light: "out" | "blinks" | "on";
    /** What it shines in (a CSS colour). */
    colour: string;
    /** The white lights under a DualSense's touchpad, from the left (0 to 1); none: not a word of them. */
    row?: number[];
    /** The buttons it is paired with call for a finger. */
    asks?: boolean;
  }

  let { kind, light, colour, row = [], asks = false }: Props = $props();
  const model = $derived(modelOf(kind));
  const { body, bumpers, sticks, face, cross, main, picture } = $derived(PADS[model]);
</script>

{#snippet small([x, y, wide, high, leans = 0]: (typeof picture.small)[number])}
  <rect class="part" x={-wide / 2} y={-high / 2} width={wide} height={high} rx={Math.min(wide, high) / 2} transform="translate({x} {y}) rotate({leans})" />
{/snippet}

<div class="pad {light}" style:--light={colour}>
  <i></i>
  <svg viewBox="-1 2 162 114" aria-hidden="true">
    <path class="body" d={bumpers} /><path class="body" d={body} />
    <path class="seam" d={picture.seams} /><path class="holes" d={picture.holes} /><path class="part" d={picture.parts} />
    {#each picture.small as one, i (i)}{@render small(one)}{/each}
    {#each picture.turns ? [0, 90, 180, 270] : [0] as turn (turn)}<path class="part" transform="translate({cross.join()}) rotate({turn})" d={picture.key} />{/each}
    {#each sticks as [cx, cy], i (i)}{#each picture.stick as r (r)}<circle class="part" {cx} {cy} {r} />{/each}{/each}
    {#each face as [cx, cy], i (i)}<circle class="part" {cx} {cy} r={picture.face} />{/each}
    {#each picture.main as r (r)}<circle class="part" cx={main[0]} cy={main[1]} {r} />{/each}
  </svg>
  <svg class="light" viewBox="-1 2 162 114" aria-hidden="true"><path d={picture.light} /></svg>
  {#if row.length && model === "ps5"}
    <svg viewBox="-1 2 162 114" aria-hidden="true">
      {#each row as shines, i (i)}
        <g class="white" style:opacity={0.14 + shines * 0.86}><path d="M{71.2 + i * 4.4} 45h.01" /></g>
      {/each}
    </svg>
  {/if}
  {#if picture.asks}
    <svg class="asks" class:asking={asks} viewBox="-1 2 162 114" aria-hidden="true">
      {#if picture.asks === "small"}
        {@render small(picture.small[0])}<circle cx={main[0]} cy={main[1]} r={picture.main[0]} />
      {:else}
        <path d={picture.asks} />
      {/if}
    </svg>
  {/if}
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

  svg:not(.asks) > .part {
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
