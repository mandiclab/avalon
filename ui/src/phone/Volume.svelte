<script lang="ts">
  import { say } from "../lib/lang";
  import { tell } from "./line.svelte";
  import Slide from "./Slide.svelte";

  // How loud the computer is.
  let { level }: { level: number } = $props();

  let turned = $state<number | null>(null);
  const shown = $derived(Math.round((turned ?? level) * 100));
  const EVERY_MS = 60;
  let sent = 0;

  function drag(value: number) {
    turned = value;
    if (performance.now() - sent < EVERY_MS) return;
    sent = performance.now();
    tell({ do: "volume", level: value });
  }

  // The television says what it is from now on.
  $effect(() => {
    void level;
    turned = null;
  });
</script>

<div class="volume">
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M4 9.500h3.500L12 5.500v13l-4.500-4H4z" />
    {#if shown === 0}<path d="M16 10l4 4M20 10l-4 4" />{:else}<path d="M15.500 9a4 4 0 0 1 0 6" />{#if shown > 40}<path d="M18 6.500a7.500 7.500 0 0 1 0 11" />{/if}{/if}
  </svg>
  <Slide value={turned ?? level} label={say.phone.volume} onDrag={drag} onDone={(value) => tell({ do: "volume", level: value })} />
  <span>{shown}</span>
</div>

<style>
  .volume {
    display: flex;
    flex: none;
    align-items: center;
    gap: 1rem;
    height: 2.2rem;
  }

  svg {
    flex: none;
    width: 1.7rem;
    height: 1.7rem;
  }

  span {
    flex: none;
    width: 2rem;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }
</style>
