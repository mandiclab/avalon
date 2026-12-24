<script lang="ts">
  import { PAD_BODY, type PadKind } from "./PadPicture.svelte";

  // A controller as a small sign, beside its battery or what it is good for.
  // Sized by whoever places it, 3 across by 2 down.
  let { kind }: { kind: PadKind } = $props();
</script>

<svg viewBox="0 0 160 104" aria-hidden="true">
  <path d={PAD_BODY[kind]} />
  {#if kind === "playstation"}
    <path d="M56 11l4 23h40l4-23" /><circle cx="60" cy="53" r="8" /><circle cx="100" cy="53" r="8" />
  {:else}
    <circle cx="50" cy="31" r="8" /><circle cx="97" cy="52" r="8" /><path d="M64 44v16M56 52h16" /><circle cx="111" cy="31" r="8" />
  {/if}
</svg>

<style>
  svg {
    flex: none;
    width: 3.9vh;
    height: 2.55vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 6.5;
    stroke-linejoin: round;
  }

  circle {
    fill: currentColor;
    stroke: none;
  }
</style>
