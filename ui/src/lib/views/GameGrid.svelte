<script lang="ts" module>
  import type { Case } from "../shelfThemes.svelte";
  import type { Game } from "../types";

  /** A group of covers under one heading. */
  export interface GridSection {
    /** Unique among the sections. */
    key: string;
    heading: string;
    /** "letter": a big bold letter (A to Z); "shelf": a shelf's name. */
    style: "letter" | "shelf";
    games: Game[];
    /** Its games can be rearranged (options > Move). */
    movable?: boolean;
    /** A shelf pinned to Home: a house beside its name. */
    pinned?: boolean;
    /** What each of its games stands in (its own box, or the shelf's theme); plain covers without one. */
    boxOf?: (game: Game) => Case | null;
  }
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { flip } from "svelte/animate";
  import BoxTile from "../components/BoxTile.svelte";
  import Cover, { type CoverTag } from "../components/Cover.svelte";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import HomeMark from "../components/HomeMark.svelte";
  import TopVeil from "../components/TopVeil.svelte";
  import { standing, takeFloor, type Floor } from "../cursors.svelte";
  import { byFirstLetter } from "../grouping";
  import { cue } from "../audio";
  import { Hurry } from "../hurry.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { glide } from "../motion";
  import { nextInDirection, placeIn, type Place } from "../navigation";
  import { Led, takeSpots } from "../pointer.svelte";
  import { glide as glideSheet, type Glider } from "../scroll";
  import { settings } from "../settings.svelte";
  import { boxWidth, caseDepth, caseWidth } from "../shelfThemes.svelte";
  import { stage } from "../stage.svelte";

  // Games as a grid of covers: A to Z under big letters (Hidden games, Merge
  // stats), or in sections (the Library, A plays or installs, shelves first).
  // Only the wording, the grouping and what A does differ.
  interface Props {
    /** Grouped A to Z under big letters, unless `sections` is given. */
    games?: Game[];
    sections?: GridSection[];
    /** Heading while nothing is focused. */
    title: string;
    /** A line about all of them, under the buttons (how many there are). */
    summary?: string;
    /** Line under the focused game's title. */
    status: (game: Game) => string;
    /** What the buttons do for the focused game. */
    hints: (game: Game | undefined) => Hint[];
    /** Games carrying the house mark (on the home row). */
    marked?: (game: Game) => boolean;
    /** What the mark is: the house, or a tick while games are put on a shelf. */
    mark?: "home" | "tick";
    /** What is said along the foot of each cover (what it costs, on the wishlist). */
    tag?: (game: Game) => CoverTag | null;
    /** Said where there are none. */
    empty?: string;
    onConfirm: (game: Game, section: GridSection) => void;
    onBack: () => void;
    /** The options button on a game: with whether its section can be rearranged, and the section's key. */
    onOptions?: (game: Game, movable: boolean, section: string) => void;
    /** A game was moved within its section: the section's new order. */
    onMoved?: (section: GridSection, games: Game[]) => void;
    /** What has focus (bindable, so coming back to the screen lands there again). */
    focusKey?: string | null;
  }

  let {
    games = [],
    sections: given,
    title,
    summary = "",
    status,
    hints,
    marked = () => false,
    mark = "home",
    tag = () => null,
    empty = say.library.none,
    onConfirm,
    onBack,
    onOptions,
    onMoved,
    focusKey = $bindable(null),
  }: Props = $props();

  // While a game is carried (options > Move): its section's order on screen.
  let carrying = $state.raw<{ key: string; games: Game[] } | null>(null);
  // Carried while the right trigger is held: letting go puts it down.
  let grabbed = false;

  const sections = $derived.by(() => {
    const all: GridSection[] =
      given ?? byFirstLetter(games).map(({ letter, games }) => ({ key: letter, heading: letter, style: "letter", games }));
    return all
      .filter((section) => section.games.length > 0)
      .map((section) => (carrying?.key === section.key ? { ...section, games: carrying.games } : section));
  });

  // Every cover focus can rest on, in screen order.
  type Entry = { key: string; section: GridSection; game: Game };
  const entries = $derived(
    sections.flatMap((section): Entry[] =>
      section.games.map((game) => ({ key: `${section.key}/${game.id}`, section, game })),
    ),
  );

  // Focus is kept by identity, so it survives games moving or the list changing.
  // When its game leaves the list (hidden), focus moves on to the next game, or
  // the one before at the end.
  let lastIndex = 0;
  const index = $derived.by(() => {
    const at = entries.findIndex((entry) => entry.key === focusKey);
    return at !== -1 ? at : Math.max(Math.min(lastIndex, entries.length - 1), 0);
  });
  const entry = $derived(entries[index]);
  const focused = $derived(entry?.game);
  $effect(() => {
    lastIndex = index;
    if (entry && focusKey !== null && focusKey !== entry.key) focusKey = entry.key;
  });

  // Where every cover is, in the order of `entries`: read once whenever they
  // change (or the screen does), not on every press.
  type Spot = Place & { key: string };
  let sheet: HTMLElement;
  let spots = $state.raw<Spot[]>([]);
  let sheetHeight = $state(0);
  let screenWidth = $state(window.innerWidth);
  let screenHeight = $state(window.innerHeight);
  $effect(() => {
    void entries;
    void screenWidth;
    void screenHeight;
    spots = [...sheet.querySelectorAll<HTMLElement>("[data-key]")].map((slot) => ({ ...placeIn(sheet, slot), key: slot.dataset.key! }));
    sheetHeight = sheet.offsetHeight;
  });

  // The focused cover stands in the middle of the screen, but for the first and last ones.
  const spot = $derived(spots[index]);
  // Two fingers take the sheet anywhere.
  const led = new Led(
    () => (spot ? Math.max(Math.min(spot.y - screenHeight / 2, sheetHeight - screenHeight), 0) : 0),
    () => sheetHeight - screenHeight,
  );
  const top = $derived(led.now);
  let glider: Glider | undefined;
  $effect(() => {
    if (!spot) return;
    glider ??= glideSheet(sheet);
    glider.to(top, led.at !== null);
  });
  $effect(() => () => glider?.stop());

  // Up and down keep to where the cursor was across, also past a shorter row, for
  // as long as it does nothing else; held, the boxes on the way keep their spines out.
  let kept: { key: string; x: number } | null = null;
  const hurry = new Hurry();
  $effect(() => () => hurry.stop());

  // Only the games on the screen, and the rows just above and below it, are
  // drawn; the rest are empty places. So the Library opens as quickly with a
  // thousand games as with fifty.
  const NEAR_SCREENS = 1.2;
  /** Where the sheet is to a quarter of a screen: not every little move of it is a reason to look which. */
  const about = $derived((Math.round((top / screenHeight) * 4) / 4) * screenHeight);
  const drawn = $derived(
    new Set(spots.filter(({ y }) => Math.abs(y - about - screenHeight / 2) < screenHeight * NEAR_SCREENS).map(({ key }) => key)),
  );

  // Compact (a setting): boxes stand spines out, as on Home. The chosen one turns
  // to you, and those after it in its row stand aside.
  const places = $derived(new Map(spots.map((spot) => [spot.key, spot])));
  const FACED_NEAR = 3;
  const order = $derived(new Map(entries.map(({ key }, i) => [key, i])));
  const faced = (key: string) => [index, ...visited.map((key) => order.get(key) ?? 0)].some((at) => Math.abs((order.get(key) ?? 0) - at) <= FACED_NEAR);
  const boxIn = ({ section, game }: Entry) => section.boxOf?.(game) ?? null;
  /** What a section's games stand in, whether they can stand spines out (only where no plain cover is among them), and the height every one of them has the room of. */
  function standsIn({ games, boxOf }: GridSection) {
    const boxes = games.map((game) => boxOf?.(game) ?? null);
    const widest = Math.max(0, ...boxes.map((box) => (box ? openedBy(box) : 0)));
    return { boxes, some: boxes.some((box) => box !== null), compact: settings.compactShelves && boxes.every((box) => box !== null), widest, tallest: Math.max(...boxes.map((box) => box?.size ?? 1)) };
  }
  /** How much more a box takes once it faces you, as a share of a cover's height. */
  const openedBy = (box: Case) => caseWidth(box) - caseDepth(box);
  /** The boxes that face someone now, and how much more each takes. */
  const open = $derived(
    hurry.on
      ? []
      : entries.flatMap((one) => {
          const [box, place] = one.key === entry?.key || visited.includes(one.key) ? [boxIn(one), places.get(one.key)] : [];
          return box && place ? [{ ...place, more: openedBy(box) }] : [];
        }),
  );
  /** Room for boxes that face you: what they take, and as much air after each. */
  const roomFor = (boxes: { more: number }[]) => `(var(--cover-height) * ${boxes.reduce((sum, { more }) => sum + more, 0)} + var(--room) * ${boxes.length})`;
  function aside(key: string): string {
    const at = places.get(key);
    const beside = at ? open.filter(({ y }) => Math.abs(y - at.y) < 1) : [];
    if (!at || beside.length === 0) return "none";
    const [before, itself] = [beside.filter(({ x }) => x < at.x), beside.some((one) => one.key === key)];
    // There is room at the end of a full row for one; for more, all of it moves over by half of what they lack.
    const end = Math.max(...spots.filter(({ y }) => Math.abs(y - at.y) < 1).map(({ x, width }) => x + width / 2));
    const back = beside.length > 1 ? ` - max(0px, ${end - screenWidth * 0.95}px + ${roomFor(beside)}) / 2` : "";
    return `translateX(calc(${roomFor(before)} + var(--room) * ${itself ? 1 : 0}${back}))`;
  }

  // The other players' cursors (cursors.svelte.ts) go about on their own among
  // the games on the screen; going further, one of them leads and the sheet follows.
  const FLOOR = untrack(() => `grid ${title}`);
  const guestsOn = (key: string) => standing(FLOOR, key);
  /** The games they are on. */
  const visited = $derived(spots.filter(({ key }) => guestsOn(key).length > 0).map(({ key }) => key));
  const inSight = ({ y, height }: Spot) => y - height / 2 - top >= (screenHeight * FADE.from) / 100 && y + height / 2 - top <= screenHeight;
  /** Where each was across before it went up or down, by the game it came to. */
  const across = new Map<string, number>();
  const floor: Floor = {
    name: FLOOR,
    closed: () => carrying !== null,
    here: () => entry?.key ?? null,
    has: (key) => places.has(key) && inSight(places.get(key)!),
    step(from, to) {
      const at = places.get(from);
      if (!at) return "lead";
      const x = to === "up" || to === "down" ? (across.get(from) ?? at.x) : at.x;
      across.clear();
      const next = nextInDirection({ ...at, x }, spots, to);
      if (!next) return false;
      if (!inSight(next)) return "lead";
      if (to === "up" || to === "down") across.set(next.key, x);
      return { place: next.key };
    },
    enter: (key) => {
      focusKey = key;
      kept = null;
    },
  };

  /** Covers scrolling up fade out before they reach the header, between these (vh from the top). */
  const FADE = { from: 21, gone: 14 };

  $effect(() => {
    const stops = [
      onAction(handle),
      takeFloor(floor),
      takeSpots({
        root: () => sheet,
        here: () => entry?.key,
        choose,
        carries: () => carrying !== null,
        scroll: (_, y) => led.by(y),
        led,
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  /** A finger came onto it; one that is carried goes there, within its section. */
  function choose(key: string) {
    if (!carrying) {
      focusKey = key;
      kept = null;
      return;
    }
    const from = carrying.games.findIndex((game) => game === entry?.game);
    const to = carrying.games.findIndex((game) => `${carrying!.key}/${game.id}` === key);
    if (from === -1 || to === -1) return;
    const next = [...carrying.games];
    next.splice(to, 0, ...next.splice(from, 1));
    carrying = { key: carrying.key, games: next };
  }

  /** Options > Move on the focused game: picks it up within its section. */
  export function move() {
    if (!entry?.game || !entry.section.movable) return;
    focusKey = entry.key;
    carrying = { key: entry.section.key, games: [...entry.section.games] };
    grabbed = false;
    cue("pickup");
  }

  function handle(action: Action) {
    if (carrying) return carry(action, carrying);
    switch (action) {
      case "confirm":
        if (focused) onConfirm(focused, entry.section);
        break;
      case "back":
        onBack();
        break;
      case "options":
        if (focused && onOptions) onOptions(focused, entry.section.movable ?? false, entry.section.key);
        break;
      case "grab":
        if (!entry?.game || !entry.section.movable) return cue("bump");
        move();
        grabbed = true;
        break;
      case "drop":
      case "pause":
      case "previous":
      case "next":
        break;
      default: {
        const vertical = action === "up" || action === "down";
        const x = vertical && kept && kept.key === spot?.key ? kept.x : spot?.x;
        const next = spot && nextInDirection({ ...spot, x: x! }, spots, action);
        if (!next) return cue("bump");
        if (vertical) hurry.step();
        focusKey = next.key;
        kept = vertical ? { key: next.key, x: x! } : null;
      }
    }
  }

  // Left/right swap with the neighbour; up/down jump to the cover above or
  // below. Covers never leave their section.
  function carry(action: Action, held: { key: string; games: Game[] }) {
    const game = entry?.game;
    if (!game) return;
    const from = held.games.indexOf(game);
    switch (action) {
      case "left":
      case "right":
      case "up":
      case "down": {
        let to = from;
        if (action === "left" || action === "right") to += action === "left" ? -1 : 1;
        else {
          const target = spot && nextInDirection(spot, spots, action)?.key;
          to = held.games.findIndex((other) => `${held.key}/${other.id}` === target);
        }
        if (to < 0 || to >= held.games.length || to === from) return cue("bump");
        const next = [...held.games];
        next.splice(to, 0, ...next.splice(from, 1));
        carrying = { key: held.key, games: next };
        break;
      }
      case "drop":
        // Only the trigger that picked it up puts it down.
        if (!grabbed) break;
      // falls through
      case "confirm":
      case "options": {
        const section = sections.find((section) => section.key === held.key);
        if (section) onMoved?.(section, held.games);
        carrying = null;
        cue("drop");
        break;
      }
      case "back":
        carrying = null;
        break;
    }
  }

  const shownHints = $derived(
    carrying
      ? [
          { button: "move", label: say.common.move },
          { button: "confirm", label: say.common.place },
          { button: "back", label: say.common.cancel },
        ]
      : hints(focused),
  ) as Hint[];
</script>

<svelte:window bind:innerWidth={screenWidth} bind:innerHeight={screenHeight} />

<!-- Fixed above the scroller, which fades covers out beneath it. -->
<header>
  <div>
    <h1>{focused?.title ?? title}</h1>
    <p class="status">{focused ? status(focused) : ""}</p>
  </div>
  <div class="side">
    <Hints hints={shownHints} />
    {#if summary}<p class="status">{summary}</p>{/if}
  </div>
</header>

<main class="grid-view" class:masked={!stage.sheet} style:--from="{FADE.from}vh" style:--gone="{FADE.gone}vh">
  <div class="sheet" bind:this={sheet}>
    {#each sections as section (section.key)}
      {@const stands = standsIn(section)}
      <section>
        <h2 class={section.style}>
          {section.heading}
          {#if section.pinned}
            <!-- Pinned to Home: the house its games there carry, beside the name. -->
            <span class="pinned" aria-label={say.library.pinned}><HomeMark /></span>
          {/if}
        </h2>
        <div class="grid" class:boxes={stands.some} class:compact={stands.compact} style:--widest={stands.widest} style:--tallest={stands.tallest}>
          {#each section.games as game, i (game.id)}
            {@const box = stands.boxes[i]}
            {@const key = `${section.key}/${game.id}`}
            {@const focused = entry?.key === key}
            {@const held = carrying !== null && focused}
            <div
              class="slot"
              class:boxed={box}
              style:--box-width={box && boxWidth(box, stands.compact)}
              class:carried={held}
              data-key={key}
              data-spot={key}
              animate:flip={glide}
            >
              {#if drawn.has(key)}
                {#if !box}
                  <Cover {game} {focused} guests={guestsOn(key)} {held} marked={marked(game)} {mark} tag={tag(game)} />
                {:else if stands.compact}
                  <div class="stand" style:transform={aside(key)}>
                    <BoxTile {game} {box} focused={focused && !hurry.on} guests={hurry.on ? [] : guestsOn(key)} shelved faced={faced(key)} {held} marked={marked(game)} {mark} />
                  </div>
                {:else}
                  <BoxTile {game} {box} {focused} guests={guestsOn(key)} {held} marked={marked(game)} {mark} />
                {/if}
              {/if}
            </div>
          {/each}
        </div>
      </section>
    {:else}
      <p class="empty">{empty}</p>
    {/each}
  </div>
</main>
<TopVeil {...FADE} />

<style>
  .grid-view {
    position: fixed;
    inset: 0;
    overflow: hidden;
  }

  /* The theme shows through where they fade, instead of a solid band (over the sheet, TopVeil does it). */
  .masked {
    mask-image: linear-gradient(transparent var(--gone), #000 var(--from));
  }

  /* All of the covers: it slides up under the header (lib/scroll.ts). */
  .sheet {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    padding: 17vh var(--edge) 10vh;
    will-change: transform;
  }

  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2;
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    padding: 6vh var(--edge) 0;
  }

  h1 {
    margin: 0;
    font-size: 4.2vh;
    font-weight: 600;
  }

  .side {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
  }

  .status,
  .empty {
    margin: 0.6vh 0 0;
    color: var(--text-dim);
    font-size: 2.1vh;
  }

  h2 {
    width: fit-content;
    margin: 4vh 0 1.2vh;
    line-height: 1;
  }

  h2.letter {
    font-size: 5.5vh;
    font-weight: 800;
  }

  h2.shelf {
    display: flex;
    align-items: center;
    gap: 1.4vh;
    font-size: 3vh;
    font-weight: 700;
  }

  .pinned {
    width: 2.8vh;
    height: 2.8vh;
  }

  .grid {
    --cover-height: 24vh;
    display: flex;
    flex-wrap: wrap;
    /* Room above each row for the focused tile, which grows upwards. */
    gap: calc(var(--cover-height) * 0.12) var(--gap);
    /* Grown, it is still well clear of the name above. */
    padding: 2.6vh 0 1.2vh;
  }

  /* Boxes come nearer as they turn, so they need more. */
  .grid.boxes {
    padding-top: 3.7vh;
  }

  /* As large as its cover, drawn or not. */
  .slot {
    display: flex;
    width: calc(var(--cover-height) * 2 / 3);
    height: var(--cover-height);
  }

  /* Whatever their heights, they stand on the same shelf. */
  .boxes .slot {
    align-items: flex-end;
    height: calc(var(--cover-height) * var(--tallest));
  }

  .boxed {
    width: calc(var(--cover-height) * var(--box-width));
  }

  /* Spines side by side, with room at the end of each row for the one that faces you. */
  .grid.compact {
    --cover-height: 28vh;
    --room: 1.6vh;
    column-gap: 0.2vh;
    /* Among spines they only turn. */
    padding-top: 2.2vh;
    padding-right: calc(var(--cover-height) * var(--widest) + var(--room));
  }

  .stand {
    display: flex;
    flex: none;
    transition: transform var(--motion-glide) var(--ease-glide);
  }

  /* The carried game rides above the others: they pass underneath. */
  .carried {
    position: relative;
    z-index: 2;
  }
</style>
