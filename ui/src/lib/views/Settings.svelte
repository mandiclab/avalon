<script lang="ts" module>
  import { spokeAnew } from "../settings.svelte";

  // Where Settings was left, so coming back to it (from Hidden games) lands on the same row.
  // Started anew for another language, it is back on the row that chose it.
  const remembered: { category: string; path: string[] } = spokeAnew ? { category: "system", path: ["language"] } : { category: "display", path: [] };

  /** Settings opens on the new version the next time it comes. */
  export function openOnUpdate(): void {
    Object.assign(remembered, { category: "system", path: ["version"] });
  }

  // The Addons tab, only in editions with addons; otherwise this code is
  // dropped from the bundle (see vite.config.ts).
  const AddonManager = __ADDONS__ ? import("../../addons/AddonManager.svelte").then((module) => module.default) : null;
</script>

<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade, type TransitionConfig } from "svelte/transition";
  import { cue } from "../audio";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import MadeBy from "../components/MadeBy.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { readGallery, gallery } from "../gallery.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { duration } from "../motion";
  import { Led, takeSpots, type Spots } from "../pointer.svelte";
  import { readScreens } from "../screens.svelte";
  import { setSetting, settings } from "../settings.svelte";
  import { settingsPages, type Does, type Page, type Row } from "../settings/pages.svelte";
  import SettingRow from "../settings/SettingRow.svelte";
  import { readSound } from "../sound.svelte";
  import { stage } from "../stage.svelte";
  import { THEMES } from "../themes";

  // Settings: the categories in a column on the left, the chosen one's rows on
  // the right, each on one line (settings/pages.svelte.ts says what there is).
  // What a row needs said is at the foot of the screen, only while it is
  // chosen. A row with an arrow goes further in, in the same place. Up/down
  // choose; right or A goes in, left or B comes back out one step; left/right
  // set a volume and the theme. The Addons tab holds the addon manager itself.
  interface Props extends Does {
    onBack: () => void;
  }

  let { onBack, ...does }: Props = $props();

  // svelte-ignore state_referenced_locally
  const categories = settingsPages(does);

  let category = $state(Math.max(categories.findIndex(({ id }) => id === remembered.category), 0));
  /** The rows gone through, by their ids, to the chosen one; none: the cursor is on the categories. */
  let path = $state.raw(remembered.path);
  $effect(() => {
    Object.assign(remembered, { category: categories[category].id, path });
  });

  const inRows = $derived(path.length > 0);
  const inAddons = $derived(categories[category].addons === true);
  /** Which page is open: the rows gone into, without the chosen one. */
  const into = $derived(path.slice(0, -1));
  const page = $derived.by(() => {
    let open: Page = categories[category];
    for (const id of into) {
      const row = open.rows().flat().find((row) => row.id === id);
      if (row && "page" in row) open = row.page;
    }
    return open;
  });
  const groups = $derived(page.rows().filter((group) => group.length > 0));
  const rows = $derived(groups.flat());
  const index = $derived(Math.max(rows.findIndex(({ id }) => id === path.at(-1)), 0));
  const row = $derived<Row | undefined>(rows[index]);

  // They may have changed elsewhere since the last time.
  $effect(() => {
    if (stage.front) readSound().catch(() => {});
  });
  readScreens().catch(() => {});
  if (gallery.ready === null) readGallery().catch(() => {});

  // Rows stand as far from each other as the categories do, groups a little further (vh).
  const ROW = 7.2;
  const APART = 2;
  /** As much of them is seen at once. */
  const SEEN = 72;
  const head = $derived(into.length > 0 ? ROW : 0);
  const tops = $derived(groups.flatMap((group, g) => group.map((_, i) => ({ g, i }))).map(({ g }, at) => head + at * ROW + g * APART));
  const most = $derived(Math.max((tops.at(-1) ?? 0) + ROW - SEEN, 0));
  // The next one is in view too. A touchpad (lib/pointer.svelte.ts): two fingers take them.
  const led = new Led(() => clamp((tops[index] ?? 0) + 2 * ROW - SEEN, most), () => most);

  // The addon manager while it is the tab shown, and what its buttons do.
  let manager = $state<{ handle: (action: Action) => void; spots: Spots } | null>(null);
  let addonHints = $state<Hint[]>([]);

  /** Where what comes now comes from: from below (another category), or from the side it is gone to. */
  let from = $state<"below" | "right" | "left">("below");

  let main: HTMLElement;
  const TAB = "tab ";
  $effect(() => {
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => main,
        here: () => (!inRows ? `${TAB}${category}` : inAddons ? manager?.spots.here?.() : row?.id),
        choose: (spot) => {
          if (spot.startsWith(TAB)) {
            const next = Number(spot.slice(TAB.length));
            if (next !== category || into.length > 0) led.free();
            from = next === category ? "left" : "below";
            path = [];
            if (next !== category) left = null;
            category = next;
          } else if (inAddons) {
            path = ["addons"];
            manager?.spots.choose?.(spot);
          } else path = [...into, spot];
        },
        slide: (_, part) => row && "level" in row && slideTo(row, part),
        scroll: (x, y) => (inAddons ? manager?.spots.scroll?.(x, y) : led.by((y / innerHeight) * 100)),
        get led() {
          return [led, ...((manager?.spots.led as Led | undefined) ? [manager!.spots.led as Led] : [])];
        },
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function handle(action: Action) {
    if (inRows && inAddons) manager?.handle(action);
    else if (inRows) handleRows(action);
    else handleCategories(action);
  }

  /** The row a category was left on, until another is looked at. */
  let left: string | null = null;

  function handleCategories(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = clamp(category + (action === "up" ? -1 : 1), categories.length - 1);
        if (next === category) return cue("bump");
        from = "below";
        category = next;
        left = null;
        break;
      }
      case "right":
      case "confirm":
        if (inAddons && !manager) return cue("bump");
        path = [inAddons ? "addons" : (left ?? rows[0].id)];
        cue("move");
        break;
      case "left":
        cue("bump");
        break;
      case "back":
        onBack();
        break;
    }
  }

  function handleRows(action: Action) {
    if (!row) return goOut();
    switch (action) {
      case "up":
      case "down": {
        const next = clamp(index + (action === "up" ? -1 : 1), rows.length - 1);
        if (next === index) return cue("bump");
        path = [...into, rows[next].id];
        break;
      }
      case "left":
      case "right": {
        const step = action === "left" ? -1 : 1;
        if ("level" in row) return stepLevel(row, step);
        if ("theme" in row) return stepTheme(step);
        if (action === "left") return goOut();
        if ("page" in row || "open" in row) return choose(row);
        cue("bump");
        break;
      }
      case "confirm":
        return choose(row);
      case "back":
        return goOut();
    }
  }

  function choose(row: Row) {
    if ("page" in row) return goInto(row.page);
    if ("open" in row) return row.open();
    if ("act" in row) return row.act();
    if ("pick" in row) {
      // Out first: what it shows at once waits for the next press.
      goOut("add");
      return row.pick();
    }
    if ("flip" in row) {
      cue(row.on ? "toggleOff" : "toggleOn");
      return row.flip();
    }
    if (!("toggle" in row)) return cue("bump");
    setSetting(row.toggle, !settings[row.toggle]);
    cue(settings[row.toggle] ? "toggleOn" : "toggleOff");
  }

  /** Into a row's own page, on what is chosen there. */
  function goInto(next: Page) {
    next.ask?.().catch(() => {});
    const there = next.rows().flat();
    from = "right";
    led.free();
    path = [...into, rows[index].id, (there.find((row) => "pick" in row && row.picked) ?? there[0]).id];
    cue("menuOpen");
  }

  /** One step back: to the row that opened this page, or to the categories. */
  function goOut(sound: "menuClose" | "add" = "menuClose") {
    if (into.length === 0) {
      left = inAddons ? null : (path.at(-1) ?? null);
      path = [];
      return cue("move");
    }
    from = "left";
    led.free();
    path = into;
    cue(sound);
  }

  type Level = Extract<Row, { level: number }>;

  function stepLevel(row: Level, step: number) {
    const next = clamp(Math.round(row.level * row.steps) + step, row.steps) / row.steps;
    if (next === row.level) return cue("bump");
    // It answers itself, at the new level.
    cue(null);
    row.set(next);
  }

  /** A finger on the bar: by twentieths. */
  function slideTo(row: Level, part: number) {
    const next = Math.round(part * 20) / 20;
    if (next !== row.level) row.set(next);
  }

  function stepTheme(step: number) {
    const next = THEMES[THEMES.findIndex(({ id }) => id === settings.theme) + step];
    if (!next) return cue("bump");
    setSetting("theme", next.id);
  }

  function clamp(value: number, max: number): number {
    return Math.min(Math.max(value, 0), max);
  }

  const back: Hint = { button: "back", label: say.common.back };
  const hints = $derived.by((): Hint[] => {
    if (inRows && inAddons) return addonHints;
    if (!inRows || !row) return [{ button: "confirm", label: say.common.open }, back];
    if ("level" in row) return [{ button: "move", label: say.common.volume }, back];
    if ("theme" in row) return [{ button: "move", label: row.name }, back];
    const label = "act" in row ? row.label : "toggle" in row || "flip" in row ? say.settings.toggle : "pick" in row ? say.common.choose : say.common.open;
    return label ? [{ button: "confirm", label }, back] : [back];
  });

  // What comes moves a little into place, from where it was gone to; what was
  // there only fades, quickly, so the two never crowd each other.
  function arrive(_node: Element, { leaving }: { leaving: boolean }): TransitionConfig {
    if (leaving) return { duration: duration.micro, css: (t) => `opacity: ${t}` };
    const way = { below: "0, 2vh", right: "3vh, 0", left: "-3vh, 0" }[from].split(", ");
    return {
      duration: duration.element,
      easing: cubicOut,
      css: (t, u) => `opacity: ${t}; transform: translate(calc(${way[0]} * ${u}), calc(${way[1]} * ${u}))`,
    };
  }
