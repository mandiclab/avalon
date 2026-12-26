<script lang="ts" module>
  /** What of a game's page is open: the page itself, the part under it, or a screenshot or its manual over it all. */
  export type PageLevel = "page" | "more" | "screenshot" | "manual";

  /**
   * Where a chosen game's cover rests on the home row, in px: closing, the
   * page's cover flies there while the row is still on its way back (asked
   * then, its tile would be down where the row hid). Mirrors the row's layout
   * (Home.svelte): a 30vh tile grown by 9%, its foot 2vh above the bottom,
   * lined up on the screen's edge. `size` is the cover's, as shares of a
   * plain one's height.
   */
  function homeSpot(size: { width: number; height: number }): DOMRect {
    const vh = window.innerHeight / 100;
    const height = 32.7 * size.height * vh;
    const width = 32.7 * size.width * vh;
    const left = window.innerWidth * 0.05 - 0.045 * 30 * size.width * vh;
    return new DOMRect(left, window.innerHeight - 2 * vh - height, width, height);
  }
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { inOrder } from "../achievements";
  import { cue } from "../audio";
  import { api, imageSources } from "../api";
  import Backdrop from "../components/Backdrop.svelte";
  import FallbackImage from "../components/FallbackImage.svelte";
  import FrostedArt from "../components/FrostedArt.svelte";
  import GameMore from "../components/GameMore.svelte";
  import GameStats from "../components/GameStats.svelte";
  import Hints from "../components/Hints.svelte";
  import ManualReader from "../components/ManualReader.svelte";
  import PadSign from "../components/PadSign.svelte";
  import TrimmedImage from "../components/TrimmedImage.svelte";
  import { downloads } from "../downloads.svelte";
  import { ago, lasting } from "../format";
  import { onAction, type Action } from "../input";
  import GameCase from "../components/GameCase.svelte";
  import { say } from "../lang";
  import { duration, easing } from "../motion";
  import { listed, padSupport } from "../padSupport";
  import { go, Steps, takeSpots } from "../pointer.svelte";
  import { caseWidth, type Case } from "../shelfThemes.svelte";
  import { stage } from "../stage.svelte";
  import type { Achievement, Game, GameDetails, Manual, PatchNotes, StorePage } from "../types";
  import { played } from "../versions";

  // A game's own page, in two levels. The first is what you need to play: the
  // game's art, its cover grown out of where it was chosen, its logo, Play
  // (Install, or Resume while it runs) with the options beside it, and your
  // story with it in three numbers. Down frosts the art over and brings the
  // second: achievements, screenshots, about (GameMore). The bumpers go to the
  // games before and after it in the row it was chosen in.
  interface Props {
    game: Game;
    /** Where the game was chosen: its cover's place on screen now, if it is on screen. */
    origin: () => DOMRect | null;
    /** What its game stands in on the shelf it was chosen on; null for a plain cover. */
    box: Case | null;
    /** Chosen on Home: its art is already behind the page, and the cover goes back to the row. */
    stay: boolean;
    /** Chosen in the feed on Home: there is no cover to come from or go back to; `left`: to see the achievements left. */
    feed?: { left: boolean } | null;
    /** The page is going: the cover flies back and the rest fades. */
    closing: boolean;
    /** Steam is opening the install dialog: the cover pulses. */
    pulsing: boolean;
    /** Unix seconds since when the game has been running behind avalon, if it is. */
    running: number | null;
    /** There are other games in its row. */
    steps: boolean;
    /** Counts each time the games are read again. */
    reads: number;
    level?: PageLevel;
    /** The game's manual, once it is known to have one. */
    manual?: Manual | null;
    onPlay: (game: Game) => void;
    onOptions: () => void;
    /** To the next (1) or the previous (-1) game of the row; false at its end. */
    onStep: (by: 1 | -1) => boolean;
    onBack: () => void;
    /** The page has gone: the cover is back where it came from. */
    onClosed: () => void;
  }

  let {
    game,
    origin,
    box,
    stay,
    feed = null,
    closing,
    pulsing,
    running,
    steps,
    reads,
    level = $bindable("page"),
    manual = $bindable(null),
    onPlay,
    onOptions,
    onStep,
    onBack,
    onClosed,
  }: Props = $props();

  const deep = $derived(level !== "page");

  /** What the manual was opened over, to go back to. */
  let beneathManual: PageLevel = "more";
  $effect.pre(() => {
    if (level !== "manual") beneathManual = level;
  });

  let cover: HTMLElement;
  /** The cover's size (its box's, if it has one), as shares of a plain cover's height. */
  const size = $derived(box ? { width: caseWidth(box), height: box.size } : { width: 2 / 3, height: 1 });
  const COVER_VH = 36;

  /** The transform that puts the cover, at rest in its place, onto `rect`. */
  function onto(rect: DOMRect): string {
    const vh = window.innerHeight / 100;
    const spot = {
      left: window.innerWidth * 0.05,
      top: (100 - 9 - COVER_VH * size.height) * vh,
      width: COVER_VH * size.width * vh,
    };
    return `translate(${rect.left - spot.left}px, ${rect.top - spot.top}px) scale(${rect.width / spot.width})`;
  }

  /** The cover has arrived: the lower part can be made ready, and a step needs no waiting for it. */
  let settled = $state(false);

  // Opening: the cover grows out of where it was chosen into its place.
  $effect(() => {
    const from = untrack(origin);
    const flight = cover.animate(
      from ? [{ transform: onto(from) }, { transform: "none" }] : [{ opacity: 0 }, { opacity: 1 }],
      { duration: duration.page, easing: easing.page },
    );
    const done = () => (settled = true);
    flight.finished.then(done, done);
  });

  // Closing: back to where it came from (looked up again: the view may have
  // moved, or the bumpers gone to another game), or, if that is gone, it fades.
  $effect(() => {
    if (!closing) return;
    const to = feed ? null : stay ? homeSpot(size) : untrack(origin);
    const flight = cover.animate(
      to ? [{ transform: "none" }, { transform: onto(to) }] : [{ opacity: 1 }, { opacity: 0 }],
      { duration: duration.page * 0.8, easing: easing.page, fill: "forwards" },
    );
    flight.finished.then(onClosed, onClosed);
  });

  // The art follows the bumpers once they rest, as Home's follows the cursor.
  const STEP_DELAY_MS = 180;
  // svelte-ignore state_referenced_locally
  let rested = $state.raw(game);
  $effect(() => {
    const now = game;
    if (untrack(() => rested.id) === now.id) {
      rested = now;
      return;
    }
    const rest = setTimeout(() => (rested = now), STEP_DELAY_MS);
    return () => clearTimeout(rest);
  });

  // While the page is open its game is the chosen one: its music plays, the
  // scene knows it. (Over Home, Home says so itself.)
  $effect(() => {
    if (stay) return;
    stage.game = rested;
  });
  $effect(() => {
    stage.page = game.id;
  });
  $effect(() => () => {
    stage.page = null;
    if (!untrack(() => stay)) stage.game = null;
  });

  // What is known about the game beyond its place in the lists. Read again
  // whenever the lists are (after playing it, or an update), kept meanwhile.
  interface Known {
    id: string;
    achievements: Achievement[];
    details: GameDetails | null;
    store: StorePage | null;
    notes: PatchNotes | null;
    manual: Manual | null;
    /** Read (the line under the logo can be written whole). */
    ready: boolean;
  }
  const nothing = (id: string): Known => ({ id, achievements: [], details: null, store: null, notes: null, manual: null, ready: false });
  // svelte-ignore state_referenced_locally
  let known = $state.raw<Known>(nothing(game.id));
  $effect.pre(() => {
    const id = game.id;
    if (untrack(() => known.id) !== id) known = nothing(id);
  });
  $effect(() => {
    void reads;
    const { id, merged } = rested;
    let current = true;
    const put = (part: Partial<Known>) => {
      if (current && known.id === id) known = { ...known, ...part };
    };
    const quietly = <T,>(asked: Promise<T>, then: (answer: T) => void) => asked.then(then).catch(() => {});
    quietly(api.achievements([id, ...merged]), (list) => put({ achievements: inOrder(list) }));
    quietly(api.patchNotes(id), (notes) => put({ notes }));
    quietly(api.manual([id, ...merged]), (manual) => put({ manual }));
    Promise.all([
      quietly(api.gameDetails(id), (details) => put({ details })),
      quietly(api.storePage(id), (store) => put({ store })),
    ]).then(() => put({ ready: true }));
    return () => (current = false);
  });

  $effect(() => {
    manual = known.manual;
  });

  /** The studio, the year it came out, the kind of game it is. */
  const meta = $derived(
    [
      (known.details?.developers.length ? known.details.developers : known.store?.developers)?.[0],
      known.store?.released?.match(/\d{4}$/)?.[0],
      known.store?.genres[0],
    ].filter(Boolean),
  );

  // While it runs, the time moves on.
  let now = $state(Date.now() / 1000);
  $effect(() => {
    if (running === null) return;
    now = Date.now() / 1000;
    const clock = setInterval(() => (now = Date.now() / 1000), 15_000);
    return () => clearInterval(clock);
  });

  const everPlayed = $derived(game.lastPlayed !== null || (game.playtime ?? 0) > 0);
  /** What Play starts: the game, or one merged into it. */
  const version = $derived(played(game));
  const progress = $derived(downloads[version.id]);
  const status = $derived.by(() => {
    if (running !== null) return [say.game.running, say.game.session(lasting(now - running))];
    if (progress !== undefined) return [say.game.downloading(Math.round(progress * 100))];
    const other = version.id === game.id ? "" : say.game.playsVersion(version.title);
    if (!version.installed) return [say.game.notInstalled, say.game.opensSteam, other].filter(Boolean);
    return [
      other,
      game.lastPlayed ? say.game.lastPlayed(ago(game.lastPlayed)) : everPlayed ? say.game.playedBefore : say.game.notPlayed,
      // The cloud is known of this game, not of the one played in its place.
      known.details?.cloud && !other ? say.game.cloud : "",
    ].filter(Boolean);
  });

  const play = $derived(running !== null ? say.game.resume : version.installed ? say.game.play : say.game.install);

  /** What the lower part will hold, in order. */
  const rows = $derived.by(() => {
    const { achievements, details, store, notes } = known;
    const about = !!(details?.description || store?.description || details?.size || store?.released || notes);
    return [
      ...(achievements.length > 0 ? ["achievements" as const] : []),
      ...(details?.screenshots.length ? ["screenshots" as const] : []),
      ...(known.manual ? ["manual" as const] : []),
      ...(about ? ["about" as const] : []),
    ];
  });
  const ROW_NAMES = { achievements: say.common.achievements, screenshots: say.common.screenshots, manual: say.common.manual, about: say.game.about };

  /** The cursor is on the options button, not on Play. */
  let onMenu = $state(false);

  let page: HTMLElement;
  /** Two fingers up bring what is under it. */
  const further = new Steps((by) => by > 0 && rows.length > 0 && settled && go("down"), true);
  $effect(() => {
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => page,
        here: () => (onMenu ? "options" : "play"),
        choose: (spot) => {
          if (spot !== "below") onMenu = spot === "options";
        },
        press: (spot) => {
          if (spot === "below") go("down");
          return spot === "below";
        },
        scroll: (_, y) => further.by(y),
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function handle(action: Action) {
    if (closing) return cue(null);
    switch (action) {
      case "confirm":
        if (onMenu) onOptions();
        else onPlay(game);
        break;
      case "left":
      case "right":
        if (onMenu === (action === "right")) return cue("bump");
        onMenu = !onMenu;
        break;
      case "options":
        onOptions();
        break;
      case "previous":
      case "next":
        if (!onStep(action === "next" ? 1 : -1)) return cue("bump");
        onMenu = false;
        cue("move");
        break;
      case "down":
        if (rows.length === 0 || !settled) return cue("bump");
        level = "more";
        break;
      case "back":
        onBack();
        break;
      default:
        cue("bump");
    }
  }

  const soft = { duration: duration.element };
  /** The last cover stays under the new one until that has fully come. */
  const beneath = (_node: Element) => ({ duration: duration.element });
</script>

<div
  class="page"
  bind:this={page}
  class:closing
  class:deep
  class:manual={level === "manual"}
  class:settled
  style:--cover-width="{COVER_VH * size.width}vh"
  style:--cover-tall="{COVER_VH * size.height}vh"
>
  <div class="scene">
    <!-- From Home the game's art is already there, behind the page. -->
    {#if !stay}
      <div class="art"><Backdrop game={rested} /></div>
    {/if}
    <!-- Darkness behind the words, so they read on any art. -->
    <div class="shade"></div>
    <FrostedArt game={rested} shown={deep} />
  </div>

  <div class="cover framed" class:focused={closing} class:boxed={box} class:pulsing bind:this={cover}>
    {#if box}
      <GameCase {game} {box} chosen {pulsing} />
    {:else}
      {#key game.id}
        <div class="picture" in:fade={soft} out:beneath>
          <FallbackImage sources={imageSources(game.artwork.cover)} alt={game.title}>
            {#snippet fallback()}
              <span class="cover-title">{game.title}</span>
            {/snippet}
          </FallbackImage>
        </div>
      {/key}
    {/if}
  </div>

  <div class="words">
    {#key game.id}
      <section class="about" out:fade={{ duration: duration.micro }}>
        <div class="logo rise" style:--order={0}>
          <TrimmedImage sources={imageSources(game.artwork.logo)} alt={game.title} stands="corner" lit>
            {#snippet fallback()}
              <h1>{game.title}</h1>
            {/snippet}
          </TrimmedImage>
        </div>
        <p class="meta">
          {#if known.ready && meta.length > 0}
            <span in:fade={soft}>{meta.join(" · ")}</span>
          {/if}
        </p>
        <div class="actions rise" style:--order={1}>
          <!-- Play: white, a solid triangle beside the word. Not installed: Install. -->
          <div class="play" class:chosen={!onMenu && !deep} data-spot="play" role="button" aria-label={play}>
            <svg viewBox="0 0 24 24" aria-hidden="true">
              {#if version.installed}
                <path class="solid" d="M8 5l11 7-11 7z" />
              {:else}
                <path d="M12 3.5v11M7.5 10l4.5 4.5 4.5-4.5M4.5 15.5v4.5h15v-4.5" />
              {/if}
            </svg>
            <span>{play}</span>
          </div>
          <div class="more framed pane" class:chosen={onMenu && !deep} data-spot="options" role="button" aria-label={say.common.options}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 7.5h14M5 12h14M5 16.5h14" /></svg>
          </div>
        </div>
        <p class="status rise" style:--order={2}>{status.join(" · ")}</p>
        <!-- With which controllers it can be played, as its store page has it. -->
        <div class="pads">
          {#if known.ready && listed(known.store)}
            {@const pads = padSupport(known.store)}
            <span in:fade={soft}><PadSign kind="xbox" />{pads.xbox}</span>
            <span in:fade={soft}><PadSign kind="playstation" />{pads.playstation}</span>
          {/if}
        </div>
      </section>
      {#if everPlayed}
        <div class="stats rise" style:--order={3} out:fade={{ duration: duration.micro }}>
          <GameStats {game} achievements={known.achievements} />
        </div>
      {/if}
      {#if known.ready && rows.length > 0}
        <div class="below" data-spot="below" in:fade={soft} out:fade={{ duration: duration.micro }}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 9l7 7 7-7" /></svg>
          {rows.map((row) => ROW_NAMES[row]).join(" · ")}
        </div>
      {/if}
    {/key}
    <div class="hints rise" style:--order={4}>
      <Hints
        hints={[
          { button: "confirm", label: onMenu ? say.common.options : play },
          ...(onMenu ? [] : [{ button: "options" as const, label: say.common.options }]),
          { button: "back", label: say.common.back },
          ...(steps ? [{ button: "bumpers" as const, label: say.game.games }] : []),
        ]}
      />
    </div>
  </div>

  {#if settled}
    {#key game.id}
      <GameMore
        {game}
        {rows}
        achievements={known.achievements}
        details={known.details}
        store={known.store}
        notes={known.notes}
        manual={known.manual}
        left={feed?.left}
        bind:level
      />
    {/key}
  {/if}

  {#if level === "manual"}
    <ManualReader {game} onClose={() => (level = beneathManual)} />
  {/if}
</div>

<style>
  .page {
    /* Over the game's own art the light is plain, not the theme's. */
    --lamp: #b4b8c2;
    --edge-foot: 9vh;
    position: fixed;
    inset: 0;
    overflow: hidden;
  }

  .scene,
  .art,
  .shade {
    position: absolute;
    inset: 0;
  }

  .scene {
    animation: appear var(--motion-page) var(--ease-leave) backwards;
  }

  @keyframes appear {
    from {
      opacity: 0;
    }
  }

  .shade {
    background:
      linear-gradient(to top, rgb(0 0 0 / 0.78), rgb(0 0 0 / 0.3) 45%, transparent 72%),
      linear-gradient(to right, rgb(0 0 0 / 0.5), transparent 60%);
  }

  /* The cover, lit like the tile it was as it leaves; on the page only the
     buttons are chosen. Down, it shrinks up into the corner beside the name. */
  .cover {
    position: absolute;
    left: var(--edge);
    bottom: var(--edge-foot);
    z-index: 1;
    --cover-height: 36vh;
    width: var(--cover-width);
    height: var(--cover-tall);
    background: rgb(20 22 26);
    box-shadow: 0 1.2vh 4vh rgb(0 0 0 / 0.45);
    transform-origin: 0 0;
    transition: transform calc(var(--motion-level) * 0.8) var(--ease-page);
  }

  /* The light it stood in in the row: it goes as the cover comes, and is back as
     it leaves. By its opacity, so the cover's flight stays on the GPU (app.css). */
  .cover::before,
  .cover::after {
    animation: unlit var(--motion-page) var(--ease-leave);
    transition-duration: var(--motion-element);
  }

  /* A box has its own shadow and edge. */
  .cover.boxed {
    background: none;
    box-shadow: none;
  }

  .cover.boxed::before,
  .cover.boxed::after {
    content: none;
  }

  .deep .cover {
    transform: translateY(calc(var(--cover-tall) - 86.5vh)) scale(0.25);
    transition-duration: var(--motion-level);
  }

  /* The booklet has the screen to itself. */
  .cover {
    transition-property: transform, opacity;
  }

  .manual .cover {
    opacity: 0;
  }

  @keyframes unlit {
    from {
      visibility: visible;
      opacity: 1;
    }
  }

  .picture {
    position: absolute;
    inset: 0;
    overflow: hidden;
  }

  .cover-title {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    padding: 1.5vh;
    text-align: center;
    font-size: 2.4vh;
    font-weight: 600;
  }

  .pulsing .picture {
    animation: pulse 0.9s ease-in-out infinite alternate;
  }

  @keyframes pulse {
    to {
      opacity: 0.45;
    }
  }

  /* Everything written on the first level. Down, and when the page goes, it
     makes way quietly; back up, it returns with the art. */
  .words {
    position: absolute;
    inset: 0;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
    transition:
      opacity calc(var(--motion-level) * 0.8) var(--ease-page),
      transform calc(var(--motion-level) * 0.8) var(--ease-page);
  }

  .deep .words {
    opacity: 0;
    transform: translateY(-2.2vh);
    transition-duration: var(--motion-element);
    transition-timing-function: var(--ease-leave);
  }

  .closing .words {
    opacity: 0;
    transform: translateY(2vh);
    transition-duration: var(--motion-micro);
    transition-timing-function: var(--ease-out);
  }

  .closing .scene {
    opacity: 0;
    transition: opacity calc(var(--motion-page) * 0.8) var(--ease-leave);
  }

  /* One after another, each a moment behind the last, once the cover is well
     on its way; from game to game at once. */
  .rise {
    animation: rise var(--motion-page) var(--ease-page) backwards;
    animation-delay: calc(140ms + var(--order) * 40ms);
  }

  .settled .rise {
    animation-delay: calc(var(--order) * 40ms);
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(2vh);
    }
  }

  /* Beside the cover, standing on its foot. */
  .about {
    position: absolute;
    left: calc(var(--edge) + var(--cover-width) + 4.5vh);
    bottom: var(--edge-foot);
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    width: min(66vh, 100vw - 2 * var(--edge) - 68vh - var(--cover-width));
  }

  .logo {
    position: relative;
    width: min(44vh, 100%);
    height: 14vh;
    margin-bottom: 2.4vh;
  }

  .logo :global(img) {
    filter: drop-shadow(0 0.4vh 1.6vh rgb(0 0 0 / 0.5));
  }

  h1 {
    position: absolute;
    left: 0;
    bottom: 0;
    width: max-content;
    max-width: 62vh;
    margin: 0;
    font-size: 4.8vh;
    font-weight: 700;
    line-height: 1.05;
  }

  .meta,
  .status {
    max-width: 100%;
    margin: 0;
    overflow: hidden;
    font-weight: 500;
    line-height: 1.3;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .meta {
    height: 2.6vh;
    margin-bottom: 2.4vh;
    font-size: 2vh;
    color: rgb(244 244 245 / 0.75);
  }

  .status {
    margin-top: 2.3vh;
    font-size: 1.9vh;
    font-variant-numeric: tabular-nums;
    color: rgb(244 244 245 / 0.75);
  }

  .pads {
    display: flex;
    gap: 3vh;
    height: 2.6vh;
    margin-top: 1.6vh;
    font-size: 1.9vh;
    font-weight: 500;
    white-space: nowrap;
    color: rgb(244 244 245 / 0.75);
  }

  .pads span {
    display: flex;
    align-items: center;
    gap: 1.1vh;
  }

  .actions {
    display: flex;
    gap: 2vh;
  }

  .play,
  .more {
    display: flex;
    align-items: center;
    justify-content: center;
    position: relative;
    height: 7.5vh;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .chosen {
    transform: scale(1.05);
  }

  /* White already: in the light it shines. */
  .play::after {
    content: "";
    position: absolute;
    inset: 0;
    box-shadow:
      0 0 1.6vh rgb(255 255 255 / 0.4),
      0 0 6vh rgb(255 255 255 / 0.32);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .play.chosen::after {
    opacity: 1;
  }

  .play {
    gap: 1.6vh;
    min-width: 25vh;
    padding: 0 4.4vh 0 3.2vh;
    box-sizing: border-box;
    color: #000;
    background: var(--accent);
    font-size: 2.8vh;
    font-weight: 700;
    text-shadow: none;
  }

  .more {
    width: 7.5vh;
    background: rgb(0 0 0 / 0.28);
    box-shadow: inset 0 0 0 0.14vh rgb(255 255 255 / 0.5);
  }

  .play svg,
  .more svg {
    width: 3.2vh;
    height: 3.2vh;
    fill: none;
    stroke: #000;
    stroke-width: 2.2;
  }

  .more svg {
    stroke: var(--text);
    stroke-width: 1.8;
  }

  .play .solid {
    fill: #000;
    stroke-width: 1.2;
    stroke-linejoin: round;
  }

  .stats {
    position: absolute;
    right: var(--edge);
    bottom: 16.7vh;
  }

  .hints {
    position: absolute;
    right: var(--edge);
    bottom: 5vh;
  }

  /* What waits below, at the foot of the screen. */
  .below {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 1.8vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.4vh;
    font-size: 1.6vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.65);
  }

  .below svg {
    width: 2.2vh;
    height: 2.2vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
  }
</style>
