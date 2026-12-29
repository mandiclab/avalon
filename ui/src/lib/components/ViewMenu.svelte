<script lang="ts" module>
  import type { MenuPlace } from "../menuCubes.svelte";
  import type { Player } from "../players.svelte";

  /** Where the menu leads. */
  export type Destination = "search" | MenuPlace;

  /** Which player its card was left on. */
  let last: Player["id"] | null = null;
</script>

<script lang="ts">
  import { onDestroy } from "svelte";
  import { flip } from "svelte/animate";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import { AWAY_ICONS, STAY, sureOptions, type Away } from "../away";
  import { batteryWatch } from "../batteries.svelte";
  import SiteIcon from "../browser/SiteIcon.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { addCube, cubeKey, inMenu, isUsual, menuCubes, menuOffers, moveCube, putCube, removeCube, titleOf, urlOf, usualCubes, type MenuCube } from "../menuCubes.svelte";
  import { duration, glide } from "../motion";
  import { homePin, openPlayers } from "../players.svelte";
  import { seekBy, seekTo } from "../seeking.svelte";
  import { setSetting, settings } from "../settings.svelte";
  import { Led, takeSpots } from "../pointer.svelte";
  import { RESTART } from "../shapes";
  import { readSound, setComputerVolume, sound, stepVolume } from "../sound.svelte";
  import type { GoingAway } from "../stage.svelte";
  import type { Game } from "../types";
  import Batteries from "./Batteries.svelte";
  import Hints, { type Hint } from "./Hints.svelte";
  import Menu, { type MenuOption } from "./Menu.svelte";
  import PlaceIcon from "./PlaceIcon.svelte";
  import PlayerCard, { type Part } from "./PlayerCard.svelte";
  import Speaker from "./Speaker.svelte";

  // The View button's menu, from the left: the search as the bar it opens; one
  // player for all that is open to be heard (players.svelte.ts), the bumpers
  // changing which of them it shows, how far that one is, and how loud it is by itself; how loud the computer is, chosen as the menu opens, so
  // left and right are the volume at once, as on a remote; the cubes, avalon's
  // places at first, and whatever of those, the browser's apps and the user's sites
  // they put there and in what order (the options button, or the right trigger held to carry one); and apart from those the way out: the computer asleep or
  // restarted, avalon left, the computer off. X and the bumpers are for the
  // player wherever the cursor is. Over it all is how full the controllers are.
  interface Props {
    games: Map<string, Game>;
    onTravel: (to: Destination) => void;
    /** To an app or a site of the browser. */
    onVisit: (url: string) => void;
    /** Out of avalon, or the computer off: the same goodbye as the main menu's. */
    onPower: (next: GoingAway) => void;
    onSleep: () => void;
    /** What plays in front, under the menu: a page, a film. */
    front?: Player | null;
    onClose: () => void;
  }

  let { games, onTravel, onVisit, onPower, onSleep, front = null, onClose }: Props = $props();

  /** A cube goes by `cubeKey`. */
  type Key = "search" | "volume" | Part | Away | `${MenuCube["kind"]} ${string}`;

  const ACROSS = 4;
  /** From silence to all there is, as the computer's. */
  const LOUD_STEPS = 20;
  const AWAY: { next: Away; name: string }[] = [
    { next: "sleep", name: say.power.sleep },
    { next: "restart", name: say.viewMenu.restart },
    { next: "exit", name: say.viewMenu.exit },
    { next: "shutdown", name: say.viewMenu.shutdown },
  ];
  /** Where the cursor comes into the way out from the top of the menu: one press up is leaving avalon. */
  const EXIT_COLUMN = AWAY.findIndex(({ next }) => next === "exit");

  const batteries = batteryWatch();
  /** A computer with nothing to play on has no volume. */
  let silent = $state(false);
  readSound().then(() => (silent = sound.volume === null), () => (silent = true));
  const players = $derived([...(front ? [front] : []), ...openPlayers()]);
  let which = $state(last);
  /** The one in the card; when it is gone, the first there is. */
  const player = $derived(players.find(({ id }) => id === which) ?? players[0]);
  /** Which way the card last turned. */
  let way = $state<1 | -1>(1);
  let card = $state<ReturnType<typeof PlayerCard>>();
  const buttons = $derived<Part[]>([...(player?.close ? ["close" as const] : []), "previous", "play", "next", "pin"]);

  const cubes = $derived(menuCubes());
  /** All that can be among them is shown in place of the menu, those that are with a tick. What is put in goes after
      `after`; what was taken out and is wanted again goes back where it was. */
  let adding = $state.raw<{ after: MenuCube | undefined; taken: Map<string, number> } | null>(null);
  let offers = $state.raw<MenuCube[]>([]);
  const inRows = (cubes: MenuCube[]) => Array.from({ length: Math.ceil(cubes.length / ACROSS) }, (_, row) => cubes.slice(row * ACROSS, (row + 1) * ACROSS).map((cube) => cubeKey(cube) as Key));

  const rows = $derived<Key[][]>(adding ? inRows(offers) : [["search"], ...(player ? [["open" as const], ...(player.seek ? [["seek" as const]] : []), buttons, ["loud" as const]] : []), ...(silent ? [] : [["volume" as const]]), ...inRows(cubes), AWAY.map(({ next }) => next)]);
  let chosen = $state<Key | null>(null);
  /** What is chosen; at first, and when what was has gone meanwhile, the volume. */
  const focus = $derived(chosen !== null && rows.some((row) => row.includes(chosen!)) ? chosen : adding ? rows[0]?.[0] : silent ? "search" : "volume");
  const cube = $derived((adding ? offers : cubes).find((one) => cubeKey(one) === focus));

  // More rows than there is room for slide by, whole ones, so the chosen one is seen.
  let room = $state(0);
  let offered = $state(0);
  const SIDE_VH = 10.6;
  const GAP_VH = 0.8;
  const fits = (room: number) => Math.max(Math.floor(((room / innerHeight) * 100 + GAP_VH) / (SIDE_VH + GAP_VH) + 0.01), 1);
  const slid = (cubes: MenuCube[], room: number) => {
    const row = Math.floor(cubes.findIndex((one) => cubeKey(one) === focus) / ACROSS);
    return room ? Math.max(row + 1 - fits(room), 0) * (SIDE_VH + GAP_VH) : 0;
  };
  /** Or by two fingers: the one of the two that is seen. */
  const led = new Led(
    () => (adding ? slid(offers, offered) : slid(cubes, room)),
    () => (Math.ceil((adding ? offers : cubes).length / ACROSS) - fits(adding ? offered : room)) * (SIDE_VH + GAP_VH),
  );

  /** The chosen cube is carried to another place; `held`: by the trigger, for as long as it is pulled. */
  let carried = $state(false);
  let held = false;
  let asked = $state(false);
  /** This way out was chosen: whether they are sure is asked first. */
  let leaving = $state<Away | null>(null);
  /** The column the cursor keeps as it goes through the cubes. */
  let column = 0;

  // It listens from when it sets off to come in until it sets off to go: what is
  // pressed as it slides away is for the screen under it.
  let deaf = () => {};
  function listen() {
    deaf();
    [chosen, column] = [null, 0];
    // On what is heard, else where it was left.
    which = players.find(({ playing }) => playing)?.id ?? last;
    [adding, carried, asked, leaving] = [null, false, false, null];
    led.free();
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => panel,
        here: () => focus,
        carries: () => carried,
        choose: (spot) => {
          const at = (adding ? offers : cubes).findIndex((one) => cubeKey(one) === spot);
          // One that is carried goes there.
          if (carried && at !== -1) moveCube(cube!, at - cubes.findIndex((one) => cubeKey(one) === focus));
          else if (!carried) chosen = spot as Key;
          if (at !== -1) column = at % ACROSS;
        },
        slide: (spot, part) => {
          if (spot === "seek") return void (player && seekTo(player, part));
          const level = Math.round(part * LOUD_STEPS) / LOUD_STEPS;
          if (spot === "loud") player?.volume.set(level);
          else if (level !== sound.volume) setComputerVolume(level).catch(() => {});
        },
        scroll: (_, y) => led.by((y / innerHeight) * 100),
        led,
        outside: true,
      }),
    ];
    deaf = () => stops.reverse().forEach((stop) => stop());
  }
  let panel = $state<HTMLElement>();
  onDestroy(() => deaf());

  function step(by: 1 | -1) {
    cue("move");
    const at = rows.findIndex((row) => row.includes(focus));
    if (at === 0 && by < 0 && !adding) column = EXIT_COLUMN;
    // Round and round.
    const row = rows[(at + by + rows.length) % rows.length];
    // Among the player's buttons it comes to the one that matters, and keeps its column for the cubes.
    if (row === buttons) chosen = "play";
    else chosen = row[Math.min(column, row.length - 1)];
  }

  function aside(by: 1 | -1) {
    if (focus === "volume") return cue(stepVolume(by) ? "move" : "bump");
    if (focus === "loud") return turnPlayer(by);
    if (focus === "seek") return cue(seekBy(player, by) ? "move" : "bump");
    const row = rows.find((row) => row.includes(focus))!;
    const next = row[row.indexOf(focus) + by];
    if (!next) return cue("bump");
    cue("move");
    if (row !== buttons) column = row.indexOf(next);
    chosen = next;
  }

  /** What plays, louder or quieter by itself. */
  function turnPlayer(by: 1 | -1) {
    const { level, set } = player!.volume;
    const next = Math.min(Math.max(Math.round(level * LOUD_STEPS) + by, 0), LOUD_STEPS) / LOUD_STEPS;
    if (next === level) return cue("bump");
    cue("move");
    set(next);
  }

  function choose() {
    if (focus === "volume" || focus === "loud" || focus === "seek") cue("bump");
    else if (focus === "open") openPlayer();
    else if (focus === "play" || focus === "previous" || focus === "next") press(focus);
    else if (focus === "pin") {
      const pin = homePin(player.id);
      card?.press("pin");
      cue(settings[pin] ? "toggleOff" : "toggleOn");
      setSetting(pin, !settings[pin]);
    } else if (focus === "close") {
      cue("remove");
      player?.close?.run();
      chosen = "play";
    } else if (focus === "sleep" || focus === "exit" || focus === "restart" || focus === "shutdown") {
      cue("menuOpen");
      leaving = focus;
    }
    else if (focus === "search") onTravel(focus);
    else if (cube?.kind === "place") onTravel(cube.id);
    else if (cube) onVisit(urlOf(cube));
  }

  const stay = () => {
    cue("menuClose");
    leaving = null;
  };
  const goAway = (away: Away) => () => (away === "sleep" ? onSleep() : onPower(away));

  function carry(byTrigger: boolean) {
    if (!cube) return cue("bump");
    led.free();
    cue("pickup");
    [carried, held] = [true, byTrigger];
  }

  function putDown() {
    carried = false;
    cue("drop");
  }

  function carrying(action: Action) {
    const by = { left: -1, right: 1, up: -ACROSS, down: ACROSS }[action as "left"];
    if (by) {
      cue(moveCube(cube!, by) ? "move" : "bump");
      column = cubes.findIndex((one) => cubeKey(one) === focus) % ACROSS;
    } else if (action === "drop" ? held : action === "confirm" || action === "back" || action === "options") putDown();
  }

  /** Among what can be in the menu: A puts it there or takes it out, as many of them as the user wants, and B is back in the menu. */
  function choosing(action: Action) {
    if (action === "up" || action === "down") step(action === "up" ? -1 : 1);
    else if (action === "left" || action === "right") aside(action === "left" ? -1 : 1);
    else if (action === "confirm" && cube) tick(cube, adding!);
    else if (action === "back") {
      cue("back");
      const to = adding?.after;
      adding = null;
      pick(to && inMenu(to) ? to : cubes[0]);
    } else if (action !== "drop") cue("bump");
  }

  function tick(cube: MenuCube, { after, taken }: NonNullable<typeof adding>) {
    const key = cubeKey(cube);
    if (inMenu(cube)) {
      cue("toggleOff");
      taken.set(key, removeCube(cube));
      return;
    }
    cue("toggleOn");
    const was = taken.get(key);
    if (was !== undefined) return putCube(cube, was);
    addCube(cube, after);
    // One after another, in the order they are chosen.
    adding = { after: cube, taken };
  }

  function pick(cube: MenuCube | undefined) {
    chosen = cube ? (cubeKey(cube) as Key) : null;
    column = cube ? cubes.findIndex((one) => cubeKey(one) === chosen) % ACROSS : 0;
  }

  const then = (run: () => void) => () => {
    asked = false;
    run();
  };
  const cubeOptions = $derived<MenuOption[]>([
    ...(cube && cubes.length > 1 ? [{ label: say.common.move, icon: "M8 4h8v16H8zM4.5 8.5L1 12l3.5 3.5M19.5 8.5L23 12l-3.5 3.5", run: then(() => carry(false)) }] : []),
    { label: say.viewMenu.add, icon: "M12 5v14M5 12h14", run: then(offer) },
    ...(cube ? [{ label: say.viewMenu.remove, icon: "M5 12h14", run: then(remove) }] : []),
    ...(isUsual() ? [] : [{ label: say.viewMenu.usual, icon: RESTART, run: then(asAtFirst) }]),
  ]);

  function offer() {
    cue("enter");
    led.free();
    adding = { after: cube, taken: new Map() };
    offers = menuOffers();
    [chosen, column] = [null, 0];
  }

  function remove() {
    const at = cubes.indexOf(cube!);
    cue("remove");
    const beside = cubes[at + 1] ?? cubes[at - 1];
    removeCube(cube!);
    pick(beside);
  }

  function asAtFirst() {
    cue("add");
    usualCubes();
    pick(menuCubes()[0]);
  }

  function openPlayer() {
    if (!player?.open) return onTravel("media");
    cue("enter");
    onClose();
    player.open();
  }

  /** A button of the player, from anywhere in the menu. */
  function press(part: "play" | "previous" | "next") {
    const run = part === "play" ? player?.toggle : player?.[part];
    if (!run) return cue("bump");
    card?.press(part);
    cue(part !== "play" ? "move" : player.playing ? "toggleOff" : "toggleOn");
    run();
  }

  /** The bumpers: to another player, and with one alone through what it plays. */
  function turn(by: 1 | -1) {
    if (players.length < 2) return press(by > 0 ? "next" : "previous");
    cue("move");
    way = by;
    last = which = players[(players.indexOf(player) + by + players.length) % players.length].id;
    if (focus === "close") chosen = "play";
  }

  function handle(action: Action) {
    if (carried) carrying(action);
    else if (action === "pause") press("play");
    else if (action === "previous" || action === "next") turn(action === "next" ? 1 : -1);
    else if (adding) choosing(action);
    else if (action === "up" || action === "down") step(action === "up" ? -1 : 1);
    else if (action === "left" || action === "right") aside(action === "left" ? -1 : 1);
    else if (action === "confirm") choose();
    else if (action === "back") {
      cue("menuClose");
      onClose();
    } else if (action === "grab") carry(true);
    else if (action === "options" && (cube || cubes.length === 0)) {
      cue("menuOpen");
      asked = true;
    } else if (action !== "drop") cue("bump");
  }

  const hints = $derived.by((): Hint[] => {
    if (carried) return [{ button: "move", label: say.common.move }, { button: "confirm", label: say.common.place }];
    if (adding) return [{ button: "confirm", label: cube && inMenu(cube) ? say.common.remove : say.common.add }, { button: "back", label: say.common.done }];
    const close: Hint = { button: "back", label: say.common.close };
    const edit: Hint = { button: "options", label: say.viewMenu.edit };
    if (cube) return [{ button: "confirm", label: cube.kind === "place" ? say.viewMenu.go : say.common.open }, edit, close];
    const opens = focus === "open" || focus === "search";
    const does = focus === "pin" ? (settings[homePin(player.id)] ? say.shelves.unpin : say.shelves.pin) : opens ? say.common.open : say.common.select;
    return [
      focus === "seek" ? { button: "move", label: say.film.seek } : focus === "volume" || focus === "loud" ? { button: "move", label: say.common.volume } : { button: "confirm", label: does },
      ...(player && focus !== "pin" ? [{ button: "pause" as const, label: player.playing ? say.viewMenu.pause : say.viewMenu.play }] : []),
      ...(cubes.length === 0 ? [edit] : []),
      close,
    ];
  });

  // The panel comes in from the left edge and goes back the same way.
  function slide(_node: Element) {
    return {
      duration: duration.scene,
      easing: cubicOut,
      css: (t: number) => `transform: translateX(${(t - 1) * 100}%)`,
    };
  }
