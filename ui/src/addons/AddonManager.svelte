<script lang="ts">
  import { fade } from "svelte/transition";
  import type { Hint } from "../lib/components/Hints.svelte";
  import Switch from "../lib/components/Switch.svelte";
  import { cue } from "../lib/audio";
  import type { Action } from "../lib/input";
  import { say } from "../lib/lang";
  import { duration } from "../lib/motion";
  import { Led, type Spots } from "../lib/pointer.svelte";
  import { addonUrl, addons, type Addon, type AddonSetting } from "./api";
  import { refreshAddons } from "./host.svelte";

  // The addon manager: every installed addon as a long row, one under the
  // other, with its picture, name, maker and what it does. On the right a pill
  // switches it on or off, and the three lines open its options: the addon's
  // own settings (from its addon.json) as a row of squares with their symbols,
  // lit while on, then open folder and uninstall. The first row
  // installs a new addon, from the internet or from this computer.
  //
  // It is the Addons tab of Settings: Settings passes it the buttons while
  // the cursor is in it (`active`) and shows its hints; left from the
  // switches, or B, goes back out to the tabs.
  interface Props {
    /** Runs a task, showing its error if it fails. */
    run: (task: () => Promise<unknown>) => Promise<void>;
    /** The cursor is in the list (otherwise it rests, nothing focused). */
    active: boolean;
    /** What the buttons do here now, for Settings to show. */
    onHints: (hints: Hint[]) => void;
    onBack: () => void;
  }

  let { run, active, onHints, onBack }: Props = $props();

  interface Option {
    label: string;
    /** Line icon on a 24 grid. */
    icon: string;
    /** Cannot be undone (uninstalling): a red bar, and asked once more first. */
    danger?: boolean;
    run: () => void;
  }

  // Line icons, drawn like the rest of avalon's.
  const ICONS = {
    globe: "M12 3a9 9 0 1 0 0 18 9 9 0 1 0 0-18zM3.5 9h17M3.5 15h17M12 3c-3.5 4-3.5 14 0 18M12 3c3.5 4 3.5 14 0 18",
    computer: "M3 4.5h18v11.5H3zM8 20h8M12 16v4",
    folder: "M3 5.5h6.5l2 2.5H21v11H3z",
    trash: "M4 7h16M9.5 7V4h5v3M6 7l1 13h10l1-13M10 11v5.5M14 11v5.5",
    // Two sliders, as on the Settings tile.
    setting: "M3 7.5h10M17 7.5h4M13 5.5h4v4h-4zM3 16.5h4M11 16.5h10M7 14.5h4v4H7z",
  };

  let list = $state<Addon[]>([]);
  // Row 0 installs; the addons follow.
  let index = $state(0);
  let part = $state<"toggle" | "options">("toggle");
  // The open menu (install choices or an addon's options): which one is chosen.
  let menu = $state<number | null>(null);
  // In the settings' squares (the menu's first line when the addon has any): which one.
  let column = $state(0);
  let confirming = $state(false);
  let notice = $state<string | null>(null);

  const focused = $derived(index > 0 ? list[index - 1] : undefined);

  const reload = () => run(async () => (list = await addons.list()));
  reload();

  const installOptions: Option[] = [
    { label: say.addons.internet, icon: ICONS.globe, run: () => (notice = say.addons.soon) },
    { label: say.addons.computer, icon: ICONS.computer, run: () => installLocal() },
  ];

  const addonOptions = (addon: Addon): Option[] => [
    { label: say.addons.folder, icon: ICONS.folder, run: () => run(() => addons.openFolder(addon.id)) },
    { label: confirming ? say.common.sure : say.game.uninstall, icon: ICONS.trash, danger: true, run: () => uninstall(addon) },
  ];

  const options = $derived(focused ? addonOptions(focused) : installOptions);

  // A setting without a symbol of its own gets avalon's: two sliders.
  const OWN_SYMBOL = `data:image/svg+xml,${encodeURIComponent(
    `<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='#000' stroke-width='1.6'><path d='${ICONS.setting}'/></svg>`,
  )}`;
  // The addon's settings, each a square with its symbol drawn in one colour from its shape.
  const toggles = $derived(
    (focused?.settings ?? []).map((setting) => ({
      setting,
      on: focused?.values[setting.id] === true,
      symbol: setting.icon ? addonUrl(focused!.id, setting.icon) : OWN_SYMBOL,
    })),
  );
  // The menu's lines: the squares first when there are any, then the bars.
  const squaresLine = $derived(toggles.length > 0 ? 1 : 0);
  const onSquares = $derived(squaresLine === 1 && menu === 0);

  async function refresh() {
    await reload();
    await run(refreshAddons);
  }

  const hints: Hint[] = $derived(
    confirming
      ? [
          { button: "confirm", label: say.game.uninstall },
          { button: "back", label: say.common.cancel },
        ]
      : menu !== null
      ? [
          { button: "confirm", label: onSquares ? say.settings.toggle : say.common.select },
          { button: "back", label: say.common.close },
        ]
      : [
          { button: "confirm", label: !focused ? say.addons.installIt : part === "options" ? say.common.options : say.settings.toggle },
          { button: "back", label: say.common.back },
        ],
  );

  $effect(() => onHints(hints));

  /** A button pressed while the cursor is in the list. */
  export function handle(action: Action) {
    if (menu !== null) return choose(action, menu);
    switch (action) {
      case "up":
      case "down": {
        const next = Math.min(Math.max(index + (action === "up" ? -1 : 1), 0), list.length);
        if (next === index) cue("bump");
        index = next;
        break;
      }
      case "left":
        // From the switch (or the install row), out to the tabs.
        if (!focused || part === "toggle") return onBack();
        part = "toggle";
        break;
      case "right":
        if (!focused || part === "options") cue("bump");
        if (focused) part = "options";
        break;
      case "confirm":
        if (focused && part === "toggle") toggle(focused);
        else menu = 0;
        break;
      case "back":
        onBack();
        break;
    }
  }

  function choose(action: Action, at: number) {
    switch (action) {
      case "left":
      case "right": {
        if (!onSquares) return cue("bump");
        const next = Math.min(Math.max(column + (action === "left" ? -1 : 1), 0), toggles.length - 1);
        if (next === column) cue("bump");
        column = next;
        break;
      }
      case "up":
      case "down":
        menu = Math.min(Math.max(at + (action === "up" ? -1 : 1), 0), squaresLine + options.length - 1);
        if (menu === at) cue("bump");
        confirming = false;
        notice = null;
        break;
      case "confirm":
        if (onSquares) flip(focused!, toggles[column].setting);
        else options[at - squaresLine].run();
        break;
      case "back":
        // Asked whether to uninstall, B only says no; otherwise it closes the menu.
        if (confirming) confirming = false;
        else closeMenu();
        break;
    }
  }

  function closeMenu() {
    menu = null;
    column = 0;
    confirming = false;
    notice = null;
  }

  async function installLocal() {
    closeMenu();
    await run(async () => {
      const added = await addons.install();
      if (!added) return;
      list = await addons.list();
      index = list.findIndex((addon) => addon.id === added.id) + 1;
    });
    await run(refreshAddons);
  }

  async function uninstall(addon: Addon) {
    // Asks once more before anything is deleted.
    if (!confirming) {
      confirming = true;
      return;
    }
    closeMenu();
    await run(() => addons.uninstall(addon.id));
    await refresh();
    index = Math.min(index, list.length);
  }

  /** Turns one of the addon's own settings on or off; the menu stays open. */
  async function flip(addon: Addon, setting: AddonSetting) {
    const on = addon.values[setting.id] !== true;
    addon.values[setting.id] = on;
    cue(on ? "toggleOn" : "toggleOff");
    await run(() => addons.setSetting(addon.id, setting.id, on));
    await run(refreshAddons);
  }

  async function toggle(addon: Addon) {
    // Shown at once; the switch is saved and the addon started or stopped.
    addon.enabled = !addon.enabled;
    cue(addon.enabled ? "toggleOn" : "toggleOff");
    await run(() => addons.setEnabled(addon.id, addon.enabled));
    await refresh();
  }

  // The list glides so the focused row stays in view.
  const VISIBLE_ABOVE = 3;
  /** Rows gone up; two fingers take them anywhere. */
  const led = new Led(() => Math.max(0, index - VISIBLE_ABOVE), () => list.length + 1 - ROWS_SEEN);
  const ROWS_SEEN = 5;
  /** A row and the gap after it. */
  const ROW_VH = 14.2;

  /** For a touchpad: a row, or in it its switch or its options; in an open menu what that has. */
  export const spots: Spots = {
    here: () =>
      menu !== null ? (onSquares ? `square ${column}` : `option ${menu - squaresLine}`) : focused ? `${part} ${index}` : `toggle ${index}`,
    choose: (spot) => {
      const [what, at] = [spot.split(" ")[0], Number(spot.split(" ")[1])];
      if (what === "square" || what === "option") {
        const line = what === "square" ? 0 : at + squaresLine;
        if (line !== menu) [confirming, notice] = [false, null];
        menu = line;
        if (what === "square") column = at;
        return;
      }
      // An open menu is left with B, or by going to another row.
      if (menu !== null && at === index) return;
      closeMenu();
      index = at;
      part = what as "toggle" | "options";
    },
    scroll: (_, y) => led.by((y / innerHeight) * (100 / ROW_VH)),
    led,
  };
