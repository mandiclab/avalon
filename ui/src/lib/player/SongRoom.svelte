<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { songs, songSource } from "../media/songs.svelte";
  import { tagsOf } from "../media.svelte";
  import { duration } from "../motion";
  import { lightOf, PLAIN, type Colour } from "./light";
  import Room from "./Room.svelte";

  // The player's dark room behind the user's music, lit by the song on now.
  let colour = $state.raw<Colour>(PLAIN);
  $effect(() => {
    const file = songs.now?.file;
    if (!file) return void (colour = PLAIN);
    let current = true;
    tagsOf(file, songSource)
      .then((tags) => (tags.picture ? lightOf([songSource.picture(file), songSource.picture(file, true)]) : PLAIN))
      .then((light) => current && (colour = light));
    return () => (current = false);
  });
</script>

<div transition:fade={{ duration: duration.screen, easing: cubicOut }}><Room {colour} /></div>

<style>
  div {
    position: fixed;
    inset: 0;
  }
</style>
