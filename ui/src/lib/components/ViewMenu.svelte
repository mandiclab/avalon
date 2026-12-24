<script lang="ts" module>
  import type { MenuPlace } from "../menuCubes.svelte";

  /** Where the menu leads. */
  export type Destination = "search" | MenuPlace;
</script>

<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { onDestroy } from "svelte";
  import { flip } from "svelte/animate";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import { batteryWatch } from "../batteries.svelte";
  import { closeWeb, nextWeb, openWeb, previousWeb, toggleWeb, web } from "../browser/playing.svelte";
  import SiteIcon from "../browser/SiteIcon.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { command, heard, media, positionNow, setVolume } from "../media.svelte";
  import { addCube, cubeKey, isUsual, menuCubes, menuOffers, moveCube, removeCube, titleOf, urlOf, usualCubes, type MenuCube } from "../menuCubes.svelte";
  import { duration, glide } from "../motion";
  import { settings } from "../settings.svelte";
  import { EXIT, POWER, RESTART, SLEEP } from "../shapes";
  import { readSound, sound, stepVolume } from "../sound.svelte";
  import type { GoingAway } from "../stage.svelte";
  import type { Game } from "../types";
  import Batteries from "./Batteries.svelte";
  import FallbackImage from "./FallbackImage.svelte";
  import Hints, { type Hint } from "./Hints.svelte";
  import Menu, { type MenuOption } from "./Menu.svelte";
  import MenuPlayer from "./MenuPlayer.svelte";
  import PlaceIcon from "./PlaceIcon.svelte";
  import Speaker from "./Speaker.svelte";

  // The View button's menu, from the left: the search as the bar it opens; the
  // music that plays, what a page of the browser plays since it was left, with
  // the way to close it; how loud the computer is, chosen as the menu opens, so
  // left and right are the volume at once, as on a remote; the cubes, avalon's
  // places at first, and whatever of those, the browser's apps and the user's sites
  // they put there and in what order (the options button, or the right trigger held to carry one); and apart from those the way out, in its own colours: the computer asleep or
  // restarted, avalon left, the computer off. A on the music opens it out into a whole player, where left
  // and right seek and up and down are its volume. X, the bumpers and Y work on
  // what is heard wherever the cursor is. In the corner is how full the controllers are.
  interface Props {
    games: Map<string, Game>;
    onTravel: (to: Destination) => void;
    /** To an app or a site of the browser. */
    onVisit: (url: string) => void;
    /** Out of avalon, or the computer off: the same goodbye as the main menu's. */
    onPower: (next: GoingAway) => void;
    onSleep: () => void;
    /** What X and the bumpers are for over something that plays in front: a page, a film. */
    onPlay?: (action: "previous" | "next" | "pause") => void;
    onClose: () => void;
  }

  let { games, onTravel, onVisit, onPower, onSleep, onPlay, onClose }: Props = $props();

  /** One step of seeking (s), and of the player's volume. */
  const SEEK_S = 10;
  const VOLUME_STEP = 0.1;

  type Away = GoingAway | "sleep";
  /** A cube goes by `cubeKey`. */
  type Key = "search" | "volume" | "player" | "web" | "close" | Away | `${MenuCube["kind"]} ${string}`;

  const ACROSS = 4;
  const AWAY: { next: Away; icon: string; name: string }[] = [
    { next: "sleep", icon: SLEEP, name: say.power.sleep },
    { next: "restart", icon: RESTART, name: say.viewMenu.restart },
    { next: "exit", icon: EXIT, name: say.viewMenu.exit },
    { next: "shutdown", icon: POWER, name: say.viewMenu.shutdown },
  ];
  /** Where the cursor comes into the way out from the top of the menu: one press up and A leaves avalon. */
  const EXIT_COLUMN = AWAY.findIndex(({ next }) => next === "exit");

  const batteries = batteryWatch();
  /** A computer with nothing to play on has no volume. */
  let silent = $state(false);
  readSound().then(() => (silent = sound.volume === null), () => (silent = true));
  const now = $derived(media.now);
  const game = $derived(now?.game ? games.get(now.game) : undefined);
  let player = $state<ReturnType<typeof MenuPlayer>>();
  let opened = $state(false);
  /** The music opened out into a whole player. */
  const open = $derived(opened && now !== null);

  const cubes = $derived(menuCubes());
  /** What can be put among them is shown in place of the menu; the chosen cube stays known, to put it after. */
  let adding = $state.raw<{ after: MenuCube | undefined } | null>(null);
  const offers = $derived(menuOffers());
  const inRows = (cubes: MenuCube[]) => Array.from({ length: Math.ceil(cubes.length / ACROSS) }, (_, row) => cubes.slice(row * ACROSS, (row + 1) * ACROSS).map((cube) => cubeKey(cube) as Key));

  const rows = $derived<Key[][]>(adding ? inRows(offers) : [["search"], ...(now ? [["player" as const]] : []), ...(web.now ? [["web" as const], ["close" as const]] : []), ...(silent ? [] : [["volume" as const]]), ...inRows(cubes), AWAY.map(({ next }) => next)]);
  let chosen = $state<Key | null>(null);
  /** What is chosen; at first, and when what was has gone meanwhile, the volume. */
  const focus = $derived(chosen !== null && rows.some((row) => row.includes(chosen!)) ? chosen : adding ? rows[0]?.[0] : silent ? "search" : "volume");
  const cube = $derived((adding ? offers : cubes).find((one) => cubeKey(one) === focus));

  // More rows than there is room for slide by, whole ones, so the chosen one is seen.
  let room = $state(0);
  let offered = $state(0);
  const SIDE_VH = 10.6;
  const GAP_VH = 0.8;
  const slid = (cubes: MenuCube[], room: number) => {
    const row = Math.floor(cubes.findIndex((one) => cubeKey(one) === focus) / ACROSS);
    const fit = Math.max(Math.floor(((room / innerHeight) * 100 + GAP_VH) / (SIDE_VH + GAP_VH) + 0.01), 1);
    return room ? Math.max(row + 1 - fit, 0) * (SIDE_VH + GAP_VH) : 0;
  };

  /** The chosen cube is carried to another place; `held`: by the trigger, for as long as it is pulled. */
  let carried = $state(false);
  let held = false;
  let asked = $state(false);
  /** The column the cursor keeps as it goes through the cubes. */
  let column = 0;

  // It listens from when it sets off to come in until it sets off to go: what is
  // pressed as it slides away is for the screen under it.
  let deaf = () => {};
  function listen() {
    deaf();
    [chosen, opened, column] = [null, false, 0];
    [adding, carried, asked] = [null, false, false];
    deaf = onAction(handle);
  }
  onDestroy(() => deaf());

  function step(by: 1 | -1) {
    cue("move");
    const at = rows.findIndex((row) => row.includes(focus));
    if (at === 0 && by < 0 && !adding) column = EXIT_COLUMN;
    // Round and round.
    const row = rows[(at + by + rows.length) % rows.length];
    chosen = row[Math.min(column, row.length - 1)];
  }

  function aside(by: 1 | -1) {
    if (focus === "volume") return cue(stepVolume(by) ? "move" : "bump");
    const row = rows.find((row) => row.includes(focus))!;
    const next = row[row.indexOf(focus) + by];
    if (!next) return cue("bump");
    cue("move");
    column = row.indexOf(next);
    chosen = next;
  }

  function choose() {
    if (focus === "volume") cue("bump");
    else if (focus === "player") {
      cue("enter");
      opened = true;
    } else if (focus === "web") {
      cue("enter");
      onClose();
      openWeb();
    } else if (focus === "close") {
      cue("remove");
      closeWeb();
    } else if (focus === "sleep") onSleep();
    else if (focus === "exit" || focus === "restart" || focus === "shutdown") onPower(focus);
    else if (focus === "search") onTravel(focus);
    else if (cube?.kind === "place") onTravel(cube.id);
    else if (cube) onVisit(urlOf(cube));
  }

  function carry(byTrigger: boolean) {
    if (!cube) return cue("bump");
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

  /** Among what can be put in the menu: A puts it there, and it is chosen there after. */
  function choosing(action: Action) {
    if (action === "up" || action === "down") step(action === "up" ? -1 : 1);
    else if (action === "left" || action === "right") aside(action === "left" ? -1 : 1);
    else if (action === "confirm" && cube) {
      const added = cube;
      cue("add");
      addCube(added, adding?.after);
      leaveOffers(added);
    } else if (action === "back") {
      cue("back");
      leaveOffers(adding?.after);
    } else if (action !== "drop") cue("bump");
  }

  function pick(cube: MenuCube | undefined) {
    chosen = cube ? (cubeKey(cube) as Key) : null;
    column = cube ? cubes.findIndex((one) => cubeKey(one) === chosen) % ACROSS : 0;
  }

  function leaveOffers(to: MenuCube | undefined) {
    adding = null;
    pick(to);
  }

  const then = (run: () => void) => () => {
    asked = false;
    run();
  };
  const cubeOptions = $derived<MenuOption[]>([
    ...(cube && cubes.length > 1 ? [{ label: say.common.move, icon: "M8 4h8v16H8zM4.5 8.5L1 12l3.5 3.5M19.5 8.5L23 12l-3.5 3.5", run: then(() => carry(false)) }] : []),
    ...(offers.length > 0 ? [{ label: say.viewMenu.add, icon: "M12 5v14M5 12h14", run: then(offer) }] : []),
    ...(cube ? [{ label: say.viewMenu.remove, icon: "M5 12h14", run: then(remove) }] : []),
    ...(isUsual() ? [] : [{ label: say.viewMenu.usual, icon: RESTART, run: then(asAtFirst) }]),
  ]);

  function offer() {
    cue("enter");
    adding = { after: cube };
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

  /** X and the bumpers are for what the page plays: chosen, or heard, or all there is. */
  const forWeb = $derived(web.now !== null && !open && (focus === "web" || focus === "close" || (focus !== "player" && (web.now.playing || !now))));

  /** What plays, from anywhere in the menu. */
  function music(action: "previous" | "next" | "pause") {
    if (forWeb && web.now) {
      if (action === "pause") {
        cue(web.now.playing ? "toggleOff" : "toggleOn");
        toggleWeb();
      } else if (action === "next" ? web.now.canNext : web.now.canPrevious) {
        cue("move");
        (action === "next" ? nextWeb : previousWeb)();
      } else cue("bump");
      return;
    }
    if (!now) return onPlay ? onPlay(action) : cue("bump");
    player?.press(action);
    if (action !== "pause") {
      cue("move");
      command({ action });
    } else {
      cue(heard(now) ? "toggleOff" : "toggleOn");
      command({ action: heard(now) ? "pause" : "resume" });
    }
  }

  /** In the whole player. */
  function play(action: Action) {
    if (action === "confirm") music("pause");
    else if (action === "back") {
      cue("leave");
      opened = false;
    } else if ((action === "left" || action === "right") && now?.duration) {
      const position = positionNow(now) + (action === "left" ? -SEEK_S : SEEK_S);
      command({ action: "seek", position: Math.min(Math.max(position, 0), now.duration) });
    } else if (action === "up" || action === "down") {
      const level = Math.round((settings.player + (action === "up" ? VOLUME_STEP : -VOLUME_STEP)) * 10) / 10;
      if (level < 0 || level > 1) return cue("bump");
      cue("move");
      setVolume(level);
    } else cue("bump");
  }

  function handle(action: Action) {
    if (carried) carrying(action);
    else if (action === "pause" || action === "previous" || action === "next") music(action);
    else if (open) play(action);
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
    if (open)
      return [
        { button: "move", label: say.viewMenu.seek },
        { button: "volume", label: say.common.volume },
        { button: "continue", label: now?.pinned && heard(now) ? say.viewMenu.pause : say.viewMenu.goOn },
        { button: "back", label: say.common.back },
      ];
    if (carried) return [{ button: "move", label: say.common.move }, { button: "confirm", label: say.common.place }];
    if (adding) return [{ button: "confirm", label: say.common.add }, { button: "back", label: say.common.back }];
    const close: Hint = { button: "back", label: say.common.close };
    const edit: Hint = { button: "options", label: say.viewMenu.edit };
    if (cube) return [{ button: "confirm", label: cube.kind === "place" ? say.viewMenu.go : say.common.open }, edit, close];
    const opens = focus === "player" || focus === "web" || focus === "search";
    return [
      focus === "volume" ? { button: "move", label: say.common.volume } : { button: "confirm", label: opens ? say.common.open : say.common.select },
      ...(focus === "web" ? [{ button: "pause" as const, label: web.now?.playing ? say.viewMenu.pause : say.viewMenu.play }] : []),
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
    <span class="icon site"><SiteIcon site={cube.kind === "site" ? cube.site : { url: urlOf(cube), title: "", icon: "" }} /></span>
    <span class="name">{titleOf(cube)}</span>
  {/if}
{/snippet}

<div class="veil" transition:fade={{ duration: duration.element, easing: cubicOut }}></div>
<div class="panel" role="dialog" aria-label={say.common.view} transition:slide onintrostart={listen} onoutrostart={() => deaf()}>
  <div class="batteries"><Batteries batteries={batteries.all} /></div>
  <div class="search" class:away={adding} class:focused={focus === "search"}>
    <PlaceIcon place="search" />
    <span>{say.search.hint}</span>
  </div>
  {#if now}
    <div class="player" class:away={adding}><MenuPlayer bind:this={player} {now} {game} {open} focused={focus === "player"} /></div>
  {/if}

  <!-- What is under the player makes way while it is open. -->
  <div class="rest" class:away={open || adding}>
    {#if web.now}
      {@const { url, page: title, icon, picture, site, artist, playing } = web.now}
      <div class="web">
        <div class="page" class:focused={focus === "web"}>
          <span class="picture" class:wide={picture}>
            {#key picture}
              <FallbackImage sources={picture ? [convertFileSrc(picture, "remote")] : []} alt="">
                {#snippet fallback()}<span class="mark"><SiteIcon site={{ url, title, icon }} /></span>{/snippet}
              </FallbackImage>
            {/key}
          </span>
          <span class="about">
            <span class="title">{web.now.title || title}</span>
            <span class="line">{artist ? `${artist} · ` : ""}{playing ? say.browser.playing(site) : say.browser.paused(site)}</span>
          </span>
        </div>
        <div class="close" class:focused={focus === "close"}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 5l14 14M19 5L5 19" /></svg>
          {say.browser.close(site)}
        </div>
      </div>
    {/if}
    {#if !silent}
      {@const level = sound.volume ?? 0}
      <div class="volume" class:focused={focus === "volume"} aria-label={say.common.volumeAt(Math.round(level * 100))}>
        <Speaker {level} />
        <div class="level"><div style:transform="scaleX({level})"></div></div>
        <span>{Math.round(level * 100)}%</span>
      </div>
    {/if}

    {#if cubes.length > 0}
      <div class="cubes" bind:clientHeight={room}>
        <ul style:transform="translateY({-slid(cubes, room)}vh)">
          {#each cubes as cube (cubeKey(cube))}
            {@const key = cubeKey(cube)}
            <li class:focused={!adding && focus === key} class:carried={carried && focus === key} animate:flip={glide}>{@render face(cube)}</li>
          {/each}
        </ul>
      </div>
    {/if}

    <ul class="out">
      {#each AWAY as { next, icon, name } (next)}
        <li class={next} class:focused={focus === next}>
          <svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={icon} /></svg>
          <span class="name">{name}</span>
        </li>
      {/each}
    </ul>
  </div>

  {#if adding}
    <section class="offers" transition:fade={{ duration: duration.element, easing: cubicOut }}>
      <h2>{say.viewMenu.add}</h2>
      <div class="cubes" bind:clientHeight={offered}>
        <ul style:transform="translateY({-slid(offers, offered)}vh)">
          {#each offers as cube (cubeKey(cube))}
            <li class:focused={focus === cubeKey(cube)}>{@render face(cube)}</li>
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
    position: fixed;
    z-index: 4;
    top: 0;
    bottom: 0;
    left: 0;
    display: flex;
    flex-direction: column;
    gap: 1.8vh;
    /* Four cubes across. */
    width: calc(var(--edge) + 4 * var(--side) + 3 * var(--gap) + 4.5vh);
    padding: 6.6vh 4.5vh 4vh var(--edge);
    overflow: hidden;
    background: linear-gradient(to right, rgb(5 7 14 / 0.97), rgb(5 7 14 / 0.94));
    box-shadow: 1vh 0 6vh rgb(0 0 0 / 0.5);
    will-change: transform;
  }

  .batteries {
    position: absolute;
    top: 2.8vh;
    right: 4.5vh;
  }

  .rest {
    /* Under the opened player it may run past the bottom: hidden there, it makes no room. */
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

  .search,
  .player {
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .search.away,
  .player.away {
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
    inset: 6.6vh 4.5vh 10vh var(--edge);
    display: flex;
    flex-direction: column;
    gap: 1.8vh;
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
  .page,
  .close,
  .search,
  li {
    position: relative;
    flex: none;
    background: rgb(255 255 255 / 0.07);
  }

  /* The cursor, as on a tile: by its opacity. */
  .volume::after,
  .page::after,
  .close::after,
  .search::after,
  li::after {
    content: "";
    position: absolute;
    inset: 0;
    background: rgb(255 255 255 / 0.1);
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused::after {
    opacity: 1;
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

  .volume span {
    min-width: 5.4vh;
    font-size: 2vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .volume > :global(svg),
  .search > :global(svg) {
    flex: none;
    width: 2.8vh;
    height: 2.8vh;
  }

  .web {
    display: grid;
    flex: none;
    gap: 0.5vh;
  }

  .page {
    display: flex;
    align-items: center;
    gap: 1.6vh;
    height: 7.4vh;
    padding: 0 2vh 0 0.7vh;
  }

  .picture {
    display: grid;
    flex: none;
    place-items: center;
    width: 6vh;
    height: 6vh;
    overflow: hidden;
  }

  /* The picture of a film is a wide one. */
  .picture.wide {
    width: 10.6vh;
  }

  .picture :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .mark {
    width: 3.6vh;
    height: 3.6vh;
    font-size: 2.4vh;
  }

  .about {
    display: grid;
    gap: 0.5vh;
    min-width: 0;
  }

  .title,
  .line {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .title {
    font-size: 1.8vh;
    font-weight: 700;
  }

  .line {
    font-size: 1.5vh;
    font-weight: 500;
    opacity: 0.7;
  }

  .close {
    display: flex;
    align-items: center;
    gap: 1.2vh;
    height: 4.2vh;
    padding: 0 1.8vh;
    font-size: 1.7vh;
    font-weight: 600;
  }

  .close svg {
    width: 2vh;
    height: 2vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.8;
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

  /* Each has a colour of its own but leaving avalon: night, a new start, and off. */
  .sleep {
    background: radial-gradient(130% 115% at 25% 0%, #4a55b8, #1a1e52);
  }

  .restart {
    background: radial-gradient(130% 115% at 25% 0%, #c07a1c, #4c2a08);
  }

  .shutdown {
    background: radial-gradient(130% 115% at 25% 0%, #d4343f, #560d18);
  }

  footer :global(.hints) {
    flex-wrap: wrap;
    row-gap: 1.2vh;
  }
</style>