</script>

{#snippet optionsMenu()}
  <div class="menu" transition:fade={{ duration: duration.element }}>
    {#if toggles.length > 0}
      <!-- The settings: squares with their symbols, lit while on; the chosen one is named under them. -->
      <div class="squares" class:active={onSquares}>
        <ul>
          {#each toggles as toggle, t (toggle.setting.id)}
            <li
              class="square"
              data-spot="square {t}"
              class:on={toggle.on}
              class:chosen={onSquares && column === t}
              aria-label="{toggle.setting.name}: {toggle.on ? say.common.on : say.common.off}"
            >
              <span class="fill"></span>
              <img class="glyph" src={toggle.symbol} alt="" />
            </li>
          {/each}
        </ul>
        <p class="caption">{toggles[column]?.setting.name}</p>
      </div>
    {/if}
    <ul class="bars">
      {#each options as option, o (option.label)}
        <li data-spot="option {o}" class:chosen={menu === o + squaresLine} class:danger={option.danger}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d={option.icon} /></svg>
          {menu === o + squaresLine && notice ? notice : option.label}
        </li>
      {/each}
    </ul>
  </div>
{/snippet}

<div class="manager">
  <ul class="rows" class:led={led.at !== null} style:--offset={led.now}>
    <li class="row" data-spot="toggle 0" class:focused={active && index === 0}>
      <div class="plate"></div>
      <div class="icon plus">
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v16M4 12h16" /></svg>
      </div>
      <div class="text">
        <span class="name">{say.addons.install}</span>
        <span class="meta">{say.addons.installAbout}</span>
      </div>
      <div class="controls">
        {#if index === 0 && menu !== null}
          {@render optionsMenu()}
        {/if}
      </div>
    </li>

    {#each list as addon, i (addon.id)}
      {@const rowFocused = active && index === i + 1}
      <li class="row" data-spot="toggle {i + 1}" class:focused={rowFocused} class:off={!addon.enabled}>
        <div class="plate">
          {#if addon.banner}
            <div class="banner" style:background-image="url('{addonUrl(addon.id, addon.banner)}')"></div>
          {/if}
        </div>
        <div class="icon">
          {#if addon.icon}
            <img src={addonUrl(addon.id, addon.icon)} alt="" />
          {/if}
        </div>
        <div class="text">
          <span class="name">{addon.name}</span>
          <span class="meta">{addon.author} · {addon.version}{addon.linked ? ` · ${say.addons.linked}` : ""}</span>
          {#if addon.description}
            <span class="description">{addon.description}</span>
          {/if}
        </div>

        <div class="controls">
          <Switch on={addon.enabled} chosen={rowFocused && part === "toggle" && menu === null} />
          <div class="options" data-spot="options {i + 1}" class:chosen={rowFocused && part === "options"} aria-label={say.common.options}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16" /></svg>
          </div>
          {#if rowFocused && menu !== null}
            {@render optionsMenu()}
          {/if}
        </div>
      </li>
    {/each}
  </ul>
</div>

<style>
  /* In the Settings pane, the list fills its place; Settings clips and fades its top. */
  .manager {
    min-width: 0;
  }

  .rows {
    --row: 12vh;
    --row-gap: 2.2vh;
    display: flex;
    flex-direction: column;
    gap: var(--row-gap);
    margin: 0;
    padding: 1vh 0;
    list-style: none;
    transform: translateY(calc(var(--offset) * -1 * (var(--row) + var(--row-gap))));
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* Two fingers take it along: close behind them, and softly to its end. */
  .rows.led {
    transition-duration: var(--motion-micro);
  }

  /* A focused row grows a little on every side, like a focused game. */
  .row {
    position: relative;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
    display: flex;
    align-items: center;
    gap: 2.6vh;
    height: var(--row);
    padding: 0 3vh 0 2vh;
  }

  .row.focused {
    z-index: 1;
    transform: scale(1.025);
  }

  /* The row's surface and outline. */
  .plate {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: rgb(255 255 255 / 0.06);
    outline: 0.35vh solid transparent;
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  .focused .plate {
    outline-color: var(--accent);
  }

  /* The addon's own wide picture, behind the row, fading in from the left so
     the name stays readable. */
  .banner {
    position: absolute;
    inset: 0;
    background-size: cover;
    background-position: center;
    opacity: 0.5;
    mask-image: linear-gradient(90deg, transparent 15%, #000 75%);
    pointer-events: none;
  }

  .icon {
    position: relative;
    flex: none;
    width: 8vh;
    height: 8vh;
    background: rgb(255 255 255 / 0.08);
  }

  .icon img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .icon.plus {
    display: grid;
    place-items: center;
    background: none;
    outline: 0.25vh solid rgb(255 255 255 / 0.5);
    outline-offset: -0.25vh;
  }

  svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: square;
  }

  .icon.plus svg {
    width: 4vh;
    height: 4vh;
  }

  .text {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 0.5vh;
    min-width: 0;
    flex: 1;
  }

  .name {
    font-size: 2.4vh;
    font-weight: 700;
  }

  .meta,
  .description {
    font-size: 1.5vh;
    font-weight: 500;
    color: var(--text-dim);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .description {
    font-size: 1.6vh;
    color: rgb(244 244 245 / 0.75);
  }

  /* Switched off: the addon steps back, like a game that is not installed. */
  .icon,
  .text,
  .banner {
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .off .icon,
  .off .text {
    opacity: 0.45;
  }

  .off .banner {
    opacity: 0.2;
  }

  .controls {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2.4vh;
  }

  /* The chosen control gets a white ring around it. */
  .options {
    outline: 0.3vh solid transparent;
    outline-offset: 0.6vh;
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  .options.chosen {
    outline-color: var(--accent);
  }

  .options {
    display: grid;
    place-items: center;
    width: 4.6vh;
    height: 4.6vh;
  }

  .options svg {
    width: 3.4vh;
    height: 3.4vh;
    stroke-width: 1.8;
  }

  /* Menus open under the row's right end: the settings' squares, then bars
     of dark glass as in the system menu, the chosen one a little larger. */
  .menu {
    position: absolute;
    top: calc(100% + 3.4vh);
    right: 0;
    z-index: 3;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 1.6vh;
  }

  .squares ul,
  .bars {
    display: flex;
    gap: 1vh;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .squares ul {
    gap: 1.2vh;
  }

  .bars {
    flex-direction: column;
  }

  /* Dark glass. Off: a faint line and symbol. On: lit, both of them bright.
     The chosen one stands a little larger, in the white frame. */
  .square {
    position: relative;
    width: 6.4vh;
    height: 6.4vh;
    background: var(--glass);
    box-shadow: inset 0 0 0 0.15vh var(--glass-line);
    transition: transform var(--motion-element) var(--ease-out);
  }

  .square::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    outline-offset: -0.15vh;
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .square.chosen {
    transform: scale(1.1);
  }

  .square.chosen::after {
    opacity: 1;
  }

  .fill,
  .glyph {
    position: absolute;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .fill {
    inset: 0;
    background: rgb(255 255 255 / 0.24);
    box-shadow: inset 0 0 0 0.15vh rgb(255 255 255 / 0.7);
    opacity: 0;
  }

  /* Any symbol in white, from its shape. */
  .glyph {
    inset: 20%;
    width: 60%;
    height: 60%;
    object-fit: contain;
    filter: brightness(0) invert(1);
    opacity: 0.4;
  }

  .on .fill,
  .on .glyph {
    opacity: 1;
  }

  /* The chosen square's name, under the squares; faint while a bar is chosen. */
  .caption {
    width: fit-content;
    margin: 1vh 0 0 auto;
    padding: 0.3vh 0.9vh;
    background: var(--glass);
    font-size: 1.7vh;
    font-weight: 600;
    text-align: right;
    opacity: 0.45;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .squares.active .caption {
    opacity: 1;
  }

  .bars li {
    display: flex;
    position: relative;
    align-items: center;
    gap: 1.4vh;
    width: 34vh;
    padding: 1.3vh 2vh;
    background: var(--glass);
    box-shadow: inset 0 0 0 0.15vh var(--glass-line);
    font-size: 1.9vh;
    font-weight: 700;
    white-space: nowrap;
    transform-origin: right center;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .bars li::after {
    content: "";
    position: absolute;
    inset: 0;
    background: var(--glass-chosen);
    outline: 0.35vh solid var(--accent);
    outline-offset: -0.15vh;
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .bars li.chosen {
    transform: scale(1.06);
  }

  .bars li.chosen::after {
    opacity: 1;
  }

  /* What cannot be undone is red. */
  .bars li.danger {
    background: var(--danger);
  }

  .bars svg {
    flex: none;
    width: 2.6vh;
    height: 2.6vh;
    stroke-width: 1.8;
  }
</style>
