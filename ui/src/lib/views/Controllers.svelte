<script lang="ts">
  import type { Game } from "../types";
  import { cue } from "../audio";
  import { batteryWatch } from "../batteries.svelte";
  import Field from "../browser/Field.svelte";
  import Keyboard from "../browser/Keyboard.svelte";
  import { erased, line, moved, typed, type Line } from "../browser/line";
  import Cover from "../components/Cover.svelte";
  import Hints from "../components/Hints.svelte";
  import PadSign from "../components/PadSign.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import Switch from "../components/Switch.svelte";
  import { choose, chosenFor, COLOUR_NAMES, colourOf, COLOURS, cursorOf, cursors, FRAMES, knownPads } from "../cursors.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { surface } from "../motion";
  import { takeSpots, tappable } from "../pointer.svelte";
  import { settings } from "../settings.svelte";

  // What each controller has of its own: the name, the colour and the look of
  // its cursor, whether that shows also while it is alone, and whether its light takes that colour. Under it is how that
  // looks round a game. It opens at the one in hand; the bumpers go to the others,
  // also to those that were here once and are away now, in grey. One that another
  // program makes up can be hidden: then it is nowhere but here, last in the list.
  interface Props {
    /** Some of these stand in the picture. */
    games: Game[];
    onBack: () => void;
  }

  let { games, onBack }: Props = $props();

  const NAME_LONG = 16;
  const SHOWN = 5;

  const charges = batteryWatch();
  let picked = $state<string | null>(null);
  const isHidden = (key: string) => chosenFor(key).hidden === true;
  const here = $derived(charges.all.filter(({ key }) => !isHidden(key)));
  /** Those that are connected, those that are not, the hidden ones. */
  const pads = $derived([
    ...here.map((charge) => ({ ...charge, here: true })),
    ...knownPads()
      .filter(({ key }) => !here.some((one) => one.key === key))
      .map(({ key, was }) => ({ ...was, key, id: -1, percent: null, charging: false, here: false }))
      .sort((one, other) => +isHidden(one.key) - +isHidden(other.key)),
  ]);
  type One = (typeof pads)[number];
  const pad = $derived(pads.find(({ key }) => key === picked) ?? pads.find(({ id }) => id === cursors.lead?.id) ?? pads[0]);
  /** One that is away has no place among the players: it goes by what was chosen, or by what it is. */
  const colourFor = (one: One) => (one.here ? colourOf(one.id) : (chosenFor(one.key).colour ?? "white"));
  const looks = (one: One) => (one.here ? cursorOf(one.id) : { id: -1, colour: COLOURS[colourFor(one)].screen, frame: chosenFor(one.key).frame ?? "line", name: chosenFor(one.key).name ?? one.name });
  const about = (one: One) => (one.here ? one.name + (one.percent === null ? "" : ` · ${one.percent}%`) : isHidden(one.key) ? say.controllers.hidden : say.controllers.away);
  /** So many are in the list at once; it goes along with the chosen one. */
  const LISTED = 5;
  const first = $derived(Math.max(0, Math.min(pads.indexOf(pad) - LISTED + 2, pads.length - LISTED)));
  const cursor = $derived(pad && looks(pad));
  const colour = $derived(pad ? colourFor(pad) : "white");
  /** The colours nobody else has chosen. */
  const free = $derived(COLOUR_NAMES.filter((one) => one === colour || !pads.some(({ key }) => key !== pad?.key && !isHidden(key) && chosenFor(key).colour === one)));
  /** The only one there is stays: it may be the one in hand. */
  const canHide = $derived(pad && pad.family !== "phone" && (!pad.here || here.length > 1));

  const ROWS = $derived([
    { key: "name", ...say.controllers.name },
    { key: "colour", ...say.controllers.colour },
    { key: "frame", ...say.controllers.frame },
    { key: "company", ...say.controllers.company },
    // Of those avalon lights, the ones with a colour in their light.
    ...(pad?.family === "playstation" ? [{ key: "light", ...say.controllers.light }] : []),
  ] as const);
  let at = $state(0);
  const row = $derived(ROWS[Math.min(at, ROWS.length - 1)]);

  /** The name while it is being written. */
  let written = $state<Line | null>(null);
  $effect(() => {
    if (written) return;
    const stops = [onAction(handle), takeSpots({ root: () => list, here: () => `${ROWS.indexOf(row)}`, choose: (spot) => (at = Number(spot)) })];
    return () => stops.reverse().forEach((stop) => stop());
  });
  let list = $state<HTMLElement>();
  /** What a finger does on one of a row's own. */
  const does = (what: () => void) =>
    tappable(() => {
      cue("move");
      what();
    });

  function handle(action: Action) {
    switch (action) {
      case "previous":
      case "next": {
        const next = pads[pads.indexOf(pad) + (action === "next" ? 1 : -1)];
        if (!next) return cue("bump");
        picked = next.key;
        return;
      }
      case "up":
      case "down": {
        const next = ROWS.indexOf(row) + (action === "up" ? -1 : 1);
        if (!pad || !ROWS[next]) return cue("bump");
        at = next;
        return;
      }
      case "left":
      case "right":
        return change(action === "left" ? -1 : 1, false);
      case "confirm":
        return change(1, true);
      case "options":
        return hide();
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }

  /** It is hidden, or it is here again. */
  function hide() {
    if (!canHide) return cue("bump");
    const hidden = !isHidden(pad.key);
    cue(hidden ? "toggleOff" : "toggleOn");
    // It goes to its new place in the list, and stays chosen.
    picked = pad.key;
    choose(pad.key, "hidden", hidden || undefined);
  }

  /** A takes the next one, round and round; to the sides it ends. */
  function change(by: 1 | -1, round: boolean) {
    if (!pad) return cue("bump");
    const next = <T,>(all: readonly T[], now: T): T | undefined => {
      const to = all.indexOf(now) + by;
      return round ? all[to % all.length] : all[to];
    };
    if (row.key === "name") {
      if (!round) return cue("bump");
      written = line(chosenFor(pad.key).name);
    } else if (row.key === "company") {
      const company = !chosenFor(pad.key).company;
      cue(company ? "toggleOn" : "toggleOff");
      choose(pad.key, "company", company || undefined);
    } else if (row.key === "light") {
      if (!settings.padLight) return cue("bump");
      const dark = !chosenFor(pad.key).dark;
      cue(dark ? "toggleOff" : "toggleOn");
      choose(pad.key, "dark", dark || undefined);
    } else if (row.key === "colour") {
      const to = next(free, colour);
      if (to) choose(pad.key, "colour", to);
      else cue("bump");
    } else {
      const to = next(FRAMES, cursor.frame);
      if (to) choose(pad.key, "frame", to);
      else cue("bump");
    }
  }

  function write(next: Line) {
    if ([...next.text].length > NAME_LONG) return cue("bump");
    written = next;
  }

  function named() {
    if (pad) choose(pad.key, "name", written?.text.trim() || undefined);
    cue("add");
    written = null;
  }
</script>

<header>
  <ScreenTitle place="settings" name={say.settings.controllers.name} />
  <Hints
    hints={[
      row.key === "name" || row.key === "light" || row.key === "company" ? { button: "confirm", label: row.key === "name" ? say.controllers.write : say.settings.toggle } : { button: "move", label: row.name },
      ...(pads.length > 1 ? [{ button: "bumpers" as const, label: say.controllers.others }] : []),
      ...(canHide ? [{ button: "options" as const, label: isHidden(pad.key) ? say.controllers.unhide : say.controllers.hide }] : []),
      { button: "back", label: say.common.back },
    ]}
  />
</header>

{#if pad}
  <main style:--own={cursor.colour}>
    <ul class="pads">
      {#each pads.slice(first, first + LISTED) as one (one.key)}
        {@const { name, colour } = looks(one)}
        <li class:chosen={one === pad} class:away={!one.here} {@attach does(() => (picked = one.key))} style:--own={colour}>
          <span class="sign"><PadSign kind={one.model ?? one.family} percent={one.percent} charging={one.charging} away={!one.here} /></span>
          <div>
            <b>{name}</b>
            <small>{about(one)}</small>
          </div>
        </li>
      {/each}
    </ul>

    <ul class="rows" bind:this={list}>
      {#each ROWS as { key, name, about }, i (key)}
        <li class="framed pane" data-spot={i} class:focused={row.key === key} class:dim={key === "light" && !settings.padLight}>
          <div class="what">
            <b>{name}</b>
            <small>{about}</small>
          </div>
          {#if key === "name"}
            <span class="value">{cursor.name}</span>
          {:else if key === "colour"}
            <div class="swatches">
              {#each COLOUR_NAMES as one (one)}
                <i {@attach does(() => free.includes(one) && choose(pad.key, "colour", one))} class:chosen={one === colour} class:taken={!free.includes(one)} style:background={COLOURS[one].screen}></i>
              {/each}
            </div>
          {:else if key === "frame"}
            <div class="frames">
              {#each FRAMES as one (one)}
                <span {@attach does(() => choose(pad.key, "frame", one))} class:chosen={one === cursor.frame}>{say.controllers.frames[one]}</span>
              {/each}
            </div>
          {:else if key === "company"}
            <Switch on={chosenFor(pad.key).company === true} label={name} />
          {:else}
            <Switch on={settings.padLight && !chosenFor(pad.key).dark} label={name} />
          {/if}
        </li>
      {/each}
    </ul>

    <div class="shown">
      {#each games.slice(0, SHOWN) as game, i (game.id)}
        <div class="cover"><Cover {game} guests={i === 1 ? [cursor] : []} /></div>
      {/each}
    </div>
  </main>
{:else}
  <p class="none">{say.controllers.none}</p>
{/if}

{#if written}
  <div class="veil" transition:surface={{ by: "0px" }}></div>
  <div class="ask" transition:surface={{ by: "3vh" }}>
    <h2>{say.controllers.nameTitle}</h2>
    <Field {written} chosen plain hint={say.controllers.nameHint} />
  </div>
  <Keyboard
    enter={say.common.save}
    what={say.controllers.nameTitle}
    text={written.text}
    suggests={false}
    typist={{
      type: (text) => written && write(typed(written, text)),
      erase: () => written && write(erased(written)),
      enter: named,
      move: (by) => written && (written = moved(written, by)),
      step: () => "nothing",
      close: () => (written = null),
    }}
  />
{/if}

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 5vh var(--edge) 0;
  }

  main {
    position: fixed;
    inset: 15vh var(--edge) 0;
    display: grid;
    grid-template: auto 1fr / 46vh 1fr;
    gap: 4vh;
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: 1.2vh;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2.4vh;
    height: 8.6vh;
    padding: 0 2.8vh;
  }

  b {
    display: block;
    font-size: 2.5vh;
    font-weight: 700;
  }

  small {
    display: block;
    margin-top: 0.5vh;
    font-size: 1.8vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.62);
  }

  /* The chosen one is lit from its own colour's side. */
  .pads li::before,
  .pads li::after {
    content: "";
    position: absolute;
    z-index: -1;
    inset: 0;
    background: rgb(255 255 255 / 0.1);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .pads li::after {
    right: auto;
    width: 0.6vh;
    background: var(--own);
  }

  .pads .chosen::before,
  .pads .chosen::after {
    opacity: 1;
  }

  .sign {
    --pad: 4.4vh;
    display: flex;
    color: var(--own);
  }

  .away b {
    color: rgb(244 244 245 / 0.4);
  }

  .pads div {
    min-width: 0;
  }

  .pads b,
  .pads small {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .rows li {
    justify-content: space-between;
    background: rgb(255 255 255 / 0.06);
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .rows .dim {
    opacity: 0.35;
  }

  .value,
  .frames {
    font-size: 2.3vh;
    font-weight: 600;
  }

  .swatches {
    display: flex;
    gap: 1.4vh;
  }

  i {
    width: 4vh;
    height: 4vh;
    outline: 0.3vh solid transparent;
    outline-offset: 0.45vh;
  }

  i.chosen {
    outline-color: var(--text);
  }

  i.taken {
    opacity: 0.2;
  }

  .frames {
    display: flex;
    gap: 4vh;
  }

  .frames span {
    opacity: 0.45;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .frames .chosen {
    opacity: 1;
  }

  .shown {
    grid-column: 1 / -1;
    display: flex;
    justify-content: center;
    gap: 2.6vh;
    padding-top: 2vh;
  }

  .cover {
    width: 16vh;
    height: 24vh;
  }

  .none {
    position: fixed;
    top: 46vh;
    left: 0;
    right: 0;
    margin: 0;
    font-size: 2.6vh;
    font-weight: 600;
    text-align: center;
  }

  .veil {
    position: fixed;
    z-index: 2;
    inset: 0;
    background: rgb(3 5 11 / 0.94);
  }

  .ask {
    position: fixed;
    z-index: 2;
    top: 18vh;
    left: 50%;
    width: 90vh;
    margin-left: -45vh;
  }

  h2 {
    margin: 0 0 2.4vh;
    font-size: 3.4vh;
    font-weight: 600;
  }
</style>
