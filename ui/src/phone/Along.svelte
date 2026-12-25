<script lang="ts">
  import { say } from "../lib/lang";
  import type { Seen } from "../lib/phoneTalk";
  import Icon from "./Icon.svelte";
  import { tell } from "./line.svelte";
  import { buzz, hold, letGo, press, type Key } from "./pad";

  // For who has no controller: a cursor of their own on the television, in
  // their own colour. A thumb can lie on the cross and roll from side to side.
  let { seen }: { seen: Seen } = $props();

  const mine = $derived(seen.whose?.[seen.me.key ?? ""]);

  type Way = Extract<Key, "up" | "down" | "left" | "right">;
  let cross = $state<HTMLElement>();
  let way = $state<Way | null>(null);

  function turn(next: Way | null) {
    if (next === way) return;
    if (way) hold(way, false);
    way = next;
    if (!next) return;
    hold(next, true);
    buzz();
  }

  function point(event: PointerEvent) {
    const { left, top, width, height } = cross!.getBoundingClientRect();
    const x = (event.clientX - left) / width - 0.5;
    const y = (event.clientY - top) / height - 0.5;
    // In the very middle it is none of them.
    if (Math.hypot(x, y) < 0.08) return;
    turn(Math.abs(x) > Math.abs(y) ? (x > 0 ? "right" : "left") : y > 0 ? "down" : "up");
  }

  function down(event: PointerEvent) {
    cross!.setPointerCapture(event.pointerId);
    point(event);
  }

  const holds = (key: Key) => ({
    onpointerdown: (event: PointerEvent) => {
      (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
      hold(key, true);
      buzz(12);
    },
    onpointerup: () => hold(key, false),
    onpointercancel: () => hold(key, false),
  });

  $effect(() => letGo);

  const ARROWS: Record<Way, string> = { up: "M41 24l9-9 9 9", down: "M41 76l9 9 9-9", left: "M24 41l-9 9 9 9", right: "M76 41l9 9-9 9" };
</script>

<div class="along" style:--own={mine?.colour ?? "#ffffff"}>
  <div class="who"><b>{mine?.name ?? ""}</b><span>{say.phone.yourColour}</span></div>

  <div class="cross" bind:this={cross} role="application" aria-label={say.common.move} onpointerdown={down} onpointermove={(event) => way && point(event)} onpointerup={() => turn(null)} onpointercancel={() => turn(null)}>
    <svg viewBox="0 0 100 100" aria-hidden="true">
      <path class="body" d="M34 1h32v33h33v32H66v33H34V66H1V34h33z" />
      <circle cx="50" cy="50" r="6.500" />
      {#each Object.entries(ARROWS) as [one, path] (one)}<path class="arrow" class:on={way === one} d={path} />{/each}
    </svg>
  </div>

  <div class="letters">
    <button {...holds("b")}>B</button>
    <button class="a" {...holds("a")}>A</button>
  </div>

  <div class="keys">
    <button class="key" onclick={() => press("menu")}><Icon name="options" />{say.phone.options}</button>
    <button class="key" onclick={() => tell({ do: "play", on: false })}>{say.phone.leave}</button>
  </div>
</div>

<style>
  .along {
    display: flex;
    flex: 1;
    flex-direction: column;
    justify-content: space-between;
    gap: 1rem;
    min-height: 0;
  }

  .who {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    font-size: 1rem;
  }

  .who b {
    overflow: hidden;
    padding: 0.55rem 1rem;
    background: var(--own);
    color: #08090b;
    font-weight: 800;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .who span {
    flex: none;
    font-size: 0.95rem;
  }

  .cross {
    flex: 0 1 auto;
    align-self: center;
    width: min(78vw, 42dvh);
    aspect-ratio: 1;
    touch-action: none;
  }

  svg {
    display: block;
    width: 100%;
    height: 100%;
    stroke: var(--own);
    stroke-width: 1;
  }

  .body {
    fill: color-mix(in srgb, var(--own) 14%, transparent);
  }

  .arrow {
    stroke-width: 2.2;
  }

  .arrow.on {
    stroke: #fff;
    stroke-width: 4;
  }

  .letters {
    display: flex;
    flex: none;
    justify-content: center;
    gap: 2.6rem;
  }

  .letters button {
    width: 6.4rem;
    height: 6.4rem;
    border-radius: 50%;
    box-shadow: inset 0 0 0 0.12rem var(--own);
    font-size: 2.2rem;
    font-weight: 700;
    touch-action: none;
  }

  .letters .a {
    background: var(--own);
    color: #08090b;
  }

  .letters button:active {
    transform: scale(0.94);
  }

  .key :global(svg) {
    display: inline-block;
    width: 1.6rem;
    height: 1.6rem;
    stroke: currentColor;
    stroke-width: 1.8;
  }
</style>
