<script lang="ts">
  import type { PadFamily, PadModel } from "../input/pads";
  import { modelOf, PADS } from "./padShapes";

  // A controller (or the phone in its place) as a small sign in the colour of
  // the text around it. It is its own battery: filled from the left for as much
  // as is left, and what is drawn on it is cut out of the filled part and stands
  // in lines on the rest. While it charges a bolt is on it instead. With nothing
  // known of its battery it is only lines, and one that is not here now is only
  // grey ones. --pad is how wide it is.
  interface Props {
    /** The very one, or where that is not known whose it is. */
    kind: PadFamily | PadModel;
    /** How full it is, 0 to 100; null: not known, or not asked. */
    percent?: number | null;
    charging?: boolean;
    /** It was here before, and is not now. */
    away?: boolean;
  }

  let { kind, percent = null, charging = false, away = false }: Props = $props();
  const id = $props.id();

  /** The body's edges, and the least that still shows as something. */
  const [LEFT, WIDE, LEAST] = [1, 158, 7];
  const full = $derived(percent === null || away ? 0 : (WIDE * Math.max(percent, LEAST)) / 100);
</script>

<svg viewBox="-3 1 166 116" class:away aria-hidden="true">
  {#if kind === "phone"}
    <path class="edge" d="M54 9h52v98H54zM74 92h12" />
  {:else}
    {@const { body, bumpers, sticks, face, cross, main, sign } = PADS[modelOf(kind)]}
    {#snippet drawn()}
      {#if charging && !away}
        <path class="solid" transform={sign.bolt} d="M88 15L62 49h15l-5 24 26-34H83z" />
      {:else}
        <path d={sign.lines} /><path d={sign.fine} class="fine" />
        {#each sticks as [cx, cy], i (i)}<circle {cx} {cy} r="9" />{/each}
        {#if sign.dish}<circle class="solid dish" cx={cross[0]} cy={cross[1]} r={sign.dish} />{/if}
        <path d="M{cross[0]} {cross[1] - 10}v20M{cross[0] - 10} {cross[1]}h20" class="cross" />
        {#each face as [cx, cy], i (i)}<circle class="solid" {cx} {cy} r="4.6" />{/each}
        <circle class="solid" cx={main[0]} cy={main[1]} r={sign.main} />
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

  .away {
    color: var(--text);
    opacity: 0.42;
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

  .fine {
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

  /* What is lower between the arms of an Xbox cross. */
  .dish {
    opacity: 0.5;
  }
</style>
