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
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { readGallery, gallery } from "../gallery.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { rounded, stepped } from "../loudness";
  import { duration } from "../motion";
  import { Led, takeSpots, type Spots } from "../pointer.svelte";
  import { readScreens } from "../screens.svelte";
  import { setSetting, settings } from "../settings.svelte";
  import { settingsPages, type Does, type Row } from "../settings/pages.svelte";
  import SettingRow from "../settings/SettingRow.svelte";
  import { readSound } from "../sound.svelte";
  import { stage } from "../stage.svelte";
  import { THEMES } from "../themes";

  // Settings: the categories in a column on the left, the chosen one's rows on
  // the right, each on one line (settings/pages.svelte.ts says what there is).
  // What a row needs said is at the foot of the screen, only while it is
  // chosen. A row with more in it opens where it stands: its card grows down and
  // carries what is under it along. One is open at a time. Up/down choose; right
  // or A opens, left or B closes, and then goes back to the categories;
  // left/right set a volume and the theme. Short names to choose from do not open
  // anything: they stand in the row itself, where its value was, and left/right
  // go along them. The Addons tab holds the addon manager itself.
  interface Props extends Does {
    onBack: () => void;
  }

  let { onBack, ...does }: Props = $props();

  // svelte-ignore state_referenced_locally
  const categories = settingsPages(does);

  let category = $state(Math.max(categories.findIndex(({ id }) => id === remembered.category), 0));
  /** The chosen row, by its id and those of the rows it is in; none: the cursor is on the categories. */
  let path = $state.raw(remembered.path);
  /** The row that is open, the same way (and with it those it is in). */
  let open = $state.raw(remembered.path.slice(0, -1));
  $effect(() => {
    Object.assign(remembered, { category: categories[category].id, path });
  });

  const inRows = $derived(path.length > 0);
  const inAddons = $derived(categories[category].addons === true);

  // How tall it all is (vh). Rows stand as far from each other as the
  // categories do, groups a little further; inside a card they are closer.
  const LINE = 6.6;
  const BETWEEN = 0.6;
  const APART = 2;
  const INNER = { line: 5.6, apart: 0.8, end: 1.2 };
  /** A name and what it is set to are never far apart. */
  const WIDE = 100;
  /** As much of all of it is seen at once. */
  const SEEN = 72;

  /** Where everything stands: a row, how far down in its card or on the page, and what is in it. */
  interface Cell {
    path: string[];
    key: string;
    row: Row;
    y: number;
    /** From the top of the page. */
    top: number;
    /** The row itself, and with what is open in it. */
    line: number;
    tall: number;
    open: boolean;
    inside?: Block;
    /** What is in it are short names, that have room in the row itself. */
    inline: boolean;
  }
  interface Block {
    cells: Cell[];
    tall: number;
    /** Short names to choose from: side by side. */
    strip: boolean;
    /** How wide they are, side by side or under each other (vh). */
    wide?: number;
  }

  const within = (outer: string[], inner: string[]) => outer.every((id, i) => id === inner[i]);
  const WIDTH = 1.25;
  const wideAs = (name: string) => name.length * WIDTH + 3.6;

  function lay(groups: Row[][], parent: string[], top: number): Block {
    const rows = groups.flat();
    const inner = parent.length > 0;
    const picks = inner && rows.every((row) => "pick" in row);
    const room = Math.min(WIDE, (innerWidth / innerHeight) * 90 - 42) - 12;
    const side = picks ? rows.reduce((sum, { name }) => sum + wideAs(name), 3) : 0;
    const strip = picks && side <= room;
    const line = inner ? INNER.line : LINE;
    let y = 0;
    const cells = groups.filter((group) => group.length > 0).flatMap((group, g) => {
      if (g > 0) y += inner ? INNER.apart : APART;
      return group.map((row): Cell => {
        const at = [...parent, row.id];
        const opened = "page" in row && at.length <= open.length && within(at, open);
        const inside = "page" in row ? lay(row.page.rows(), at, top + y + line) : undefined;
        const inline = !!inside?.strip && inside.wide! + row.name.length * 1.4 + 2 <= room;
        const cell = { path: at, key: at.join("/"), row, y, top: top + y, line, tall: line + (opened && !inline ? inside!.tall : 0), open: opened, inside, inline };
        if (!strip) y += cell.tall + (inner ? 0 : BETWEEN);
        return cell;
      });
    });
    return { cells, tall: (strip ? line : y) + (inner ? INNER.end : 0), strip, wide: strip ? side : picks ? Math.max(...rows.map(({ name }) => wideAs(name))) + 8 : undefined };
  }

  const block = $derived(lay(categories[category].rows(), [], 0));
  /** All that can be chosen now, from the top; a line of names is one of them, by what is chosen in it. */
  type Stop = Cell | Cell[];
  const stopsOf = ({ cells, strip }: Block): Stop[] =>
    strip ? [cells] : cells.flatMap((cell) => [...(cell.open && cell.inline ? [] : [cell]), ...(cell.open ? stopsOf(cell.inside!) : [])]);
  const stops = $derived(stopsOf(block));
  const index = $derived(
    Math.max(
      stops.findIndex((stop) => [stop].flat().some(({ key }) => key === path.join("/"))),
      0,
    ),
  );
  /** The line of names the cursor is on. */
  const line = $derived.by(() => {
    const stop = stops[index];
    return Array.isArray(stop) ? stop : null;
  });
  const cell = $derived(line ? (line.find(({ key }) => key === path.join("/")) ?? line[0]) : (stops[index] as Cell | undefined));
  const row = $derived(cell?.row);
  /** What is open around the chosen row, the innermost last. */
  const opened = ({ cells }: Block): Cell[] => cells.filter((cell) => cell.open).flatMap((cell) => [cell, ...opened(cell.inside!)]);
  const around = $derived(opened(block).filter((one) => one.path.length < path.length && within(one.path, path)));
  const about = $derived(row?.about ?? (row && "pick" in row ? around.at(-1)?.row.about : undefined));

  // They may have changed elsewhere since the last time.
  $effect(() => {
    if (stage.front) readSound().catch(() => {});
  });
  readScreens().catch(() => {});
  if (gallery.ready === null) readGallery().catch(() => {});

  const most = $derived(Math.max(block.tall - BETWEEN - SEEN, 0));
  /** The next one is in view too; inside a card all of it, if it fits. */
  function natural(): number {
    if (!cell) return 0;
    const card = around[0];
    const foot = Math.max(cell.top + cell.tall + LINE, card && card.tall <= SEEN ? card.top + card.tall : 0);
    return clamp(foot - SEEN, most);
  }
  // A touchpad (lib/pointer.svelte.ts): two fingers take them.
  const led = new Led(natural, () => most);

  // The addon manager while it is the tab shown, and what its buttons do.
  let manager = $state<{ handle: (action: Action) => void; spots: Spots } | null>(null);
  let addonHints = $state<Hint[]>([]);

  let main: HTMLElement;
  const TAB = "tab ";
  $effect(() => {
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => main,
        here: () => (!inRows ? `${TAB}${category}` : inAddons ? manager?.spots.here?.() : cell?.key),
        choose: (spot) => {
          if (spot.startsWith(TAB)) {
            const next = Number(spot.slice(TAB.length));
            path = [];
            if (next !== category) show(next);
          } else if (inAddons) {
            path = ["addons"];
            manager?.spots.choose?.(spot);
          } else path = spot.split("/");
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
  let left: string[] | null = null;

  function show(next: number) {
    led.free();
    category = next;
    open = [];
    left = null;
  }

  function handleCategories(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = clamp(category + (action === "up" ? -1 : 1), categories.length - 1);
        if (next === category) return cue("bump");
        show(next);
        break;
      }
      case "right":
      case "confirm":
        if (inAddons && !manager) return cue("bump");
        path = inAddons ? ["addons"] : (left ?? [block.cells[0].row.id]);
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
    if (!row || !cell) return leave();
    switch (action) {
      case "up":
      case "down": {
        const next = clamp(index + (action === "up" ? -1 : 1), stops.length - 1);
        if (next === index) return cue("bump");
        const stop = stops[next];
        making = false;
        // A line of names closes behind the cursor; a card stays, it is on the way.
        if (line) shut(around.at(-1)!);
        path = Array.isArray(stop) ? pickedOf(stop).path : stop.path;
        break;
      }
      case "left":
      case "right": {
        const step = action === "left" ? -1 : 1;
        if (line) {
          const next = line[line.indexOf(cell) + step];
          if (!next) return cue("bump");
          path = next.path;
          break;
        }
        if ("level" in row) return stepLevel(row, step);
        if ("theme" in row) return stepTheme(step);
        if (action === "left") return goOut();
        if (cell.open) return goInto(cell);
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
    if ("page" in row) return cell!.open ? goOut() : goInto(cell!);
    if ("open" in row) return row.open();
    if ("act" in row) return row.act();
    if ("pick" in row) {
      // Closed first: what it shows at once waits for the next press.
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

  /** Room is being made or taken back: the page goes along with it. */
  let making = $state(false);

  const pickedOf = (cells: Cell[]) => cells.find(({ row }) => "pick" in row && row.picked) ?? cells[0];

  /** Opens a row, if it is not yet, and goes to what is chosen in it. */
  function goInto(cell: Cell) {
    if (!cell.open && "page" in cell.row) cell.row.page.ask?.().catch(() => {});
    making = true;
    led.free();
    open = cell.path;
    path = pickedOf(cell.inside!.cells).path;
    cue("menuOpen");
  }

  function shut(cell: Cell) {
    making = true;
    led.free();
    open = cell.path.slice(0, -1);
  }

  /** One step back: what is open here closes; with nothing open, to the categories. */
  function goOut(sound: "menuClose" | "add" = "menuClose") {
    const here = cell?.open ? cell : around.at(-1);
    if (inAddons || !here) return leave();
    shut(here);
    path = here.path;
    cue(sound);
  }

  function leave() {
    left = inAddons || !inRows ? null : path;
    path = [];
    cue("move");
  }

  /** What a finger finds it by, while it is there to be found. */
  const seen = ({ path, key, open: opened, inline }: Cell) => ((path.length === 1 || within(path.slice(0, -1), open)) && !(opened && inline) ? key : undefined);

  type Level = Extract<Row, { level: number }>;

  function stepLevel(row: Level, step: number) {
    const next = stepped(row.level, step);
    if (next === null) return cue("bump");
    // It answers itself, at the new level.
    cue(null);
    row.set(next);
  }

  /** A finger on the bar. */
  function slideTo(row: Level, part: number) {
    const next = rounded(part);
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
    const label = "act" in row ? row.label : "toggle" in row || "flip" in row ? say.settings.toggle : "pick" in row || cell?.inline ? say.common.choose : cell?.open ? say.common.close : say.common.open;
    return label ? [{ button: "confirm", label }, back] : [back];
  });

  // Another category rises a little into place; what was there only fades,
  // quickly, so the two never crowd each other.
  function arrive(_node: Element, { leaving }: { leaving: boolean }): TransitionConfig {
    if (leaving) return { duration: duration.micro, css: (t) => `opacity: ${t}` };
    return { duration: duration.element, easing: cubicOut, css: (t, u) => `opacity: ${t}; transform: translateY(${2 * u}vh)` };
  }
</script>

<header>
  <ScreenTitle place="settings" name={say.places.settings} />
  <Hints {hints} />
</header>

<!-- Rows, each where it stands. One that opens has a card behind it, drawn at its
     full height behind a door: the door slides down as the rows under it do, and
     what is in the card stands still. Only transforms move. Short names have no
     card: they come in at the end of their row, in place of its value. -->
{#snippet rowsOf(block: Block)}
  <ul class="block" class:strip={block.strip} class:narrow={block.wide && !block.strip} style:--wide="{block.wide}vh">
    {#each block.cells as cell (cell.key)}
      {@const focused = inRows && cell.key === path.join("/")}
      {#if block.strip}
        <li class="pick framed pane" class:focused class:picked={"pick" in cell.row && cell.row.picked} data-spot={seen(cell)}>
          {cell.row.name}
          {#if "pick" in cell.row && cell.row.picked}
            <svg viewBox="0 0 24 24" role="img" aria-label={say.common.on}><path d="M4.5 12.5l5 5L19.5 7" /></svg>
          {/if}
        </li>
      {:else}
        <li class="cell" style:transform="translateY({cell.y}vh)" in:fade={{ duration: duration.element }} out:fade={{ duration: duration.micro }}>
          {#if cell.inside && !cell.inline}
            <div class="door" class:opened={cell.open} style:transform="translateY(calc({cell.tall}vh - var(--card)))">
              <div class="card" class:bare={cell.path.length > 1} style:transform="translateY(calc(var(--card) - {cell.tall}vh))" style:padding-top="{cell.line}vh">
                <div class="inside">{@render rowsOf(cell.inside)}</div>
              </div>
            </div>
          {/if}
          <div class="line" style:height="{cell.line}vh" data-spot={seen(cell)}>
            <SettingRow row={cell.row} {focused} open={cell.open} bare={(cell.inside && !cell.inline) || cell.path.length > 1} inner={cell.path.length > 1} inline={cell.inline} />
          </div>
          {#if cell.inside && cell.inline}
            <div class="choices" class:opened={cell.open} style:height="{cell.line}vh">{@render rowsOf(cell.inside)}</div>
          {/if}
        </li>
      {/if}
    {/each}
  </ul>
{/snippet}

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
    {#key category}
      <div class="tab" in:arrive={{ leaving: false }} out:arrive={{ leaving: true }}>
        {#if inAddons && AddonManager}
          {#await AddonManager then Manager}
            <Manager bind:this={manager} run={does.run} active={inRows} onHints={(hints) => (addonHints = hints)} onBack={goOut} />
          {/await}
        {:else}
          <div class="page" class:led={led.at !== null} class:making style:transform="translateY({-led.now}vh)">{@render rowsOf(block)}</div>
        {/if}
      </div>
    {/key}
  </div>
</main>

<div class="about" aria-live="polite">
  {#key about}
    {#if inRows && !inAddons && about}
      <p in:fade={{ duration: duration.element }} out:fade={{ duration: duration.micro }}>{about}</p>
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
    max-width: 100vh;
    padding-top: 1vh;
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* Two fingers take it along: close behind them, and softly to its end. */
  .page.led {
    transition-duration: var(--motion-micro);
  }

  /* All that makes room moves as one. */
  .page.making,
  .cell,
  .door,
  .card {
    transition: transform var(--motion-glide) var(--ease-scene);
  }

  .block {
    position: relative;
  }

  .cell {
    position: absolute;
    inset: 0 0 auto;
  }

  .line {
    position: relative;
  }

  /* Taller than any card gets; a little wider, for the light of what is chosen in it. */
  .door {
    --card: 120vh;
    position: absolute;
    top: 0;
    left: -2vh;
    right: -2vh;
    height: var(--card);
    padding: 0 2vh;
    overflow: hidden;
    pointer-events: none;
  }

  .card {
    height: 100%;
    background: rgb(255 255 255 / 0.06);
  }

  .card.bare {
    background: none;
  }

  /* Its rows in line with its own name and value. */
  .inside {
    --row-end: 1.8vh;
    margin: 0 1.2vh 0 5.8vh;
    opacity: 0;
    visibility: hidden;
    transition:
      opacity var(--motion-element) var(--ease-out),
      visibility 0s var(--motion-glide);
  }

  .card.bare .inside {
    margin: 0;
  }

  .opened > .card > .inside {
    opacity: 1;
    visibility: visible;
    transition-delay: 0s;
    pointer-events: auto;
  }

  .narrow {
    max-width: 100%;
    width: var(--wide);
  }

  /* Short names at the end of their row, the last one ending where its value did. */
  .choices {
    position: absolute;
    top: 0;
    right: calc(var(--row-end, 3vh) - 1.8vh);
    display: flex;
    align-items: center;
    opacity: 0;
    visibility: hidden;
    transition:
      opacity var(--motion-element) var(--ease-out),
      visibility 0s var(--motion-element);
  }

  .choices.opened {
    opacity: 1;
    visibility: visible;
    transition-delay: 0s;
  }

  .strip {
    display: flex;
  }

  .pick {
    display: flex;
    align-items: center;
    gap: 1vh;
    height: 4.4vh;
    padding: 0 1.8vh;
    font-size: 2.1vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.66);
    white-space: nowrap;
    transition: color var(--motion-micro) var(--ease-out);
  }

  .pick.picked,
  .pick.focused {
    color: var(--text);
  }

  .pick svg {
    width: 2.4vh;
    height: 2.4vh;
    margin-right: -0.4vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
  }

  /* At the foot: what there is to say of the chosen row. */
  .about {
    position: fixed;
    right: var(--edge);
    bottom: 4vh;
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
