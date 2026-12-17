<script lang="ts" module>
  import type { Image } from "../types";

  export interface GridItem {
    key: string;
    title: string;
    /** Under the title while it is chosen. */
    line: string;
    images?: Image[];
    /** See Picture.svelte. */
    file?: string | null;
    whole?: boolean;
    /** How much of it was watched, 0 to 1. */
    progress?: number;
    /** Seen: a tick in its corner. */
    seen?: boolean;
    /** Playing now. */
    on?: boolean;
  }

  export interface MediaSection {
    key: string;
    /** None where there is nothing to tell it from. */
    heading: string | null;
    shape: "poster" | "square" | "wide";
    items: GridItem[];
  }
</script>

<script lang="ts">
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import { nextInDirection, placeIn, type Place } from "../navigation";
  import { glide, type Glider } from "../scroll";
  import Picture from "./Picture.svelte";

  // Films, series, albums and videos, in sections, as the Library shows games:
  // the chosen one in the middle of the screen, only those near it drawn.
  interface Props {
    sections: MediaSection[];
    /** `<section>/<item>`; kept by whoever shows it, so coming back lands there again. */
    focusKey: string | null;
    onConfirm: (item: GridItem) => void;
    /** Any button that is not for going about. */
    onAct: (action: Action, item: GridItem) => void;
    /** Something is open over it: it rests as it is. */
    covered: boolean;
  }

  let { sections, focusKey = $bindable(), onConfirm, onAct, covered }: Props = $props();

  const entries = $derived(sections.flatMap((section) => section.items.map((item) => ({ key: `${section.key}/${item.key}`, item }))));
  let lastIndex = 0;
  const index = $derived.by(() => {
    const at = entries.findIndex((entry) => entry.key === focusKey);
    return at !== -1 ? at : Math.max(Math.min(lastIndex, entries.length - 1), 0);
  });
  const entry = $derived(entries[index]);
  $effect(() => {
    lastIndex = index;
  });

  // Where each is: read when they change, not on every press.
  type Spot = Place & { key: string };
  let sheet: HTMLElement;
  let spots = $state.raw<Spot[]>([]);
  let sheetHeight = $state(0);
  let screenWidth = $state(window.innerWidth);
  let screenHeight = $state(window.innerHeight);
  const layout = $derived(entries.map(({ key }) => key).join("\n"));
  $effect(() => {
    void layout;
    void screenWidth;
    void screenHeight;
    spots = [...sheet.querySelectorAll<HTMLElement>("[data-key]")].map((slot) => ({ ...placeIn(sheet, slot), key: slot.dataset.key! }));
    sheetHeight = sheet.offsetHeight;
  });

  const spot = $derived(spots[index]);
  const top = $derived(spot ? Math.max(Math.min(spot.y - screenHeight * 0.56, sheetHeight - screenHeight), 0) : 0);
  let glider: Glider | undefined;
  $effect(() => {
    if (!spot) return;
    glider ??= glide(sheet);
    glider.to(top);
  });
  $effect(() => () => glider?.stop());

  const NEAR_SCREENS = 1.1;
  const drawn = $derived(
    new Set(spots.filter(({ y }) => Math.abs(y - top - screenHeight / 2) < screenHeight * NEAR_SCREENS).map(({ key }) => key)),
  );

  $effect(() => {
    if (!covered) return onAction(handle);
  });

  function handle(action: Action) {
    if (!entry) return;
    switch (action) {
      case "up":
      case "down":
      case "left":
      case "right": {
        const next = spot && nextInDirection(spot, spots, action);
        if (!next) return cue("bump");
        focusKey = next.key;
        return;
      }
      case "confirm":
        return onConfirm(entry.item);
      default:
        onAct(action, entry.item);
    }
  }
</script>

<svelte:window bind:innerWidth={screenWidth} bind:innerHeight={screenHeight} />

<div class="about">
  {#if entry}
    <h2>{entry.item.title}</h2>
    <p>{entry.item.line}</p>
  {/if}
</div>

<main>
  <div class="sheet" bind:this={sheet}>
    {#each sections as section (section.key)}
      <section>
        {#if section.heading}<h3>{section.heading}</h3>{/if}
        <div class="grid {section.shape}">
          {#each section.items as item (item.key)}
            {@const key = `${section.key}/${item.key}`}
            <div class="slot" data-key={key}>
              {#if drawn.has(key)}
                <div class="tile" class:focused={entry?.key === key}>
                  <Picture images={item.images} file={item.file} whole={item.whole} title={item.title} />
                  {#if item.on}
                    <svg class="mark" viewBox="0 0 24 24" aria-label="Playing"><path d="M8 5l11 7-11 7z" /></svg>
                  {:else if item.seen}
                    <svg class="mark line" viewBox="0 0 24 24" aria-label="Seen"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
                  {/if}
                  {#if item.progress}
                    <div class="progress"><div style:transform="scaleX({item.progress})"></div></div>
                  {/if}
                </div>
              {/if}
            </div>
          {/each}
        </div>
      </section>
    {/each}
  </div>
</main>

<style>
  .about {
    position: fixed;
    top: 12.6vh;
    left: var(--edge);
    right: var(--edge);
    z-index: 1;
  }

  h2,
  h3,
  p {
    margin: 0;
  }

  h2,
  p {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  h2 {
    font-size: 3.2vh;
    font-weight: 600;
    line-height: 1.25;
  }

  .about p {
    min-height: 2.6vh;
    margin-top: 0.4vh;
    font-size: 1.9vh;
    color: var(--text-dim);
  }

  h3 {
    margin-bottom: 1.6vh;
    font-size: 2.4vh;
    font-weight: 700;
  }

  main {
    position: fixed;
    inset: 0;
    overflow: hidden;
    mask-image: linear-gradient(transparent 19.5vh, #000 23.5vh);
  }

  .sheet {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    padding: 24vh var(--edge) 8vh;
    will-change: transform;
  }

  section {
    margin-bottom: 4.4vh;
  }

  .grid {
    display: flex;
    flex-wrap: wrap;
    gap: 2.6vh 2vh;
  }

  .poster {
    --height: 30vh;
    --width: 20vh;
  }

  .square {
    --height: 22vh;
    --width: 22vh;
  }

  .wide {
    --height: 17.5vh;
    --width: 31vh;
  }

  .slot {
    width: var(--width);
    height: var(--height);
  }

  .tile {
    position: relative;
    width: 100%;
    height: 100%;
    will-change: transform;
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
    z-index: 1;
    transform: scale(1.06);
  }

  .focused::after {
    opacity: 1;
  }

  .mark {
    position: absolute;
    top: 0;
    right: 0;
    width: 3.4vh;
    height: 3.4vh;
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
    height: 0.6vh;
    background: rgb(8 9 11 / 0.75);
  }

  .progress div {
    height: 100%;
    background: var(--accent);
    transform-origin: 0 50%;
  }
</style>
