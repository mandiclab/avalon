<script lang="ts">
  import { flip } from "svelte/animate";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import Backdrop from "../components/Backdrop.svelte";
  import Cover from "../components/Cover.svelte";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import PlaceIcon from "../components/PlaceIcon.svelte";
  import Tile from "../components/Tile.svelte";
  import { markSteered, onAction, takeSteering, type Action } from "../input";
  import { prefetchBackdrop, prepareBackdrop } from "../images";
  import { duration, glide, textRise } from "../motion";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";

  interface Props {
    games: Game[];
    launchingId: string | null;
    /** What has focus: a game id, a tile id (settings, library, home, add), or null for
        the home tile, where avalon opens. Bindable so the parent can restore it when coming back. */
    focus?: string | null;
    /** A game chosen (A): its page opens. */
    onLaunch: (game: Game) => void;
    onLibrary: () => void;
    /** The + tile at the end of the row: the Library, to put games on the row. */
    onAddGames: () => void;
    onSettings: () => void;
    /** Opens Steam's store, in Steam's Big Picture. */
    onStore: () => void;
    /** The options button on a game. */
    onOptions: (game: Game) => void;
    /** The chosen game's page is open: the row steps down out of sight, its cover stays on the page. */
    paged?: boolean;
    /** The user rearranged the games; called with the new order. */
    onReorder: (games: Game[]) => void;
    /** Shelves of the Library pinned under the row, in order, each with its games. */
    pinned?: PinnedShelf[];
    /** The options button on a game of a pinned shelf. */
    onShelfOptions?: (game: Game) => void;
  }

  interface PinnedShelf {
    id: string;
    name: string;
    games: Game[];
  }

  const LIBRARY = "library";
  const HOME = "home";
  const ADD = "add";
  const SETTINGS = "settings";
  const STORE = "store";

  let {
    games,
    launchingId,
    focus = $bindable(null),
    onLaunch,
    onLibrary,
    onAddGames,
    onSettings,
    onStore,
    onOptions,
    paged = false,
    onReorder,
    pinned = [],
    onShelfOptions,
  }: Props = $props();

  // The pinned shelves under the row. From a game, down brings the next shelf
  // up into the row's place (the row goes up and away), up the one before; the
  // cursor keeps its column. Left from a shelf's first game, or B, comes back
  // to the row: left to the Home tile, B to the game it left from. `level` 0
  // is the row itself, 1 the first pinned shelf; `column` the game on it.
  let level = $state(0);
  let column = $state(0);
  const pinnedShelf = $derived(level > 0 ? (pinned[level - 1] ?? null) : null);
  const shelfGame = $derived(pinnedShelf?.games[Math.min(column, pinnedShelf.games.length - 1)] ?? null);
  // Shelves can go (unpinned, emptied) while one is shown: back to what is left.
  $effect(() => {
    if (level > pinned.length) level = pinned.length;
  });

  // Moving a game (Options > Move): it is picked up, left/right carry it, A
  // puts it down, B puts it back. While it is held, `draft` is the order on
  // screen; it is only saved on A. Held by the right trigger instead, letting
  // go of it puts the game down too.
  let draft = $state<Game[] | null>(null);
  let grabbed = false;
  const editing = $derived(draft !== null);
  // Up on the Home tile (or any tile left of it): the row steps down and the theme's scene can be
  // explored. The left stick moves, the right stick turns, the triggers zoom
  // (names show once zoomed in). While the row still peeks out, down or B
  // comes back; once anything is steered the row goes away completely, the
  // D-pad rests and only B comes back.
  let exploring = $state(false);
  let roaming = $state(false);

  /** Options > Move: picks the game up. */
  export function move(id: string) {
    focus = id;
    draft = [...games];
    grabbed = false;
    view = follow(slots.indexOf(id), slots.indexOf(id));
    cue("pickup");
  }
  const shelf = $derived(draft ?? games);

  // Browsing, the focused tile stays at the left edge and the row slides under
  // it. A carried game instead keeps two tiles of room on each side, so it is
  // clear where it is going: the row slides back to show them when it is
  // picked up, and only follows once the game reaches that room.
  const CARRY_ROOM = 2;
  let view = $state(0);

  /** The first tile shown while a game is carried at `at`, moving on from `from`. */
  function follow(at: number, from: number): number {
    const tiles = track.children as HTMLCollectionOf<HTMLElement>;
    const step = tiles.length > 1 ? tiles[1].offsetLeft - tiles[0].offsetLeft : 0;
    if (step <= 0) return at;
    const fit = Math.max(1, Math.floor((section.clientWidth - track.offsetLeft) / step));
    const room = Math.min(CARRY_ROOM, Math.floor((fit - 1) / 2));
    const first = Math.min(Math.max(from, at + room - (fit - 1)), at - room);
    return Math.max(0, Math.min(first, slots.length - fit));
  }

  // The row: library tile, home tile, then the games. Focus is kept by
  // identity, so it survives games being added, removed or moved.
  // Settings sits left of the library (addons are found in Settings).
  const LEADING = [SETTINGS, STORE, LIBRARY, HOME];
  const slots = $derived([...LEADING, ...shelf.map((game) => game.id), ADD]);
  const FIRST_GAME = LEADING.length;
  // Where focus was last, for when its game leaves the row (Remove from home,
  // hidden): focus moves on to the next game, or the one before at the end.
  let lastPosition = 0;
  const position = $derived.by(() => {
    const at = focus === null ? -1 : slots.indexOf(focus);
    if (at !== -1) return at;
    if (focus === null || shelf.length === 0 || lastPosition < FIRST_GAME) return slots.indexOf(HOME);
    return Math.min(lastPosition, FIRST_GAME + shelf.length - 1);
  });
  $effect(() => {
    lastPosition = position;
    if (focus !== null && focus !== slots[position]) focus = slots[position];
  });
  // A chosen tile shows what its place is for (its icon comes alive), unless games are being moved.
  const showing = (tile: string) => slots[position] === tile && !editing;

  // The tile the row is lined up on: the focused one, or while carrying the view.
  const shown = $derived(editing ? view : position);
  const focusedGame = $derived(shelf[position - FIRST_GAME] ?? null);
  // A step that goes nowhere (the end of the row) knocks instead of ticking.
  const focusAt = (next: number) => {
    if (next === position) cue("bump");
    focus = slots[next];
  };

  const tileTitles: Record<string, string> = {
    [LIBRARY]: "Library",
    [HOME]: "Home",
    [ADD]: "Add games",
    [SETTINGS]: "Settings",
    [STORE]: "Store",
  };
  const title = $derived(focusedGame?.title ?? tileTitles[slots[position]]);
  /** The game chosen on screen: on the pinned shelf shown, or on the row. */
  const chosenGame = $derived(pinnedShelf ? shelfGame : focusedGame);
  const hints: Hint[] = $derived(
    draft
      ? [
          { button: "move", label: "Move" },
          { button: "confirm", label: "Place" },
          { button: "back", label: "Cancel" },
        ]
      : exploring
        ? [
            { button: "stick", label: "Move" },
            { button: "turn", label: "Rotate" },
            { button: "zoom", label: "Zoom" },
            { button: "back", label: "Back" },
          ]
        : [],
  );

  // The background follows focus after a short pause, so scrolling fast
  // through the shelf does not load and animate every hero along the way.
  const BACKDROP_DELAY_MS = 180;
  // Decoding starts sooner, as soon as focus rests for a moment, so the art is
  // ready by the time the swap begins; held keys (faster than this) skip it.
  const PREPARE_DELAY_MS = 60;
  let backdropGame = $state<Game | null>(null);
  // Every game's art is fetched once up front (downloaded and cached if remote).
  $effect(() => shelf.forEach(prefetchBackdrop));
  $effect(() => {
    // While exploring the scene the theme shows, not the game's art.
    const game = exploring ? null : chosenGame;
    const prepare = setTimeout(() => game && prepareBackdrop(game), PREPARE_DELAY_MS);
    const timer = setTimeout(() => (backdropGame = game), BACKDROP_DELAY_MS);
    return () => {
      clearTimeout(prepare);
      clearTimeout(timer);
    };
  });

  $effect(() => {
    stage.game = backdropGame;
    return () => (stage.game = null);
  });

  // Where the row will rest (its moves are still under way), told to the theme
  // so its lights spread over all the free room. Layout offsets ignore
  // transforms; the row's own shifts are added from the same state that drives them.
  const ROW_EDIT_RAISE_VH = 25;
  // On the Home tile the row stands at its place, with room below it for what
  // lies under; among the games it steps down a little, as they are what matters
  // then. Exploring (up from Home) steps it much further, so only its top peeks out.
  const ROW_EXPLORE_LOWER_VH = 24;
  const ROW_GAMES_LOWER_VH = 4;
  const ROW_LOWER_VH = $derived(exploring ? ROW_EXPLORE_LOWER_VH : ROW_GAMES_LOWER_VH);
  const lowered = $derived(!editing && (exploring || level > 0 || slots[position] !== HOME));
  // Roaming the scene: the row leaves the screen, and the scene has all of it.
  const ROW_GONE_VH = 30;
  let section: HTMLElement;
  let track: HTMLElement;
  let stackShift = $state(0);
  $effect(() => {
    const at = level;
    void pinned.length;
    const measure = () => {
      // Both in the same stack, so its own slide (and the row's) cancels out.
      const shelves = section.querySelectorAll<HTMLElement>(".stack .block > .shelf");
      const to = shelves[at];
      stackShift = to ? shelves[0].getBoundingClientRect().top - to.getBoundingClientRect().top : 0;
    };
    measure();
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  });

  $effect(() => {
    const at = shown;
    const lift = editing ? ROW_EDIT_RAISE_VH : lowered ? -ROW_LOWER_VH : 0;
    void roaming;
    void exploring;
    void slots.length;
    const publish = () => {
      const tiles = track.children as HTMLCollectionOf<HTMLElement>;
      const last = tiles[tiles.length - 1];
      if (!last) return;
      const step = tiles.length > 1 ? tiles[1].offsetLeft - tiles[0].offsetLeft : 0;
      stage.shelf = {
        top: roaming ? window.innerHeight : section.offsetTop - (lift * window.innerHeight) / 100,
        // Into exploring (and away) the row descends slowly; back it comes at the usual pace.
        motion: exploring ? "descent" : "scene",
        right: section.offsetLeft + last.offsetLeft + last.offsetWidth - at * step,
      };
    };
    publish();
    window.addEventListener("resize", publish);
    return () => window.removeEventListener("resize", publish);
  });
  $effect(() => () => (stage.shelf = null));
  $effect(() => {
    stage.focus = pinnedShelf ? (shelfGame?.id ?? null) : (slots[position] ?? null);
    return () => (stage.focus = null);
  });
  $effect(() => {
    stage.exploring = exploring;
    return () => (stage.exploring = false);
  });

  $effect(() => onAction(handle));
  $effect(() => {
    if (!exploring) return;
    const release = takeSteering(() => (roaming = true));
    return () => {
      release();
      roaming = false;
    };
  });

  function handle(action: Action) {
    if (draft) carry(action, draft);
    else if (exploring) explore(action);
    else if (pinnedShelf) browseShelf(action, pinnedShelf);
    else browse(action);
  }

  /** On a pinned shelf: its games left and right, the shelves up and down. */
  function browseShelf(action: Action, on: PinnedShelf) {
    const at = Math.min(column, on.games.length - 1);
    switch (action) {
      case "up":
        if (level === 1) backToRow(FIRST_GAME + Math.min(at, shelf.length - 1));
        else stepShelf(-1, at);
        break;
      case "down":
        if (level >= pinned.length) return cue("bump");
        stepShelf(1, at);
        break;
      case "left":
        if (at > 0) {
          column = at - 1;
          cue("move");
        } else backToRow(slots.indexOf(HOME));
        break;
      case "right":
        if (at + 1 >= on.games.length) return cue("bump");
        column = at + 1;
        cue("move");
        break;
      case "back":
        // To the game on the row it was left from.
        backToRow(null);
        break;
      case "confirm":
        if (shelfGame) onLaunch(shelfGame);
        break;
      case "options":
        if (shelfGame) onShelfOptions?.(shelfGame);
        break;
      case "grab":
        cue("bump");
        break;
    }
  }

  function stepShelf(step: number, at: number) {
    level += step;
    const next = pinned[level - 1];
    column = Math.min(at, Math.max(next.games.length - 1, 0));
    cue("move");
  }

  /** Back to the row: onto the slot `at` (an index of the row), or where it was left. */
  function backToRow(at: number | null) {
    level = 0;
    if (at !== null && at >= 0) focus = slots[at];
    cue("move");
  }

  function explore(action: Action) {
    // Up and down only arrive while the row still peeks out: down comes back,
    // up goes on into the scene and the row steps away, as when steering.
    if (action === "back" || action === "down") exploring = false;
    else if (action === "up") markSteered();
    else if (action !== "grab" && action !== "drop") cue("bump");
  }

  function browse(action: Action) {
    switch (action) {
      case "up":
        // From the Home tile and the tiles left of it into the scene; from a
        // game nowhere (the player is in the View menu).
        if (position < FIRST_GAME) exploring = true;
        else cue("bump");
        break;
      case "down":
        // From a game (or the + after them) down to the first pinned shelf, in the same column.
        if (pinned.length === 0 || position < FIRST_GAME) return cue("bump");
        level = 1;
        column = Math.min(position - FIRST_GAME, pinned[0].games.length - 1);
        cue("move");
        break;
      case "back":
        cue(null);
        break;
      case "options":
        if (focusedGame) onOptions(focusedGame);
        break;
      case "grab":
        // Only games can be carried.
        if (!focusedGame) return cue("bump");
        move(focusedGame.id);
        grabbed = true;
        break;
      case "left":
        focusAt(Math.max(position - 1, 0));
        break;
      case "right":
        focusAt(Math.min(position + 1, slots.length - 1));
        break;
      case "confirm": {
        const slot = slots[position];
        focus = slot;
        if (focusedGame) onLaunch(focusedGame);
        else if (slot === LIBRARY) onLibrary();
        else if (slot === ADD) onAddGames();
        else if (slot === SETTINGS) onSettings();
        else if (slot === STORE) onStore();
        else cue("bump");
        break;
      }
    }
  }

  function carry(action: Action, order: Game[]) {
    switch (action) {
      case "left":
      case "right": {
        const from = position - FIRST_GAME;
        const to = from + (action === "left" ? -1 : 1);
        if (to < 0 || to >= order.length) return cue("bump");
        const next = [...order];
        [next[from], next[to]] = [next[to], next[from]];
        draft = next;
        view = follow(to + FIRST_GAME, view);
        break;
      }
      case "up":
      case "down":
        cue("bump");
        break;
      case "drop":
        // Only the trigger that picked it up puts it down.
        if (!grabbed) break;
      // falls through
      case "confirm":
        onReorder(order);
        draft = null;
        cue("drop");
        break;
      case "back":
        draft = null;
        break;
    }
  }
