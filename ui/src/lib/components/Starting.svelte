<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { onAction } from "../input";
  import { duration } from "../motion";
  import Greeting from "./Greeting.svelte";

  // A game starting: the home screen has gone and only the scene shows, with
  // one line saying what is happening, until the game itself comes up in
  // front. Nothing reacts to input meanwhile but B, which stops waiting.
  interface Props {
    onCancel: () => void;
  }

  let { onCancel }: Props = $props();

  $effect(() => onAction((action) => action === "back" && onCancel()));
</script>

<div class="starting" role="status" transition:fade={{ duration: duration.screen, easing: cubicOut }}>
  <Greeting line="starting game" />
</div>

<style>
  .starting {
    position: fixed;
    inset: auto 0 16vh;
    display: grid;
    place-items: center;
    pointer-events: none;
  }
</style>
