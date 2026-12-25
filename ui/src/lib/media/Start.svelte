<script lang="ts" module>
  /** Where the cursor is: the row, and in each row the card it was on. */
  export interface StartFocus {
    row: string | null;
    cards: Record<string, string>;
  }
</script>

<script lang="ts">
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import Card from "./Card.svelte";
  import { CARD, GAP_VH, NAME_VH, type Item, type Section } from "./item";
  import PartCard from "./PartCard.svelte";
  import { go, Led, Steps, takeSpots } from "../pointer.svelte";

  // Media's start page: what is chosen is told of large, on top, and under it
  // are its parts and the user's rows, the chosen one always in the same place.
  // The row before it has gone up out of sight; the next one looks in from below.
  interface Props {
    rows: Section[];
    focus: StartFocus;
    covered: boolean;
    onConfirm: (item: Item, row: Section) => void;
    /** Any button that is not for going about. */
    onAct: (action: Action, item: Item, row: Section) => void;
    /** The one the cursor is on, whenever that is another. */
    onChosen: (item: Item) => void;
  }

  let { rows, focus = $bindable(), covered, onConfirm, onAct, onChosen }: Props = $props();

  /** Where the chosen row stands, in hundredths of the screen's height; its heading, and the room after a row. */
  const TOP_VH = 47;
  const HEADING_VH = 4.6;
  const AFTER_VH = 4.6;

  let screenWidth = $state(window.innerWidth);
  let screenHeight = $state(window.innerHeight);
  /** Between the edges, which are 5 % of the width each. */
  const roomVh = $derived((screenWidth * 90) / screenHeight);

  const at = $derived(Math.max(rows.findIndex(({ key }) => key === focus.row), 0));
  const cardAt = (row: Section) => Math.max(row.items.findIndex(({ key }) => key === focus.cards[row.key]), 0);
  const row = $derived(rows[at]);
  const item = $derived(row.items[cardAt(row)]);
  $effect(() => onChosen(item));

  const cardHeight = ({ shape }: Section) => CARD[shape].height + (CARD[shape].named ? NAME_VH : 0);
  const tops = $derived.by(() => {
    let y = 0;
    return rows.map((row) => {
      const top = y;
      y += HEADING_VH + cardHeight(row) + AFTER_VH;
      return top;
    });
  });

  const stepOf = ({ shape }: Section) => CARD[shape].width + GAP_VH;
  /** How far a row can go left: until its last card is at the right edge. */
  const mostShift = (row: Section) => Math.max(row.items.length * stepOf(row) - GAP_VH - roomVh, 0);
  /** The chosen row's, while two fingers take it. */
  const led = new Led(() => Math.min(cardAt(row) * stepOf(row), mostShift(row)), () => mostShift(row));
  $effect(() => {
    void focus.row;
    led.free();
  });
  /** How far a row has gone left: the chosen card is first in it. */
  const shift = (one: Section) => (one === row ? led.now : Math.min(cardAt(one) * stepOf(one), mostShift(one)));
  /** How many cards of each have gone. */
  const past = $derived(rows.map((row) => Math.floor(shift(row) / stepOf(row))).join());
  const pasts = $derived(past.split(",").map(Number));

  /** Only the cards near those in sight are there. */
  function near(row: Section, first: number): { item: Item; x: number }[] {
    const step = stepOf(row);
    const from = Math.max(first - 3, 0);
    return row.items.slice(from, first + Math.ceil(roomVh / step) + 4).map((item, i) => ({ item, x: (from + i) * step }));
  }

  $effect(() => {
    if (covered) return;
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => shelves,
        here: () => `${at} ${cardAt(row)}`,
        // Another row comes up by being pressed, or with two fingers: not from under the finger.
        choose: (spot) => pointTo(spot, false),
        press: (spot) => pointTo(spot, true),
        scroll: (x, y) => {
          led.by((x / screenHeight) * 100);
          upDown.by(y);
        },
        led,
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });
  let shelves: HTMLElement;
  const upDown = new Steps((by) => rows[at + by] && go(by > 0 ? "down" : "up"));

  /** True: another row has come up. */
  function pointTo(spot: string, pressed: boolean): boolean {
    const [i, k] = spot.split(" ").map(Number);
    if (i !== at && !pressed) return false;
    const to = rows[i];
    const came = i !== at;
    if (came) cue("move");
    focus = { row: to.key, cards: { ...focus.cards, [to.key]: to.items[k].key } };
    return came;
  }

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = rows[at + (action === "up" ? -1 : 1)];
        if (!next) return cue("bump");
        focus = { ...focus, row: next.key };
        return;
      }
      case "left":
      case "right": {
        const next = row.items[cardAt(row) + (action === "left" ? -1 : 1)];
        if (!next) return cue("bump");
        focus = { row: row.key, cards: { ...focus.cards, [row.key]: next.key } };
        return;
      }
      case "confirm":
        return onConfirm(item, row);
      default:
        onAct(action, item, row);
    }
  }
