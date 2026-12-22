<script lang="ts">
  import type { Item } from "./item";
  import { KIND } from "./kinds";

  // A part of Media on its start page: films, series, music or videos.
  let { item, focused }: { item: Item; focused: boolean } = $props();
</script>

<div class="part" class:focused>
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d={KIND[item.kind].icon} /></svg>
  <span class="name">{item.title}</span>
  <span class="line">{item.line}</span>
</div>

<style>
  .part {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    height: 100%;
    padding: 2.6vh 3vh;
    background: rgb(255 255 255 / 0.06);
    transition: transform var(--motion-element) var(--ease-out);
  }

  .part::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused {
    z-index: 1;
    transform: scale(1.05);
  }

  .focused::after {
    opacity: 1;
  }

  svg {
    width: 6.4vh;
    height: 6.4vh;
    margin: 0 0 auto -0.8vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.2;
  }

  .name {
    font-size: 2.8vh;
    font-weight: 700;
  }

  .line {
    margin-top: 0.5vh;
    font-size: 1.9vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.72);
  }
</style>
