<script lang="ts">
  import { imageSources } from "../api";
  import { media, type Tags } from "../media.svelte";
  import type { Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";

  // A song's square picture: the cover inside the song, else its game's cover,
  // else a record.
  interface Props {
    file: string;
    tags: Tags | undefined;
    game: Game | undefined;
  }

  let { file, tags, game }: Props = $props();

  const sources = $derived([
    ...(tags?.picture && media.source ? [media.source.picture(file)] : []),
    ...(game ? imageSources(game.artwork.cover) : []),
  ]);
</script>

<div class="art">
  {#key sources.join("\n")}
    <FallbackImage {sources}>
      {#snippet fallback()}
        <svg class="record" viewBox="0 0 24 24" aria-hidden="true">
          <circle cx="12" cy="12" r="9" />
          <circle cx="12" cy="12" r="2.4" fill="#000" />
        </svg>
      {/snippet}
    </FallbackImage>
  {/key}
</div>

<style>
  .art {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: rgb(255 255 255 / 0.08);
  }

  .art :global(img) {
    grid-area: 1 / 1;
  }

  .record {
    width: 55%;
    fill: rgb(255 255 255 / 0.5);
  }
</style>