</script>

<svelte:window bind:innerWidth={screenWidth} bind:innerHeight={screenHeight} />

<div class="told">
  <h2>{item.title}</h2>
  <!-- A part says it on its card. -->
  {#if !item.part}<p class="line">{item.line}</p>{/if}
  {#if item.text}<p class="text">{item.text}</p>{/if}
</div>

<main>
  <div class="rows" bind:this={shelves} style:transform="translateY({TOP_VH - tops[at]}vh)">
    {#each rows as row, i (row.key)}
      <section class:gone={i < at} style:top="{tops[i]}vh">
        <h3>{row.heading}</h3>
        {#if Math.abs(i - at) <= 1 || i === at + 2}
          <div class="track" class:led={i === at && led.at !== null} style:transform="translateX({-shift(row)}vh)">
            {#each near(row, pasts[i]) as { item: one, x } (one.key)}
              <div class="slot" data-spot="{i} {row.items.indexOf(one)}" style:left="{x}vh" style:width="{CARD[row.shape].width}vh" style:height="{cardHeight(row)}vh">
                {#if one.part}
                  <PartCard item={one} focused={i === at && one === item} />
                {:else}
                  <Card item={one} named={CARD[row.shape].named} focused={i === at && one === item} />
                {/if}
              </div>
            {/each}
          </div>
        {/if}
      </section>
    {/each}
  </div>
</main>

<style>
  .told {
    position: fixed;
    top: 16.5vh;
    left: var(--edge);
    max-width: 96vh;
  }

  h2,
  h3,
  p {
    margin: 0;
  }

  h2 {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    font-size: 5.4vh;
    font-weight: 600;
    line-height: 1.12;
  }

  .line {
    margin-top: 1.4vh;
    font-size: 2.2vh;
    font-weight: 600;
    opacity: 0.75;
  }

  .text {
    display: -webkit-box;
    margin-top: 1.4vh;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    font-size: 2.1vh;
    font-weight: 500;
    line-height: 1.5;
    opacity: 0.85;
  }

  main {
    position: fixed;
    inset: 0;
    overflow: hidden;
  }

  .rows {
    position: absolute;
    inset: 0;
    will-change: transform;
    transition: transform var(--motion-glide) var(--ease-glide);
  }

  section {
    position: absolute;
    right: var(--edge);
    left: var(--edge);
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .gone {
    opacity: 0;
  }

  h3 {
    height: 4.6vh;
    font-size: 2.5vh;
    font-weight: 700;
    line-height: 1.2;
  }

  .track {
    position: relative;
    will-change: transform;
    transition: transform var(--motion-glide) var(--ease-glide);
  }

  .slot {
    position: absolute;
    top: 0;
  }

  /* Two fingers take it along: close behind them, and softly to its end. */
  .track.led {
    transition-duration: var(--motion-micro);
    transition-timing-function: var(--ease-out);
  }
</style>
