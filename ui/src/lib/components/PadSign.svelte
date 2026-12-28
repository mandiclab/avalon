<script lang="ts">
  import type { PadFamily } from "../input/pads";
  import { PADS } from "./padShapes";

  // A controller (or the phone in its place) as a small sign in the colour of
  // the text around it. It is its own battery: filled from the left for as much
  // as is left, and what is drawn on it is cut out of the filled part and stands
  // in lines on the rest. While it charges a bolt is on it instead. With nothing
  // known of its battery it is only lines. --pad is how wide it is.
  interface Props {
    kind: PadFamily;
    /** How full it is, 0 to 100; null: not known, or not asked. */
    percent?: number | null;
    charging?: boolean;
  }

  let { kind: family, percent = null, charging = false }: Props = $props();
  const kind = $derived(family === "steam" ? "xbox" : family);
  const id = $props.id();

  /** The body's edges, and the least that still shows as something. */
  const [LEFT, WIDE, LEAST] = [1, 158, 7];
  const full = $derived(percent === null ? 0 : (WIDE * Math.max(percent, LEAST)) / 100);
</script>

<svg viewBox="-3 1 166 116" aria-hidden="true">
  {#if kind === "phone"}
    <path class="edge" d="M54 9h52v98H54zM74 92h12" />
  {:else}
    {@const { body, bumpers, touchpad, seams, sticks, face, cross, main } = PADS[kind]}
    {#snippet drawn()}
      {#if charging}
        <path class="solid" d="M88 15L62 49h15l-5 24 26-34H83z" />
      {:else}
        {#if touchpad}<path d={touchpad} /><path d={seams} class="seam" />{:else}<path d="M77 43.6h6" />{/if}
        {#each sticks as [cx, cy], i (i)}<circle {cx} {cy} r="9" />{/each}
        {#if kind === "xbox"}<circle class="solid dish" cx={cross[0]} cy={cross[1]} r="10.6" />{/if}
        <path d="M{cross[0]} {cross[1] - 10}v20M{cross[0] - 10} {cross[1]}h20" class="cross" />
        {#each face as [cx, cy], i (i)}<circle class="solid" {cx} {cy} r="4.6" />{/each}
        <circle class="solid" cx={main[0]} cy={main[1]} r={kind === "xbox" ? 6.2 : 3.8} />
      {/if}
    {/snippet}
    <mask id="{id}-full"><path d={body} fill="#fff" /><g class="drawn" color="#000">{@render drawn()}</g></mask>
    <mask id="{id}-rest"><g class="drawn" color="#fff">{@render drawn()}</g></mask>
    <rect x={LEFT} width={full} height="118" mask="url(#{id}-full)" />
    <rect x={LEFT + full} width={WIDE - full} height="118" mask="url(#{id}-rest)" />
    <path class="bumpers" d={bumpers} /><path class="edge" d={body} />
  {/if}
</svg>

<style>
  svg {
    flex: none;
    width: var(--pad, 3.9vh);
    aspect-ratio: 166 / 116;
    fill: currentColor;
  }

  .edge,
  .drawn {
    fill: none;
    stroke: currentColor;
    stroke-width: 5.2;
    stroke-linejoin: round;
  }

  .drawn {
    stroke-width: 4.4;
  }

  .seam {
    stroke-width: 3.2;
  }

  .cross {
    stroke-width: 6.8;
  }

  .bumpers {
    stroke: currentColor;
    stroke-width: 4;
  }

  .solid {
    fill: currentColor;
    stroke: none;
  }

  /* What is lower between the arms of the Xbox cross. */
  .dish {
    opacity: 0.5;
  }
</style>
