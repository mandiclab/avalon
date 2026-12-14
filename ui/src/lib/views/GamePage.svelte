<script lang="ts" module>
  /**
   * Where a chosen game's cover stands on the home row, in px: the page puts
   * its cover there, so coming from the row it never moves. Mirrors the row's
   * layout (Home.svelte): a 30vh tile grown by 9%, its foot 2vh above the
   * bottom, lined up on the screen's edge.
   */
  export function homeSpot(): DOMRect {
    const vh = window.innerHeight / 100;
    const height = 32.7 * vh;
    const width = (height * 2) / 3;
    const left = window.innerWidth * 0.05 - 0.9 * vh;
    return new DOMRect(left, window.innerHeight - 2 * vh - height, width, height);
  }
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import { api, imageSources } from "../api";
  import AchievementStrip, { inOrder } from "../components/AchievementStrip.svelte";
  import GameDetails, { SORT_NAMES, SORTS, type Sort } from "../components/GameDetails.svelte";
  import Backdrop from "../components/Backdrop.svelte";
  import FallbackImage from "../components/FallbackImage.svelte";
  import Hints from "../components/Hints.svelte";
  import { onAction, type Action } from "../input";
  import { duration, easing } from "../motion";
  import { stage } from "../stage.svelte";
  import type { Achievement, Game, GameDetails as Details } from "../types";
  import { DIAMOND } from "../shapes";

  // A game's own page: its art across the screen, its cover where it was
  // chosen, and beside the cover its logo, what you have done in it and a
  // large Play button (Install for a game that is not installed). The cover
  // flies in from where the game was chosen (from the home row it simply
  // stays) and flies back there when B closes the page. Beside Play are the
  // game's achievements: right from Play goes into them, left from the first
  // (or B) back to Play. Down goes on to the page's lower part: what the game
  // is, and every achievement in a list that can be sorted (options); up from
  // its top, or B, comes back.
  interface Props {
    game: Game;
    /** Where the game was chosen: its cover's place on screen now, if it is on screen. */
    origin: () => DOMRect | null;
    /** The cover stays where it was chosen (the home row) instead of flying to the page's place. */
    stay: boolean;
    /** The page is going: the cover flies back and the rest fades. */
    closing: boolean;
    /** Steam is opening the install dialog: the cover pulses. */
    pulsing: boolean;
    onPlay: (game: Game) => void;
    onBack: () => void;
    /** The page has gone: the cover is back where it came from. */
    onClosed: () => void;
  }

  let { game, origin, stay, closing, pulsing, onPlay, onBack, onClosed }: Props = $props();

  // Where the cover rests on the page: the chosen tile's place on the home row
  // once it has settled. Not the tile's rect now: chosen right after a step,
  // the tile is still sliding and growing into that place.
  const spot = homeSpot();

  let cover = $state<HTMLElement>();

  /** Two places on screen that look the same (within a pixel). */
  function near(a: DOMRect, b: DOMRect): boolean {
    return Math.abs(a.left - b.left) < 1 && Math.abs(a.top - b.top) < 1 && Math.abs(a.width - b.width) < 1;
  }

  /** The transform that puts the cover, at rest in `spot`, onto `rect`. */
  function onto(rect: DOMRect): string {
    return `translate(${rect.left - spot.left}px, ${rect.top - spot.top}px) scale(${rect.width / spot.width})`;
  }

  // Opening: the cover flies from where it was chosen into its place. From the
  // home row it is already there, unless the tile was still on its way: then
  // it finishes that way.
  $effect(() => {
    const from = untrack(origin);
    if (!cover || !from || (stay && near(from, spot))) return;
    cover.animate([{ transform: onto(from) }, { transform: "none" }], {
      duration: duration.scene,
      easing: easing.scene,
    });
  });

  // Closing: back to where it came from (looked up again: the view may have
  // moved), or, if that is gone, it fades where it is. From the home row it
  // stays where it is: the row is still on its way back up under it (asked
  // now, its tile would be down where the row hid), and arrives right there.
  $effect(() => {
    if (!closing || !cover) return;
    const to = stay ? spot : origin();
    const flight = cover.animate(
      to ? [{ transform: "none" }, { transform: onto(to) }] : [{ opacity: 1 }, { opacity: 0 }],
      { duration: duration.scene, easing: easing.scene, fill: "forwards" },
    );
    flight.finished.then(onClosed, onClosed);
  });

  // While the page is open its game is the chosen one: its music plays, the scene knows it.
  $effect(() => {
    // Only the page's game is followed: what was chosen before is just remembered.
    const before = untrack(() => stage.game);
    stage.game = game;
    stage.page = game.id;
    return () => {
      stage.game = before;
      stage.page = null;
    };
  });

  // The game's achievements (and those of the games merged into it: the furthest along), once read.
  let achievements = $state<Achievement[]>([]);
  $effect(() => {
    const ids = [game.id, ...game.merged];
    let current = true;
    api
      .achievements(ids)
      .then((list) => current && (achievements = inOrder(list)))
      .catch(() => {});
    return () => (current = false);
  });
  /** The cursor is on the achievements (which one: `badge`), not on Play. */
  let browsing = $state(false);
  let badge = $state(0);

  // The lower part: its details once read, whether it is shown, which row is chosen, the order.
  let details = $state<Details | null>(null);
  $effect(() => {
    const ids = [game.id, ...game.merged];
    let current = true;
    api
      .gameDetails(ids)
      .then((found) => current && (details = found))
      .catch(() => {});
    return () => (current = false);
  });
  let below = $state(false);
  let row = $state(0);
  let sort = $state<Sort>("recent");

  $effect(() => onAction(handle));

  function handle(action: Action) {
    if (closing) return cue(null);
    if (below) return browseBelow(action);
    if (action === "down") {
      below = true;
      row = 0;
      return cue("move");
    }
    if (browsing) return browse(action);
    switch (action) {
      case "confirm":
        onPlay(game);
        break;
      case "right":
        if (achievements.length === 0) return cue("bump");
        browsing = true;
        badge = 0;
        cue("move");
        break;
      case "back":
        onBack();
        break;
      default:
        cue("bump");
    }
  }

  function browseBelow(action: Action) {
    switch (action) {
      case "up":
        if (row > 0) row--;
        else below = false;
        cue("move");
        break;
      case "down":
        if (row + 1 >= achievements.length) return cue("bump");
        row++;
        cue("move");
        break;
      case "options":
        sort = SORTS[(SORTS.indexOf(sort) + 1) % SORTS.length];
        row = 0;
        cue("move");
        break;
      case "back":
        below = false;
        cue("move");
        break;
      default:
        cue("bump");
    }
  }

  function browse(action: Action) {
    switch (action) {
      case "left":
        if (badge === 0) browsing = false;
        else badge--;
        cue("move");
        break;
      case "right":
        if (badge + 1 >= achievements.length) return cue("bump");
        badge++;
        cue("move");
        break;
      case "back":
        browsing = false;
        cue("move");
        break;
      default:
        cue("bump");
    }
  }

  const hours = $derived.by(() => {
    const minutes = game.playtime ?? 0;
    return minutes < 60 ? `${minutes} min` : `${Math.round(minutes / 60).toLocaleString("en-US")} h`;
  });

  /** When the game was last played, the way people say it. */
  const lastPlayed = $derived.by(() => {
    if (!game.lastPlayed) return "Never played";
    const then = new Date(game.lastPlayed * 1000);
    const today = new Date();
    const days = Math.round((startOfDay(today) - startOfDay(then)) / 86_400_000);
    if (days <= 0) return "Played today";
    if (days === 1) return "Played yesterday";
    if (days < 7) return `Played ${days} days ago`;
    if (days < 30) return `Played ${Math.floor(days / 7)} week${days < 14 ? "" : "s"} ago`;
    const sameYear = then.getFullYear() === today.getFullYear();
    return `Played ${then.toLocaleDateString("en-US", { month: "short", day: "numeric", ...(sameYear ? {} : { year: "numeric" }) })}`;
  });

  function startOfDay(date: Date): number {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
  }

  // The page's words and button rise softly into place once the cover is settling.
  function rise(_node: Element) {
    return {
      delay: duration.element / 2,
      duration: duration.scene,
      easing: (t: number) => 1 - (1 - t) ** 3,
      css: (t: number, u: number) => `opacity: ${t}; transform: translateY(${u * 2}vh)`,
    };
  }