</script>

<header>
  <ScreenTitle place="settings" name={say.places.settings} />
  <Hints {hints} />
</header>

<main class="settings" bind:this={main}>
  <ul class="categories">
    {#each categories as item, i (item.id)}
      <li class="category" data-spot="tab {i}" data-stay class:chosen={category === i} class:focused={!inRows && category === i}>
        <div class="plate framed pane" class:focused={!inRows && category === i}></div>
        <svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={item.icon} /></svg>
        <span class="category-name">{item.name}</span>
      </li>
    {/each}
  </ul>

  <div class="rows-pane" class:resting={!inRows}>
    {#key `${category} ${into.join(" ")}`}
      <div class="tab" in:arrive={{ leaving: false }} out:arrive={{ leaving: true }}>
        {#if inAddons && AddonManager}
          {#await AddonManager then Manager}
            <Manager bind:this={manager} run={does.run} active={inRows} onHints={(hints) => (addonHints = hints)} onBack={goOut} />
          {/await}
        {:else}
          <div class="page" class:led={led.at !== null} style:transform="translateY({-led.now}vh)">
            {#if into.length > 0}<h2>{page.name}</h2>{/if}
            {#each groups as group, g (g)}
              <ul>
                {#each group as row (row.id)}
                  <li data-spot={row.id}><SettingRow {row} focused={inRows && rows[index]?.id === row.id} /></li>
                {/each}
              </ul>
            {/each}
          </div>
        {/if}
      </div>
    {/key}
  </div>
</main>

<!-- In line with the icons above it. -->
<div class="made-by"><MadeBy /></div>

<div class="about" aria-live="polite">
  {#key row?.id}
    {#if inRows && !inAddons && row?.about}
      <p in:fade={{ duration: duration.element }} out:fade={{ duration: duration.micro }}>{row.about}</p>
    {/if}
  {/key}
</div>

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 5vh var(--edge) 0;
  }

  .settings {
    --column: 38vh;
    --between: 4vh;
    position: fixed;
    inset: 0;
    display: flex;
    gap: var(--between);
    padding: 17vh var(--edge) 0;
    overflow: hidden;
    mask-image: linear-gradient(transparent 14vh, #000 17vh, #000 89vh, transparent 92vh);
  }

  ul,
  h2,
  p {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* The categories: a column of names with their icons; the chosen one sits on
     a plate, the rest wait dimmed. */
  .categories {
    display: flex;
    flex-direction: column;
    gap: 0.6vh;
    flex: none;
    width: var(--column);
    padding-top: 1vh;
  }

  .category {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2vh;
    height: 6.6vh;
    padding: 0 2.6vh;
    color: var(--text-dim);
    transition:
      transform var(--motion-element) var(--ease-out),
      color var(--motion-micro) var(--ease-out);
  }

  .category.chosen {
    color: var(--text);
  }

  .category.focused {
    z-index: 1;
    transform: scale(1.025);
  }

  .plate {
    position: absolute;
    inset: 0;
    background: rgb(255 255 255 / 0.06);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .category.chosen .plate {
    opacity: 1;
  }

  .icon {
    position: relative;
    flex: none;
    width: 3vh;
    height: 3vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linejoin: miter;
  }

  .category-name {
    position: relative;
    font-size: 2.4vh;
    font-weight: 600;
    white-space: nowrap;
  }

  /* The chosen category's settings; quieter while the cursor is on the categories. */
  .rows-pane {
    display: grid;
    align-content: start;
    flex: 1;
    min-width: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .rows-pane.resting {
    opacity: 0.6;
  }

  /* What was there before and what comes share one place. */
  .tab {
    grid-area: 1 / 1;
    min-width: 0;
  }

  .page {
    display: flex;
    flex-direction: column;
    gap: 2vh;
    padding-top: 1vh;
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* Two fingers take it along: close behind them, and softly to its end. */
  .page.led {
    transition-duration: var(--motion-micro);
  }

  .page li {
    height: 7.2vh;
    padding-bottom: 0.6vh;
  }

  /* The name of a page further in, over the names of its rows. */
  h2 {
    height: 5.2vh;
    padding-left: 3vh;
    font-size: 2.4vh;
    font-weight: 700;
    line-height: 4.4vh;
  }

  /* On one line at the foot: who makes it, and what there is to say of the chosen row. */
  .made-by,
  .about {
    position: fixed;
    bottom: 4vh;
    left: calc(var(--edge) + 2.6vh);
    font-size: 2.4vh;
    color: var(--text-dim);
  }

  .about {
    right: var(--edge);
    left: calc(var(--edge) + 45vh);
    display: grid;
    align-items: end;
    font-size: 2.2vh;
    font-weight: 500;
    line-height: 1.2;
    color: rgb(244 244 245 / 0.8);
  }

  p {
    grid-area: 1 / 1;
  }
</style>
