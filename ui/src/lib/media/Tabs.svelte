<script lang="ts">
  import ButtonGlyph from "../components/ButtonGlyph.svelte";
  import { tappable } from "../pointer.svelte";

  // The names of Media's parts, on one line between the bumpers that go through
  // them. The one that is open is written large and white, the others wait
  // small beside it; going on, the next one grows as the last one steps back,
  // and the names between them glide over to make room.
  interface Props {
    tabs: { id: string; name: string }[];
    chosen: string;
    /** One was tapped. */
    onChoose: (id: string) => void;
  }

  let { tabs, chosen, onChoose }: Props = $props();

  /** How large a name is while it waits. */
  const WAITING = 0.66;
  const GAP_VH = 3.6;

  let names = $state<HTMLElement[]>([]);
  let widths = $state<number[]>([]);
  let height = $state(window.innerHeight);
  /** Set once they stand in their places: before that nothing glides. */
  let placed = $state(false);

  const list = $derived(tabs.map(({ id }) => id).join());
  $effect(() => {
    void list;
    void height;
    const measure = () => (widths = names.filter(Boolean).map((name) => name.offsetWidth));
    measure();
    let current = true;
    document.fonts.ready.then(() => current && measure());
    const settled = requestAnimationFrame(() => (placed = true));
    return () => {
      current = false;
      cancelAnimationFrame(settled);
    };
  });

  const at = $derived.by(() => {
    const gap = (GAP_VH / 100) * height;
    let x = 0;
    const starts = tabs.map(({ id }, i) => {
      const start = x;
      x += (widths[i] ?? 0) * (id === chosen ? 1 : WAITING) + gap;
      return start;
    });
    return { starts, end: x };
  });
</script>

<svelte:window bind:innerHeight={height} />

<nav class:placed>
  <span class="button"><ButtonGlyph button="previous" /></span>
  <div class="names">
    {#each tabs as { id, name }, i (id)}
      <span
        class="name"
        class:chosen={id === chosen}
        bind:this={names[i]}
        {@attach tappable(() => onChoose(id))}
        aria-current={id === chosen ? "page" : undefined}
        style:transform="translateX({at.starts[i]}px) scale({id === chosen ? 1 : WAITING})">{name}</span
      >
    {/each}
    <span class="button last" style:transform="translateX({at.end}px)"><ButtonGlyph button="next" /></span>
  </div>
</nav>

<style>
  nav {
    display: flex;
    align-items: center;
    gap: 2.6vh;
    height: 5.6vh;
  }

  .names {
    position: relative;
    height: 100%;
  }

  .name,
  .last {
    position: absolute;
    top: 0;
    left: 0;
    white-space: nowrap;
  }

  .name {
    font-size: 3.7vh;
    font-weight: 600;
    line-height: 5.6vh;
    opacity: 0.5;
    /* On the line the letters stand on, so large and small ones share it. */
    transform-origin: 0 68%;
    will-change: transform, opacity;
  }

  .chosen {
    opacity: 1;
  }

  .button {
    display: grid;
    align-items: center;
    height: 100%;
    font-size: 2vh;
    opacity: 0.7;
  }

  .placed .name,
  .placed .last {
    transition:
      transform var(--motion-glide) var(--ease-glide),
      opacity var(--motion-element) var(--ease-out);
  }
</style>
