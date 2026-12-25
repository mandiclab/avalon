<script lang="ts">
  import { fade } from "svelte/transition";
  import { cursors, type Cursor } from "../cursors.svelte";
  import { duration } from "../motion";

  // Whose cursors are round a game (or a cube, or the Home tile): the frames of
  // the others who stand there, each a little further out than the one before,
  // and the names over it. The view's own cursor is drawn by what it is round
  // (app.css); here only its name stands, while more than one plays.
  interface Props {
    /** The view's own cursor is here. */
    focused?: boolean;
    guests?: Cursor[];
    /** What it is round shows its frame itself (a box, whose front is turned). */
    names?: boolean;
  }

  let { focused = false, guests = [], names = false }: Props = $props();

  const here = $derived([...(focused && cursors.together && cursors.lead ? [cursors.lead] : []), ...guests]);
</script>

{#if !names}
  {#each guests as { id, colour, frame }, i (id)}
    <span class="cursor-line" data-frame={frame} style:--cursor={colour} style:margin="{-0.7 * (i + (focused ? 1 : 0))}vh" transition:fade={{ duration: duration.micro }}></span>
  {/each}
{/if}
{#if here.length > 0}
  <div class="names" transition:fade={{ duration: duration.micro }}>
    {#each here as { id, colour, name } (id)}
      <b style:background={colour}>{name}</b>
    {/each}
  </div>
{/if}

<style>
  .names {
    position: absolute;
    left: -0.35vh;
    /* Within the frame: over it there may be a title, or another game. */
    top: -0.35vh;
    z-index: 4;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.4vh;
    pointer-events: none;
  }

  b {
    max-width: 15vh;
    overflow: hidden;
    padding: 0.35vh 0.8vh;
    font-size: 1.5vh;
    font-weight: 700;
    line-height: 1.2;
    white-space: nowrap;
    text-overflow: ellipsis;
    color: #08090b;
  }
</style>
