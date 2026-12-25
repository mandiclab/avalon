<script lang="ts">
  // A line that is dragged along: how loud it is, how far a film is.
  interface Props {
    /** 0 to 1. */
    value: number;
    label: string;
    /** It has a knob, and is larger under the finger. */
    knob?: boolean;
    onDrag?: (value: number) => void;
    onDone: (value: number) => void;
  }

  let { value, label, knob = false, onDrag, onDone }: Props = $props();

  let element = $state<HTMLElement>();
  let dragged = $state<number | null>(null);
  /** What was just set holds until the television says the same. */
  const HOLDS_MS = 900;
  let settling = 0;
  const shown = $derived(Math.min(Math.max(dragged ?? value, 0), 1));

  function at(event: PointerEvent): number {
    const { left, width } = element!.getBoundingClientRect();
    return Math.min(Math.max((event.clientX - left) / width, 0), 1);
  }

  function down(event: PointerEvent) {
    element!.setPointerCapture(event.pointerId);
    clearTimeout(settling);
    dragged = at(event);
    onDrag?.(dragged);
  }

  function move(event: PointerEvent) {
    if (!element!.hasPointerCapture(event.pointerId)) return;
    dragged = at(event);
    onDrag?.(dragged);
  }

  function up() {
    if (dragged === null) return;
    onDone(dragged);
    clearTimeout(settling);
    settling = window.setTimeout(() => (dragged = null), HOLDS_MS);
  }
</script>

<div
  class="slide"
  class:knob
  bind:this={element}
  role="slider"
  tabindex="0"
  aria-label={label}
  aria-valuenow={Math.round(shown * 100)}
  aria-valuemin="0"
  aria-valuemax="100"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
>
  <div class="all"><div style:transform="scaleX({shown})"></div></div>
  {#if knob}<div class="run" style:transform="translateX({shown * 100}%)"><i></i></div>{/if}
</div>

<style>
  .slide {
    position: relative;
    flex: 1;
    height: 2.6rem;
    outline: none;
    touch-action: none;
  }

  .all {
    position: absolute;
    inset: calc(50% - 0.14rem) 0;
    background: rgb(255 255 255 / 0.25);
  }

  .all div {
    height: 100%;
    background: #fff;
    transform-origin: left;
  }

  .run {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  i {
    position: absolute;
    left: -0.6rem;
    top: calc(50% - 0.6rem);
    width: 1.2rem;
    height: 1.2rem;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0 0 0.45rem rgb(255 255 255 / 0.18);
  }
</style>
