<script lang="ts">
  import { onMount } from "svelte";
  import { cue } from "../audio";
  import TopVeil from "../components/TopVeil.svelte";
  import { onAction, type Action } from "../input";
  import { duration } from "../motion";
  import { nextInDirection, placeIn, type Place } from "../navigation";
  import { Led, takeSpots } from "../pointer.svelte";
  import { glide, type Glider } from "../scroll";
  import { stage } from "../stage.svelte";
  import Art from "./Art.svelte";
  import Card from "./Card.svelte";
  import { CARD, GAP_VH, NAME_VH, type Item, type Section } from "./item";
  import type { Size } from "./looks.svelte";

  // Films, series, albums and videos, in sections, as the Library shows games:
  // the chosen one in the middle of the screen, only those near it drawn.
  interface Props {
    sections: Section[];
    size: Size;
    /** Said on the right: how many there are. */
    summary: string;
    /** The picture behind them; null: the theme, undefined: it is changing. */
    art: string | null | undefined;
    /** `<section>/<item>`; kept by whoever shows it, so coming back lands there again. */
    focusKey: string | null;
    onConfirm: (item: Item) => void;
    /** Any button that is not for going about. */
    onAct: (action: Action, item: Item) => void;
    /** The one the cursor is on, whenever that is another. */
    onChosen: (item: Item) => void;
    /** Something is open over it: it rests as it is. */
    covered: boolean;
  }

  let { sections, size, summary, art, focusKey = $bindable(), onConfirm, onAct, onChosen, covered }: Props = $props();

  let screenWidth = $state(window.innerWidth);
  let screenHeight = $state(window.innerHeight);
  const SCALE: Record<Size, number> = { small: 0.76, medium: 1, large: 1.36 };
  /** Between the edges, which are 5 % of the width each; the cards of a line fill it from one to the other. */
  const roomVh = $derived((screenWidth * 90) / screenHeight);
  const cardStyle = ({ shape }: Section) => {
    const { width, height, named } = CARD[shape];
    const inLine = Math.max(Math.round((roomVh + GAP_VH) / (width * SCALE[size] + GAP_VH)), 1);
    const wide = (roomVh - GAP_VH * (inLine - 1)) / inLine;
    // A hair less, so rounding never sends the last one to the next line.
    return `--width: ${wide - 0.01}vh; --height: ${(wide * height) / width + (named ? NAME_VH : 0)}vh`;
  };

  const entries = $derived(sections.flatMap((section) => section.items.map((item) => ({ key: `${section.key}/${item.key}`, item }))));
  let lastIndex = 0;
  const index = $derived.by(() => {
    const at = entries.findIndex((entry) => entry.key === focusKey);
    return at !== -1 ? at : Math.max(Math.min(lastIndex, entries.length - 1), 0);
  });
  const entry = $derived(entries[index]);
  $effect(() => {
    lastIndex = index;
    if (entry) onChosen(entry.item);
  });

  // Where each is: read when they change, not on every press.
  type Spot = Place & { key: string };
  let sheet: HTMLElement;
  let spots = $state.raw<Spot[]>([]);
  let sheetHeight = $state(0);
  const layout = $derived(entries.map(({ key }) => key).join("\n"));
  $effect(() => {
    void layout;
    void size;
    void sections;
    void screenWidth;
    void screenHeight;
    spots = [...sheet.querySelectorAll<HTMLElement>("[data-key]")].map((slot) => ({ ...placeIn(sheet, slot), key: slot.dataset.key! }));
    sheetHeight = sheet.offsetHeight;
  });

  const spot = $derived(spots[index]);
  // Two fingers take the sheet anywhere.
  const led = new Led(
    () => (spot ? Math.max(Math.min(spot.y - screenHeight * 0.58, sheetHeight - screenHeight), 0) : 0),
    () => sheetHeight - screenHeight,
  );
  const top = $derived(led.now);
  let glider: Glider | undefined;
  $effect(() => {
    if (!spot) return;
    glider ??= glide(sheet);
    glider.to(top, led.at !== null);
  });
  $effect(() => () => glider?.stop());

  const NEAR_SCREENS = 1.2;
  /** Where the sheet is to a quarter of a screen: not every little move of it is a reason to look which. */
  const about = $derived((Math.round((top / screenHeight) * 4) / 4) * screenHeight);
  const drawn = $derived(
    new Set(spots.filter(({ y }) => Math.abs(y - about - screenHeight / 2) < screenHeight * NEAR_SCREENS).map(({ key }) => key)),
  );

  /** Cards scrolling up fade out before they reach the words, between these (vh from the top). */
  const FADE = { from: 26.6, gone: 22.6 };
  /** They have slid in: what is behind them stands still, and so do they over it. */
  let here = $state(false);
  onMount(() => {
    const slid = setTimeout(() => (here = true), duration.glide + 50);
    return () => clearTimeout(slid);
  });
  const veiled = $derived(here && art !== undefined && stage.sheet !== null);

  $effect(() => {
    if (covered) return;
    const stops = [onAction(handle), takeSpots({
        root: () => sheet,
        here: () => entry?.key,
        choose: (key) => (focusKey = key),
        scroll: (_, y) => led.by(y),
        led,
      })];
    return () => stops.reverse().forEach((stop) => stop());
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
    <div class="words">
      <h2>{entry.item.title}</h2>
      <p>{entry.item.line}</p>
    </div>
  {/if}
  <p class="summary">{summary}</p>
</div>

<main class:masked={!veiled} style:--from="{FADE.from}vh" style:--gone="{FADE.gone}vh">
  <div class="sheet" bind:this={sheet}>
    {#each sections as section (section.key)}
      <section>
        {#if section.heading}<h3>{section.heading}</h3>{/if}
        <div class="grid" style={cardStyle(section)} style:gap="{GAP_VH + 0.4}vh {GAP_VH}vh">
          {#each section.items as item (item.key)}
            {@const key = `${section.key}/${item.key}`}
            <div class="slot" data-key={key} data-spot={key}>
              {#if drawn.has(key)}
                <Card {item} named={CARD[section.shape].named} focused={entry?.key === key} />
              {/if}
            </div>
          {/each}
        </div>
      </section>
    {/each}
  </div>
</main>
{#if veiled}
  <TopVeil {...FADE} front={art ? picture : undefined} />
{/if}
{#snippet picture()}<Art src={art!} behind="wall" />{/snippet}

<style>
  .about {
    position: fixed;
    top: 14vh;
    left: var(--edge);
    right: var(--edge);
    z-index: 1;
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 6vh;
  }

  .words {
    min-width: 0;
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
    font-size: 4vh;
    font-weight: 600;
    line-height: 1.2;
  }

  .about p {
    min-height: 3vh;
    margin-top: 0.4vh;
    font-size: 2.2vh;
    font-weight: 500;
    line-height: 3vh;
    color: rgb(244 244 245 / 0.72);
  }

  .about .summary {
    flex: none;
  }

  h3 {
    margin-bottom: 1.8vh;
    font-size: 2.5vh;
    font-weight: 700;
  }

  main {
    position: fixed;
    inset: 0;
    overflow: hidden;
  }

  .masked {
    mask-image: linear-gradient(transparent var(--gone), #000 var(--from));
  }

  .sheet {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    padding: 27vh var(--edge) 8vh;
    will-change: transform;
  }

  section {
    margin-bottom: 4.4vh;
  }

  .grid {
    display: flex;
    flex-wrap: wrap;
  }

  .slot {
    width: var(--width);
    height: var(--height);
  }
</style>
