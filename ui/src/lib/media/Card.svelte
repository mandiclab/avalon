<script lang="ts">
  import type { Item } from "./item";
  import { KIND } from "./kinds";
  import Picture from "./Picture.svelte";
  import { say } from "../lang";

  // One film, series, album or video. Chosen, it grows a little and its white
  // edge comes by its opacity, like a game's; its box is as large as it is put.
  interface Props {
    item: Item;
    focused: boolean;
    /** Its name is written under it. */
    named: boolean;
  }

  let { item, focused, named }: Props = $props();
</script>

<div class="card" class:focused>
  <div class="tile">
    <Picture images={item.images} file={item.file} whole={item.whole} title={item.title} icon={named ? KIND[item.kind].icon : undefined} />
    {#if item.on}
      <svg class="mark" viewBox="0 0 24 24" aria-label={say.media.playing}><path d="M8 5l11 7-11 7z" /></svg>
    {:else if item.seen}
      <svg class="mark line" viewBox="0 0 24 24" aria-label={say.media.seen}><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
    {/if}
    {#if item.progress}
      <div class="progress"><div style:transform="scaleX({item.progress})"></div></div>
    {/if}
  </div>
  {#if named}<span class="name">{item.title}</span>{/if}
</div>

<style>
  .card {
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 100%;
  }

  .tile {
    position: relative;
    flex: 1;
    min-height: 0;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .tile::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused {
    position: relative;
    z-index: 1;
  }

  .focused .tile {
    transform: scale(1.05);
  }

  .focused .tile::after {
    opacity: 1;
  }

  .name {
    flex: none;
    height: 4vh;
    padding-top: 1.3vh;
    overflow: hidden;
    font-size: 2vh;
    font-weight: 600;
    line-height: 1.3;
    white-space: nowrap;
    text-overflow: ellipsis;
    opacity: 0.65;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused .name {
    opacity: 1;
  }

  .mark {
    position: absolute;
    top: 0;
    right: 0;
    width: 3.6vh;
    height: 3.6vh;
    padding: 0.7vh;
    background: rgb(8 9 11 / 0.85);
    fill: var(--text);
  }

  .line {
    fill: none;
    stroke: var(--text);
    stroke-width: 2.6;
  }

  .progress {
    position: absolute;
    right: 0;
    bottom: 0;
    left: 0;
    height: 0.7vh;
    background: rgb(8 9 11 / 0.75);
  }

  .progress div {
    height: 100%;
    background: var(--accent);
    transform-origin: 0 50%;
  }
</style>