</script>

{#snippet face(cube: MenuCube)}
  {#if cube.kind === "place"}
    <span class="icon"><PlaceIcon place={cube.id} /></span>
    <span class="name">{say.places[cube.id]}</span>
  {:else}
    <span class="icon site"><SiteIcon site={cube.kind === "site" ? cube.site : { url: urlOf(cube), title: "", icon: "" }} plain /></span>
    <span class="name">{titleOf(cube)}</span>
  {/if}
{/snippet}

<div class="veil" transition:fade={{ duration: duration.element, easing: cubicOut }}></div>
<div class="panel" role="dialog" aria-label={say.common.view} data-inside bind:this={panel} transition:slide onintrostart={listen} onoutrostart={() => deaf()}>
  <div class="batteries"><Batteries batteries={batteries.all} /></div>
  <div class="search framed pane" class:away={adding} class:focused={focus === "search"} data-spot={adding ? undefined : "search"}>
    <PlaceIcon place="search" />
    <span>{say.places.search}</span>
  </div>
  <div class="rest" class:away={adding}>
    {#if player}
      <div class="player"><PlayerCard bind:this={card} {players} {player} {way} {games} focus={focus === "open" || focus === "seek" || focus === "loud" || buttons.includes(focus as Part) ? (focus as Part) : null} /></div>
    {/if}
    {#if !silent}
      {@const level = sound.volume ?? 0}
      <div class="volume framed pane" class:focused={focus === "volume"} data-spot="volume" aria-label={say.common.volume}>
        <Speaker {level} />
        <div class="level" data-slide><div style:transform="scaleX({level})"></div></div>
      </div>
    {/if}

    {#if cubes.length > 0}
      <div class="cubes" bind:clientHeight={room}>
        <ul style:transform="translateY({-(adding ? slid(cubes, room) : led.now)}vh)">
          {#each cubes as cube (cubeKey(cube))}
            {@const key = cubeKey(cube)}
            <li class="framed pane" class:focused={!adding && focus === key} class:carried={carried && focus === key} data-spot={key} animate:flip={glide}>{@render face(cube)}</li>
          {/each}
        </ul>
      </div>
    {/if}

    <ul class="out">
      {#each AWAY as { next, name } (next)}
        <li class="framed pane" class:focused={focus === next} data-spot={next}>
          <svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={AWAY_ICONS[next]} /></svg>
          <span class="name">{name}</span>
        </li>
      {/each}
    </ul>
  </div>

  {#if adding}
    <section class="offers" transition:fade={{ duration: duration.element, easing: cubicOut }}>
      <h2>{say.viewMenu.add}</h2>
      <div class="cubes" bind:clientHeight={offered}>
        <ul style:transform="translateY({-(adding ? led.now : 0)}vh)">
          {#each offers as cube (cubeKey(cube))}
            <li class="framed pane" class:focused={focus === cubeKey(cube)} data-spot={cubeKey(cube)} class:absent={!inMenu(cube)}>
              {@render face(cube)}
              <svg class="tick" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12.5l5.5 5.5L20 6.5" /></svg>
            </li>
          {/each}
        </ul>
      </div>
      <p>{say.viewMenu.sites}</p>
    </section>
  {/if}

  <footer>
    <Hints {hints} />
  </footer>
</div>
{#if asked}
  <div class="asked"><Menu title={cube && (cube.kind === "place" ? say.places[cube.id] : titleOf(cube))} options={cubeOptions} onClose={() => ((asked = false), cue("menuClose"))} /></div>
{/if}
{#if leaving}
  <div class="asked"><Menu title={say.common.sure} options={sureOptions(leaving, goAway(leaving), stay)} start={STAY} onClose={stay} /></div>
{/if}

<style>
  /* Over whatever is open: the search, the options of a game. */
  .veil {
    position: fixed;
    z-index: 4;
    inset: 0;
    background: rgb(0 0 0 / 0.5);
  }

  .asked {
    position: fixed;
    z-index: 5;
    inset: 0;
  }

  .panel {
    --gap: 0.8vh;
    --side: 10.6vh;
    /* As much on the left as on the right, and over it: all of it stands in the middle. */
    --around: 6.6vh;
    position: fixed;
    z-index: 4;
    top: 0;
    bottom: 0;
    left: 0;
    display: flex;
    flex-direction: column;
    gap: 1.8vh;
    /* Four cubes across. */
    width: calc(2 * var(--around) + 4 * var(--side) + 3 * var(--gap));
    padding: var(--around) var(--around) 4vh;
    overflow: hidden;
    background: linear-gradient(to right, rgb(5 7 14 / 0.97), rgb(5 7 14 / 0.94));
    box-shadow: 1vh 0 6vh rgb(0 0 0 / 0.5);
    will-change: transform;
  }

  .batteries {
    position: absolute;
    top: 1.6vh;
    right: var(--around);
    left: var(--around);
  }

  /* One or more, in the middle, over the search. */
  .batteries > :global(ul) {
    justify-content: center;
  }

  .rest {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 1.8vh;
    transition:
      opacity var(--motion-element) var(--ease-out),
      transform var(--motion-element) var(--ease-out);
  }

  .rest.away {
    opacity: 0;
    transform: translateY(4vh);
  }

  .search {
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .search.away {
    opacity: 0;
  }

  .player {
    flex: none;
  }

  /* As tall as its rows, or as there is room for. */
  .cubes {
    flex: 0 1 auto;
    min-height: var(--side);
    overflow: clip;
    overflow-clip-margin: 0.5vh;
  }

  .cubes ul {
    transition: transform var(--motion-element) var(--ease-out);
  }

  .offers {
    position: absolute;
    inset: var(--around) var(--around) 10vh;
    display: flex;
    flex-direction: column;
    gap: 1.8vh;
    text-align: center;
  }

  h2,
  p {
    margin: 0;
  }

  h2 {
    font-size: 2.6vh;
    font-weight: 700;
  }

  p {
    font-size: 1.6vh;
    font-weight: 500;
    line-height: 1.4;
    opacity: 0.7;
  }

  .volume,
  .search,
  li {
    position: relative;
    flex: none;
    background: rgb(255 255 255 / 0.07);
  }

  .volume,
  .search {
    display: flex;
    align-items: center;
    gap: 1.6vh;
    height: 6.6vh;
    padding: 0 2vh;
  }

  .search {
    justify-content: center;
    font-size: 2vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.75);
    --stroke: 1.5;
  }

  .level {
    flex: 1;
    height: 0.6vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.18);
  }

  .level > div {
    height: 100%;
    background: var(--text);
    transform-origin: 0 50%;
    transition: transform var(--motion-micro) var(--ease-out);
  }

  .volume > :global(svg),
  .search > :global(svg) {
    flex: none;
    width: 2.8vh;
    height: 2.8vh;
  }

  ul {
    display: grid;
    flex: none;
    grid-template-columns: repeat(4, var(--side));
    gap: var(--gap);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* From the top, so the icons are level though a name takes two lines. */
  li {
    display: grid;
    align-content: start;
    justify-items: center;
    gap: 1.1vh;
    height: var(--side);
    padding-top: 2.1vh;
  }

  /* What is not in the menu stands back; what is has a tick in its corner. */
  .absent > :global(:not(.tick)) {
    opacity: 0.5;
  }

  .tick {
    position: absolute;
    top: 0.7vh;
    right: 0.7vh;
    width: 1.9vh;
    height: 1.9vh;
    padding: 0.3vh;
    box-sizing: border-box;
    background: var(--text);
    fill: none;
    stroke: #0b0e18;
    stroke-width: 4;
    transition:
      opacity var(--motion-micro) var(--ease-out),
      transform var(--motion-micro) var(--ease-out);
  }

  .absent .tick {
    opacity: 0;
    transform: scale(0.6);
  }

  .offers li > :global(:not(.tick)) {
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  /* Lifted off its place. */
  .carried {
    z-index: 1;
    background: rgb(255 255 255 / 0.22);
  }

  .icon {
    width: 3.6vh;
    height: 3.6vh;
    --stroke: 1.3;
  }

  svg.icon {
    fill: none;
    stroke: var(--text);
    stroke-width: var(--stroke);
    stroke-linejoin: miter;
  }

  /* The mark of an app fills its square, which a line icon does not. */
  .site {
    width: 3vh;
    height: 3vh;
    margin: 0.3vh;
    font-size: 2.4vh;
  }

  .site :global(img) {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  .name {
    max-width: calc(var(--side) - 1vh);
    font-size: 1.45vh;
    font-weight: 600;
    line-height: 1.15;
    text-align: center;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
  }

  .out .name {
    max-width: none;
    white-space: nowrap;
  }

  /* The way out stands apart, at the foot. */
  .out {
    margin-top: auto;
  }

  footer :global(.hints) {
    flex-wrap: wrap;
    justify-content: center;
    row-gap: 1.2vh;
  }
</style>