</script>

<div class="page" class:closing>
  <div class="backdrop" in:fade|global={{ duration: duration.scene }}>
    <!-- From the home row the game's art is already there, behind the page. -->
    {#if !stay}
      <Backdrop {game} />
    {/if}
    <!-- Darkness behind the words, so they read on any art. -->
    <div class="shade"></div>
    <!-- Down on the lower part: the art darkens under the words. -->
    <div class="deep" class:shown={below}></div>
  </div>

  <!-- The page and its lower part, one under the other; down slides it up. -->
  <div class="sheet" class:below>

  <div
    class="cover"
    class:pulsing
    bind:this={cover}
    style:left="{spot.left}px"
    style:top="{spot.top}px"
    style:width="{spot.width}px"
    style:height="{spot.height}px"
  >
    <FallbackImage sources={imageSources(game.artwork.cover)} alt={game.title}>
      {#snippet fallback()}
        <span class="cover-title">{game.title}</span>
      {/snippet}
    </FallbackImage>
  </div>

  <section class="about" style:left="{spot.right}px" style:bottom="{window.innerHeight - spot.bottom}px" in:rise|global>
    <div class="logo">
      <FallbackImage sources={imageSources(game.artwork.logo)} alt={game.title}>
        {#snippet fallback()}
          <h1>{game.title}</h1>
        {/snippet}
      </FallbackImage>
    </div>

    <p class="facts" class:resting={browsing}>
      <span class="fact">
        <!-- A clock, drawn in lines like the icons in Settings. -->
        <svg class="line" viewBox="0 0 24 24" aria-hidden="true">
          <path d="M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3.5 2.5" />
        </svg>
        {hours}
      </span>
      {#if game.achievements}
        <span class="fact">
          <!-- Three small diamonds; with every achievement, the one diamond of a perfect game. -->
          <svg viewBox="0 0 24 24" aria-hidden="true">
            {#if game.achievements.unlocked >= game.achievements.total}
              <path d={DIAMOND} />
            {:else}
              {#each [[6.5, 0.5], [0.5, 11], [12.5, 11]] as [x, y] (x + y)}
                <path transform="translate({x} {y}) scale(0.46)" d={DIAMOND} />
              {/each}
            {/if}
          </svg>
          {game.achievements.unlocked} / {game.achievements.total}
        </span>
      {/if}
      <span class="fact quiet">{game.installed ? lastPlayed : "Not installed"}</span>
    </p>

    <div class="actions">
    <!-- Play: white, a solid triangle beside the word. Not installed: Install. -->
    <div class="play" class:resting={browsing} role="button" aria-label={game.installed ? "Play" : "Install"}>
      <svg class="glyph" viewBox="0 0 24 24" aria-hidden="true">
        {#if game.installed}
          <path class="solid" d="M8 5l11 7-11 7z" />
        {:else}
          <path d="M12 3.5v11M7.5 10l4.5 4.5 4.5-4.5M4.5 15.5v4.5h15v-4.5" />
        {/if}
      </svg>
      <span>{game.installed ? "Play" : "Install"}</span>
    </div>
    {#if achievements.length > 0}
      <div class="achievements" in:fade={{ duration: duration.element }}>
        <AchievementStrip list={achievements} at={badge} active={browsing} />
      </div>
    {/if}
    </div>
  </section>

  <div class="hints" in:rise|global>
    <Hints
      hints={browsing
        ? [
            { button: "move", label: "Achievements" },
            { button: "back", label: "Back" },
          ]
        : [
            { button: "confirm", label: game.installed ? "Play" : "Install" },
            { button: "back", label: "Back" },
          ]}
    />
  </div>

  <div class="lower">
    <GameDetails {game} {details} {achievements} {sort} at={row} active={below} />
    <div class="hints">
      <Hints
        hints={[
          ...(achievements.length > 0
            ? [
                { button: "volume" as const, label: "Achievements" },
                { button: "options" as const, label: `Sort: ${SORT_NAMES[sort]}` },
              ]
            : []),
          { button: "back", label: "Back" },
        ]}
      />
    </div>
  </div>
  </div>
</div>

<style>
  .page {
    position: fixed;
    inset: 0;
    z-index: 3;
  }

  .backdrop,
  .shade,
  .deep {
    position: absolute;
    inset: 0;
  }

  .deep {
    background: rgb(0 0 0 / 0.6);
    opacity: 0;
    transition: opacity var(--motion-scene) var(--ease-scene);
  }

  .deep.shown {
    opacity: 1;
  }

  /* The page, and under it (a screen lower) its lower part; down slides both up. */
  .sheet {
    position: absolute;
    inset: 0;
    transition: transform var(--motion-scene) var(--ease-scene);
  }

  .sheet.below {
    transform: translateY(-100%);
  }

  .lower {
    position: absolute;
    top: 100%;
    left: 0;
    width: 100%;
    height: 100%;
  }

  .shade {
    background:
      linear-gradient(to top, rgb(0 0 0 / 0.75), rgb(0 0 0 / 0.25) 45%, transparent 70%),
      linear-gradient(to right, rgb(0 0 0 / 0.45), transparent 60%);
  }

  /* The cover arrives lit like the chosen tile it was, and its outline fades:
     on the page only Play is chosen. Going back, it lights up again. */
  .cover {
    position: absolute;
    overflow: hidden;
    background: rgb(255 255 255 / 0.06);
    outline: 0.35vh solid transparent;
    animation: unlit var(--motion-element) var(--ease-out);
    transition: outline-color var(--motion-element) var(--ease-out);
    transform-origin: 0 0;
    will-change: transform;
  }

  .cover-title {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    padding: 1.5vh;
    text-align: center;
    font-size: 2.2vh;
    font-weight: 600;
  }

  .pulsing {
    animation: pulse 0.9s ease-in-out infinite alternate;
  }

  @keyframes pulse {
    to {
      opacity: 0.45;
    }
  }

  /* Beside the cover, standing on its foot: the logo, the facts, Play. */
  .about {
    position: absolute;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2.6vh;
    margin-left: 4.5vh;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .logo {
    width: 52vh;
    height: 16vh;
    margin-bottom: 1vh;
  }

  .logo :global(img) {
    object-fit: contain;
    object-position: left bottom;
    filter: drop-shadow(0 0.4vh 1.6vh rgb(0 0 0 / 0.5));
  }

  h1 {
    display: flex;
    align-items: flex-end;
    height: 100%;
    margin: 0;
    font-size: 5vh;
    font-weight: 700;
    line-height: 1.05;
  }

  .facts {
    display: flex;
    align-items: center;
    gap: 3.2vh;
    margin: 0;
    font-size: 2.1vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .fact {
    display: inline-flex;
    align-items: center;
    gap: 0.9vh;
  }

  .fact svg {
    width: 2.2vh;
    height: 2.2vh;
    fill: var(--text);
  }

  .fact svg.line {
    fill: none;
    stroke: var(--text);
    stroke-width: 2;
  }

  /* Browsing the achievements: the facts make way for what the chosen one is. */
  .facts {
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .facts.resting {
    opacity: 0;
  }

  .quiet {
    color: var(--text-dim);
    font-weight: 500;
  }

  /* The page reaches to the right edge, so the achievements beside Play can too. */
  .about {
    right: var(--edge);
  }

  /* Play and, beside it, the achievements: their row stands on Play's line. */
  .actions {
    display: flex;
    align-items: flex-end;
    gap: 4.5vh;
    width: 100%;
  }

  .achievements {
    display: flex;
    flex: 1;
    min-width: 0;
  }

  /* Play: a white bar, ringed while chosen. */
  .play {
    position: relative;
    display: flex;
    align-items: center;
    gap: 1.8vh;
    height: 7.6vh;
    padding: 0 5vh 0 2.4vh;
    color: #000;
    background: var(--accent);
    outline: 0.35vh solid var(--accent);
    outline-offset: 0.6vh;
    font-size: 2.8vh;
    font-weight: 700;
    letter-spacing: 0.02em;
    text-shadow: none;
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  /* The cursor is on the achievements: Play is no longer ringed. */
  .play.resting {
    outline-color: transparent;
  }

  .glyph {
    width: 3.4vh;
    height: 3.4vh;
    fill: none;
    stroke: #000;
    stroke-width: 2.2;
    stroke-linejoin: miter;
  }

  .glyph .solid {
    fill: #000;
    stroke-width: 1.2;
    stroke-linejoin: round;
  }

  .closing .cover {
    outline-color: var(--accent);
  }

  @keyframes unlit {
    from {
      outline-color: var(--accent);
    }
  }

  .hints {
    position: absolute;
    right: var(--edge);
    bottom: 5vh;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
    transition: opacity var(--motion-element) var(--ease-out);
  }

  /* Going: everything but the cover fades as it flies back. */
  .closing .about,
  .closing .hints {
    opacity: 0;
  }

  .closing .backdrop {
    opacity: 0;
    transition: opacity var(--motion-scene) var(--ease-scene);
  }
</style>