</script>

<main class="home">
  <Backdrop game={backdropGame} shaded={!exploring} />
  <!-- Moving a game: the art steps back and the row rises to the middle, so it is
       clear the games are being arranged, not chosen. -->
  <div class="veil" class:editing></div>

  <!-- On the home tile the row steps far down and only peeks out at the bottom. -->
  <section
    class="bottom"
    class:editing
    class:lowered
    class:exploring
    class:gone={roaming}
    class:paged
    bind:this={section}
    style:--lower="{ROW_LOWER_VH}vh"
    style:--edit-raise="{ROW_EDIT_RAISE_VH}vh"
    style:--gone="{ROW_GONE_VH}vh"
  >
    <div class="stack" style:--shift="{stackShift}px">
    <div class="block" class:gone={level > 0}>
    <div class="heading">
      {#key slots[position]}
        <h1 class="title" in:textRise>{title}</h1>
      {/key}
      {#if hints.length > 0}
        <Hints {hints} />
      {/if}
    </div>
    <div class="shelf">
      <!-- The focused tile stays anchored at the left edge and the row slides under
           it; a carried game keeps room on both sides (`shown`). -->
      <div class="track" class:rearranging={draft !== null} style:--position={shown} bind:this={track}>
        <Tile focused={slots[position] === SETTINGS} dimmed={editing} label="Settings">
          <span class="icon"><PlaceIcon place="settings" active={showing(SETTINGS)} /></span>
        </Tile>
        <Tile focused={slots[position] === STORE} dimmed={editing} label="Store">
          <span class="icon"><PlaceIcon place="store" active={showing(STORE)} /></span>
        </Tile>
        <Tile focused={slots[position] === LIBRARY} dimmed={editing} label="Library">
          <span class="icon"><PlaceIcon place="library" active={showing(LIBRARY)} /></span>
        </Tile>
        <Tile focused={slots[position] === HOME} dimmed={editing} label="Home">
          <span class="icon"><PlaceIcon place="home" active={showing(HOME)} /></span>
        </Tile>
        {#each shelf as game, i (game.id)}
          <!-- Moving a game slides its neighbour into the freed place. -->
          <div class="slot" class:carried={draft !== null && i + FIRST_GAME === position} animate:flip={glide}>
            <Cover
              {game}
              focused={i + FIRST_GAME === position}
              held={draft !== null && i + FIRST_GAME === position}
              pulsing={game.id === launchingId}
            />
          </div>
        {/each}
        <Tile focused={slots[position] === ADD} dimmed={editing} label="Add games">
          <span class="icon"><PlaceIcon place="add" active={showing(ADD)} /></span>
        </Tile>
      </div>
    </div>
    </div>

    <!-- The pinned shelves: under the row they peek out; the one chosen takes the row's place.
         Out of the flow, so the row stays where it stands. -->
    <div class="below">
    {#each pinned as pin, k (pin.id)}
      {@const current = level === k + 1}
      <div class="block pinned" class:gone={level > k + 1} class:dimmed={editing}>
        <div class="heading">
          <div class="names">
            <span class="shelf-name">{pin.name}</span>
            {#if current && shelfGame}
              {#key shelfGame.id}
                <h1 class="title" in:textRise>{shelfGame.title}</h1>
              {/key}
            {/if}
          </div>
        </div>
        <div class="shelf">
          <div class="track" style:--position={current ? Math.min(column, pin.games.length - 1) : 0}>
            {#each pin.games as game, i (game.id)}
              <div class="slot">
                <Cover {game} focused={current && i === Math.min(column, pin.games.length - 1)} pulsing={game.id === launchingId} />
              </div>
            {/each}
          </div>
        </div>
      </div>
    {/each}
    </div>
    </div>
  </section>

  <!-- Roaming the scene everything else has gone: only the way back stays, bottom right. -->
  {#if roaming}
    <div class="way-back" transition:fade={{ duration: duration.scene, easing: cubicOut }}>
      <Hints hints={[{ button: "back", label: "Back" }]} />
    </div>
  {/if}
</main>

<style>
  .home {
    position: fixed;
    inset: 0;
  }

  .bottom {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 5vh;
    transition:
      transform var(--motion-scene) var(--ease-scene),
      opacity var(--motion-scene) var(--ease-scene);
  }

  .bottom.lowered {
    transform: translateY(var(--lower));
  }

  /* Exploring: the row descends slowly, as if something were happening. */
  .bottom.exploring {
    transition-duration: var(--motion-descent);
    transition-timing-function: var(--ease-descent);
  }

  .bottom.gone {
    transform: translateY(calc(var(--lower) + var(--gone)));
    opacity: 0;
  }

  .bottom.paged {
    transform: translateY(calc(var(--lower) + 3vh));
    opacity: 0;
  }

  .bottom.editing {
    /* From the bottom of the screen to its vertical centre. */
    transform: translateY(calc(-1 * var(--edit-raise)));
  }

  .way-back {
    position: absolute;
    right: var(--edge);
    bottom: 5vh;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
  }

  .veil {
    position: absolute;
    inset: 0;
    background: #000;
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--motion-scene) var(--ease-scene);
  }

  .veil.editing {
    opacity: 0.6;
  }

  /* The row and the pinned shelves under it, one block each; the stack slides
     up so the chosen block stands in the row's place. */
  .stack {
    position: relative;
    transform: translateY(var(--shift));
    transition: transform var(--motion-scene) var(--ease-scene);
  }

  .below {
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
  }

  /* Blocks above the chosen one go up and fade away. */
  .block {
    transition: opacity var(--motion-scene) var(--ease-scene);
  }

  .block.gone {
    opacity: 0;
  }

  .block.dimmed {
    opacity: 0;
  }

  /* A pinned shelf's name, over the game's title while it is chosen. */
  .names {
    display: flex;
    flex-direction: column;
    gap: 0.6vh;
    min-width: 0;
  }

  .shelf-name {
    font-size: 2vh;
    font-weight: 600;
    color: var(--text-dim);
  }

  .heading {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 4vh;
    margin: 0 var(--edge) 1vh;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
  }

  .title {
    margin: 0;
    font-size: 3.4vh;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .shelf {
    --cover-height: 30vh;
    /* Room for the focused or held tile to grow without being clipped; the
       negative margin keeps the row where it was. */
    margin-top: -2vh;
    padding: 5.5vh var(--edge) 1vh;
    overflow: hidden;
  }

  .track {
    display: flex;
    gap: var(--gap);
    /* One step = one tile width (2:3 of its height) plus the gap. */
    transform: translateX(calc(var(--position) * -1 * (var(--cover-height) * 2 / 3 + var(--gap))));
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* While a game is carried, the row moves with it at the same gentle pace. */
  .rearranging {
    transition-duration: var(--motion-glide);
    transition-timing-function: var(--ease-glide);
  }

  .slot {
    display: flex;
    flex: none;
  }

  /* The carried game rides above the row: its neighbours pass underneath. */
  .carried {
    position: relative;
    z-index: 2;
  }

  /* Line icons for the tiles left of the games, all equally thin. */
  .icon {
    position: absolute;
    inset: 0;
    width: 34%;
    height: 100%;
    margin: auto;
  }
</style>
