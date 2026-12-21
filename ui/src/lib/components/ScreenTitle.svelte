<script lang="ts">
  import PlaceIcon, { type Place } from "./PlaceIcon.svelte";

  // The name of a screen, top left, with its place's icon as on its tile in the
  // home row: large enough to be read from the couch.
  let { place, name }: { place: Place; name: string } = $props();
</script>

<h1><span class="symbol"><PlaceIcon {place} /></span>{name}</h1>

<style>
  h1 {
    display: flex;
    align-items: center;
    gap: 1.8vh;
    margin: 0;
    font-size: 4.4vh;
    font-weight: 600;
    line-height: 1;
  }

  .symbol {
    --stroke: 1.4;
    flex: none;
    width: 5.6vh;
    height: 5.6vh;
  }
</style>
