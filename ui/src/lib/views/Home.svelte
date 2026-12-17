<script lang="ts">
  import { untrack } from "svelte";
  import { flip } from "svelte/animate";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import Backdrop from "../components/Backdrop.svelte";
  import Cover from "../components/Cover.svelte";
  import BoxTile from "../components/BoxTile.svelte";
  import Feed, { type FeedLevel } from "../components/Feed.svelte";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import PlaceIcon from "../components/PlaceIcon.svelte";
  import Tile from "../components/Tile.svelte";
  import { markSteered, onAction, takeSteering, type Action } from "../input";
  import type { FeedItem } from "../feed.svelte";
  import { prefetchBackdrop, prepareBackdrop } from "../images";
  import { duration, glide, textRise } from "../motion";
  import { settings } from "../settings.svelte";
  import { caseDepth, caseWidth, type Case, type ShelfTheme } from "../shelfThemes.svelte";
  import { stage } from "../stage.svelte";
  import { isPerfect } from "../stats";
  import type { Game, GameId } from "../types";

  interface Props {
    games: Game[];
    launchingId: string | null;
    /** What has focus: a game id, a tile id (settings, library, home, add), or null for
        the home tile, where avalon opens. Bindable so the parent can restore it when coming back. */
    focus?: string | null;
    /** The pinned shelf shown in the row; null for the row's own games. Bindable, for the same. */
    shelfId?: string | null;
    /** A game chosen (A): its page opens; with the games of its row, and the pinned shelf that is, if it is one. */
    onLaunch: (game: Game, row: Game[], shelf: PinnedShelf | null) => void;
    onLibrary: () => void;
    /** The + at the end: the Library, to put games on the row (null) or on that pinned shelf. */
    onAddGames: (shelf: string | null) => void;
    onSettings: () => void;
    /** Opens Steam's store, in Steam's Big Picture; on a game's page, if one is given. */
    onStore: (id?: GameId) => void;
    /** The cards of the feed under the row; none: there is no feed. */
    feed?: FeedItem[];
    /** What of the feed the player is in. */
    feedLevel?: FeedLevel;
    /** Its chosen card. */
    cardAt?: number;
    /** Every game you own, for the feed. */
    owned?: Map<GameId, Game>;
    /** A game of the feed: its page, or (`left`) the achievements left in it. */
    onFeedGame?: (game: Game, left: boolean) => void;
    /** To the whole wishlist. */
    onWishlist?: () => void;
    /** The options button on a game. */
    onOptions: (game: Game) => void;
    /** The chosen game's page is open: the row steps down out of sight, its cover stays on the page. */
    paged?: boolean;
    /** The page is closing: the row is back in place by the time the cover has flown to it. */
    returning?: boolean;
    /** The user rearranged the row's own games (`shelf` null) or a pinned shelf's; called with the new order. */
    onReorder: (games: Game[], shelf: string | null) => void;
    /** Shelves of the Library pinned under the row, in order, each with its games. */
    pinned?: PinnedShelf[];
    /** The options button on a game of a pinned shelf. */
    onShelfOptions?: (game: Game, shelf: string) => void;
  }

  interface PinnedShelf {
    id: string;
    name: string;
    games: Game[];
    /** How it looks; plain covers without one. */
    theme: ShelfTheme | null;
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
    shelfId = $bindable(null),
    onLaunch,
    onLibrary,
    onAddGames,
    onSettings,
    onStore,
    onOptions,
    paged = false,
    returning = false,
    onReorder,
    pinned = [],
    onShelfOptions,
    feed = [],
    feedLevel = $bindable("closed"),
    cardAt = $bindable(0),
    owned = new Map(),
    onFeedGame,
    onWishlist,
  }: Props = $props();

  // The pinned shelves: lanes of games right of the Home tile, one at a time.
  // The row itself stays put (Settings, Store, Library and Home never move up
  // or down): from a game, down brings the next shelf's games up into the
  // lane and the ones there go up and away; up brings back the one before.
  // The cursor keeps its column. Left from any lane's first game is the Home
  // tile; B on a pinned lane comes back to the row's own games. `level` 0 is
  // the row's own games (and what is left when the shown shelf goes), 1 the
  // first pinned shelf.
  const level = $derived(pinned.findIndex((pin) => pin.id === shelfId) + 1);
  /** Where the cursor was on the row's own games, for coming back with B. */
  let rowFocus: string | null = null;
  const pinnedShelf = $derived(pinned[level - 1] ?? null);

  // Moving a game (Options > Move) along the lane it is in: it is picked up,
  // left/right carry it, A puts it down, B puts it back. While it is held,
  // `draft` is the order on screen; it is only saved on A. Held by the right
  // trigger instead, letting go of it puts the game down too. A pinned shelf
  // is the Library's, so it is in the new order there too.
  let draft = $state.raw<Game[] | null>(null);
  let grabbed = false;
  const editing = $derived(draft !== null);
  // Up on the Home tile (or any tile left of it): the row steps down and the theme's scene can be
  // explored. The left stick moves, the right stick turns, the triggers zoom
  // (names show once zoomed in). While the row still peeks out, down or B
  // comes back; once anything is steered the row goes away completely, the
  // D-pad rests and only B comes back.
  let exploring = $state(false);
  let roaming = $state(false);

  // The feed lies under the row: on the Home tile the row stands higher and
  // the tops of its cards look in; down from there they take the row's place.
  // What is new in it waits until the player is out of it.
  // Coming back into it (from the wishlist's screen), it is there from the start.
  let cards = $state.raw<FeedItem[]>(untrack(() => feed));
  const reading = $derived(feedLevel !== "closed");
  $effect(() => {
    if (!reading) cards = feed;
  });
  const feedItem = $derived(reading ? (cards[cardAt] ?? null) : null);

  /** Milestones: into the scene, to the game itself. */
  function find(game: Game) {
    feedLevel = "closed";
    stage.find = game.id;
    exploring = true;
    cue("enter");
  }

  /** Options > Move: picks the game up, in the lane shown. */
  export function move(id: string) {
    focus = id;
    draft = [...lane];
    grabbed = false;
    view = follow(slots.indexOf(id), slots.indexOf(id));
    cue("pickup");
  }
  /** The games in the lane now: the row's own, or a pinned shelf's. */
  const lane = $derived(draft ?? pinnedShelf?.games ?? games);
  /** A lane's games as they are on screen: one being carried is among the shown lane's. */
  const inLane = (at: number, own: Game[]) => (at === level ? lane : own);

  // Browsing, the focused tile stays at the left edge and the row slides under
  // it. A carried game instead keeps two tiles of room on each side, so it is
  // clear where it is going: the row slides back to show them when it is
  // picked up, and only follows once the game reaches that room.
  const CARRY_ROOM = 2;
  let view = $state(0);

  /** The first tile shown while a game is carried at `at`, moving on from `from`. */
  function follow(at: number, from: number): number {
    const [tile, next] = track.children as HTMLCollectionOf<HTMLElement>;
    if (!next?.offsetLeft) return at;
    // By the widest of what stands there: the 2:3 tiles, or this shelf's boxes.
    const step = next.offsetLeft - tile.offsetLeft + Math.max(gameWidth - 2 / 3, 0) * tile.offsetHeight;
    const fit = Math.max(1, Math.floor((section.clientWidth - track.offsetLeft) / step));
    const room = Math.min(CARRY_ROOM, Math.floor((fit - 1) / 2));
    const first = Math.min(Math.max(from, at + room - (fit - 1)), at - room);
    return Math.max(0, Math.min(first, slots.length - fit));
  }

  // The row: library tile, home tile, then the games. Focus is kept by
  // identity, so it survives games being added, removed or moved.
  // Settings sits left of the library (addons are found in Settings).
  const LEADING = [SETTINGS, STORE, LIBRARY, HOME];
  const slots = $derived([...LEADING, ...lane.map((game) => game.id), ...(pinnedShelf && !settings.addCards ? [] : [ADD])]);
  const FIRST_GAME = LEADING.length;
  // Where focus was last, for when its game leaves the row (Remove from home,
  // hidden): focus moves on to the next game, or the one before at the end.
  let lastPosition = 0;
  const position = $derived.by(() => {
    const at = focus === null ? -1 : slots.indexOf(focus);
    if (at !== -1) return at;
    if (focus === null || lane.length === 0 || lastPosition < FIRST_GAME) return slots.indexOf(HOME);
    return Math.min(lastPosition, FIRST_GAME + lane.length - 1);
  });
  $effect(() => {
    lastPosition = position;
    if (focus !== null && focus !== slots[position]) focus = slots[position];
  });
  // A chosen tile shows what its place is for (its icon comes alive), unless games are being moved.
  const showing = (tile: string) => slots[position] === tile && !editing;

  // The tile the row is lined up on: the focused one, or while carrying the view.
  const shown = $derived(editing ? view : position);
  const focusedGame = $derived(lane[position - FIRST_GAME] ?? null);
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
  const title = $derived(
    focusedGame?.title ??
      (pinnedShelf && slots[position] === ADD ? `Add to ${pinnedShelf.name}` : tileTitles[slots[position]]),
  );
  const chosenGame = $derived(feedItem?.game ?? focusedGame);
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
  // The art of every game in the lane is fetched once up front (downloaded and cached if remote).
  $effect(() => lane.forEach(prefetchBackdrop));
  $effect(() => cards.forEach(({ game }) => prefetchBackdrop(game)));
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
    // One only wished for is none of the player's games.
    stage.game = feedItem?.own === false ? null : backdropGame;
    return () => (stage.game = null);
  });

  // A pinned shelf's theme: its scene comes behind the shelf as the art of its
  // first game does, stays for the + at its end, and goes with the cursor. The game's page is the game's
  // own: there its art shows whole.
  const theme = $derived(pinnedShelf?.theme ?? null);
  /** The width of what a game stands in here, as a share of a plain cover's height. */
  const gameWidth = $derived(theme?.case ? caseWidth(theme.case) : 2 / 3);
  // Compact (a setting): the boxes of a shelf stand side by side, spines out, and
  // the chosen one turns to you, the ones after it making room. The cursor goes
  // along the shelf, and the shelf only slides to keep it near the middle. All
  // lengths in vh, as transforms: a step moves one box aside, nothing else.
  const SPINE_GAP = 0.2;
  /** Room before the box that faces you; turned, it leaves as much after itself. */
  const FACING_ROOM = 1.6;
  const shelved = (box: Case | null | undefined): box is Case => settings.compactShelves && !!box;
  const spineStep = (box: Case) => caseDepth(box) * COVER_HEIGHT * 100 + SPINE_GAP;
  /** How far the boxes after the chosen one stand aside. */
  const opening = (box: Case) => (caseWidth(box) - caseDepth(box)) * COVER_HEIGHT * 100 + FACING_ROOM;
  /** How many spines there is room for beside the box that faces you, and how many have slid off to the left. */
  function shelfView(box: Case, count: number): { fit: number; first: number } {
    const fit = Math.max(1, Math.floor(((screenWidth * 0.9) / screenHeight * 100 - opening(box)) / spineStep(box)));
    const column = Math.max(position - FIRST_GAME, 0);
    return { fit, first: Math.max(0, Math.min(column - Math.floor(fit / 2), count - fit)) };
  }
  // One step = one tile width (2:3 of its height) plus the gap; among the games,
  // the width of what the shown shelf's games stand in. Written as a transform,
  // not as variables the CSS adds up: a variable changing here would have every
  // game in the row worked out again on every step.
  const trackPlace = $derived.by(() => {
    if (position >= FIRST_GAME && shelved(theme?.case)) {
      const slid = shelfView(theme.case, slots.length - FIRST_GAME).first * spineStep(theme.case);
      return `translateX(calc(${(-FIRST_GAME * 2) / 3} * var(--cover-height) - ${FIRST_GAME} * var(--gap) - ${slid}vh))`;
    }
    const games = Math.max(shown - FIRST_GAME, 0);
    const covers = (Math.min(shown, FIRST_GAME) * 2) / 3 + games * gameWidth;
    return `translateX(calc(${-covers} * var(--cover-height) - ${shown} * var(--gap)))`;
  });
  /** The shelf whose scene is behind: the shown one, but for the moment after a step to another. */
  let sceneShelf = $state<string | null>(null);
  let sceneTheme = $state.raw<ShelfTheme | null>(null);
  $effect(() => {
    const next = amongGames && !exploring ? theme : null;
    const shelf = next && pinnedShelf ? pinnedShelf.id : null;
    const timer = setTimeout(() => {
      sceneTheme = next;
      sceneShelf = shelf;
    }, BACKDROP_DELAY_MS);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    stage.scene = sceneTheme?.scene ?? null;
    return () => (stage.scene = null);
  });
  // What the scene can show of its own shelf, never of the one the cursor has since gone to: each game's hours,
  // the perfect ones, the chosen one.
  const sceneGames = $derived.by(() => {
    const shelf = pinned.find((pin) => pin.id === sceneShelf);
    if (!shelf) return null;
    const own = shelf.id === pinnedShelf?.id ? lane : shelf.games;
    return own.map((game) => ({ hours: (game.playtime ?? 0) / 60, perfect: isPerfect(game) }));
  });
  $effect(() => {
    if (!sceneTheme?.scene || !sceneGames) return;
    const here = sceneShelf === pinnedShelf?.id && focusedGame;
    stage.sceneGames = { scene: sceneTheme.scene, games: sceneGames, chosen: here ? position - FIRST_GAME : -1 };
  });
  const artShows = $derived(paged || !sceneTheme?.scene ? 1 : sceneTheme.art);
  let artCovers = $state(false);
  $effect(() => {
    stage.artShows = artCovers && artShows === 1;
    return () => (stage.artShows = false);
  });

  // Boxes are several pictures each, so only those on screen (and a few to
  // come) are drawn, on the shelf shown and the ones next to it.
  let screenWidth = $state(window.innerWidth);
  let screenHeight = $state(window.innerHeight);
  const COVER_HEIGHT = 0.3;
  function boxDrawn(at: number, i: number, box: Case, count: number): boolean {
    if (Math.abs(at - level) > 1) return false;
    if (shelved(box)) {
      const { fit, first } = shelfView(box, count);
      return i >= first - 4 && i <= first + fit + 4;
    }
    const width = caseWidth(box);
    const column = Math.max(shown - FIRST_GAME, 0);
    const fit = Math.ceil(screenWidth / (screenHeight * COVER_HEIGHT * width));
    return i >= column - 2 && i <= column + fit + 1;
  }

  /** Its front is drawn: it may be the next to turn. */
  const FACED_NEAR = 3;
  const boxFaced = (box: Case, i: number) => !shelved(box) || Math.abs(i - Math.max(position - FIRST_GAME, 0)) <= FACED_NEAR;

  // Where the row will rest (its moves are still under way), told to the theme
  // so its lights spread over all the free room. Layout offsets ignore
  // transforms; the row's own shifts are added from the same state that drives them.
  const ROW_EDIT_RAISE_VH = 25;
  // On the Home tile and those left of it the row is smaller, and low: a third
  // of the screen with what lies under it, the rest is the theme's. Among the
  // games it comes nearer, as they are what matters then. Exploring (up from
  // Home) steps it down further, so only its top peeks out.
  const ROW_SMALL = 0.7;
  const ROW_EXPLORE_LOWER_VH = 15;
  const ROW_GAMES_LOWER_VH = 4;
  /** Over the feed: the room its cards' tops take. */
  const ROW_FEED_RAISE_VH = 2;
  const ROW_LOWER_VH = $derived(exploring ? ROW_EXPLORE_LOWER_VH : ROW_GAMES_LOWER_VH);
  /** The cursor is among the games: only then are the pinned shelves after the shown one there, waiting under the screen. */
  const amongGames = $derived(position >= FIRST_GAME);
  const small = $derived(!editing && !amongGames);
  const lowered = $derived(!editing && (exploring || slots[position] !== HOME));
  const overFeed = $derived(!editing && !lowered && cards.length > 0);
  // Roaming the scene: the row leaves the screen, and the scene has all of it.
  const ROW_GONE_VH = 30;
  let section: HTMLElement;
  let track: HTMLElement;

  $effect(() => {
    const at = shown;
    const scale = small ? ROW_SMALL : 1;
    const lift = editing ? ROW_EDIT_RAISE_VH : lowered ? -ROW_LOWER_VH : overFeed ? ROW_FEED_RAISE_VH : 0;
    void roaming;
    void exploring;
    void slots.length;
    const publish = () => {
      const tiles = track.children as HTMLCollectionOf<HTMLElement>;
      const last = tiles[tiles.length - 1];
      if (!last) return;
      const step = tiles.length > 1 ? tiles[1].offsetLeft - tiles[0].offsetLeft : 0;
      stage.shelf = {
        top: roaming ? window.innerHeight : section.offsetTop + section.offsetHeight * (1 - scale) - (lift * window.innerHeight) / 100,
        // Into exploring (and away) the row descends slowly; back it comes at the usual pace.
        motion: exploring ? "descent" : "scene",
        right: tiles[0].offsetLeft + (last.offsetLeft + last.offsetWidth - at * step - tiles[0].offsetLeft) * scale,
      };
    };
    publish();
    window.addEventListener("resize", publish);
    return () => window.removeEventListener("resize", publish);
  });
  $effect(() => () => (stage.shelf = null));
  $effect(() => {
    stage.focus = slots[position] ?? null;
    return () => (stage.focus = null);
  });
  $effect(() => {
    stage.exploring = exploring;
    return () => (stage.exploring = false);
  });

  // In the feed the buttons are the feed's.
  $effect(() => {
    if (!reading) return onAction(handle);
  });
  $effect(() => {
    if (!exploring) return;
    const release = takeSteering("scene", () => (roaming = true));
    // Looking for a game, the scene is all there is from the start.
    if (untrack(() => stage.find) !== null) markSteered();
    return () => {
      release();
      roaming = false;
      stage.find = null;
    };
  });

  function handle(action: Action) {
    if (draft) carry(action, draft);
    else if (exploring) explore(action);
    else browse(action);
  }

  /** To the lane `to` (0 the row's own games), keeping the column. */
  function toLane(to: number) {
    const column = position - FIRST_GAME;
    if (level === 0) rowFocus = focus;
    const next = pinned[to - 1];
    const there = next?.games ?? games;
    shelfId = next?.id ?? null;
    focus = there[Math.min(column, there.length - 1)]?.id ?? HOME;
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
        else if (level > 0) toLane(level - 1);
        else cue("bump");
        break;
      case "down":
        // From the Home tile into the feed; from a game (or the + after them)
        // the next pinned shelf comes into the lane.
        if (overFeed) {
          cardAt = 0;
          feedLevel = "cards";
          break;
        }
        if (position < FIRST_GAME || level >= pinned.length) return cue("bump");
        toLane(level + 1);
        break;
      case "back":
        // On a pinned shelf: back to the row's own games, where the cursor was.
        if (level === 0) return cue(null);
        shelfId = null;
        focus = rowFocus ?? games[0]?.id ?? HOME;
        cue("move");
        break;
      case "options":
        if (!focusedGame) break;
        if (pinnedShelf) onShelfOptions?.(focusedGame, pinnedShelf.id);
        else onOptions(focusedGame);
        break;
      case "grab":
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
        if (focusedGame) onLaunch(focusedGame, lane, pinnedShelf);
        else if (slot === LIBRARY) onLibrary();
        else if (slot === ADD) onAddGames(pinnedShelf?.id ?? null);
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
        onReorder(order, pinnedShelf?.id ?? null);
        draft = null;
        cue("drop");
        break;
      case "back":
        draft = null;
        break;
    }
  }
</script>

<svelte:window
  bind:innerWidth={screenWidth}
  bind:innerHeight={screenHeight}
/>

<main class="home">
  <div class="backdrop" style:opacity={artShows}>
    <!-- Art that would not be seen over the scene is not drawn at all. -->
    <Backdrop game={artShows > 0 ? backdropGame : null} shaded={!exploring} oncover={(covers) => (artCovers = covers)} />
  </div>
  <!-- Moving a game: the art steps back and the row rises to the middle, so it is
       clear the games are being arranged, not chosen. -->
  <div class="veil" class:editing></div>

  <!-- On the home tile the row steps far down and only peeks out at the bottom. -->
  <section
    class="bottom"
    class:small
    class:editing
    class:lowered
    class:exploring
    class:gone={roaming}
    class:over-feed={overFeed}
    class:reading
    class:paged={paged && !reading}
    class:returning
    bind:this={section}
    style:--small={ROW_SMALL}
    style:--lower="{ROW_LOWER_VH}vh"
    style:--edit-raise="{ROW_EDIT_RAISE_VH}vh"
    style:--gone="{ROW_GONE_VH}vh"
    style:--feed-raise="{ROW_FEED_RAISE_VH}vh"
  >
    <div class="block">
    <div class="heading">
      {#key slots[position]}
        <h1 class="title" in:textRise>{title}</h1>
      {/key}
      {#if hints.length > 0}
        <div class="hints"><Hints {hints} /></div>
      {:else if sceneTheme?.mark}
        {#key sceneTheme.id}
          <img class="mark" src={sceneTheme.mark} alt={sceneTheme.name} in:fade={{ duration: duration.scene }} />
        {/key}
      {/if}
    </div>
    <div class="shelf">
      <!-- The focused tile stays anchored at the left edge and the row slides under
           it; a carried game keeps room on both sides (`shown`). -->
      <div class="track" class:rearranging={draft !== null} 
        style:transform={trackPlace}
        bind:this={track}
      >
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
        <!-- The lanes: the row's own games (and +), then each pinned shelf's,
             stacked; the one shown stands in the row, those before it have
             gone up and away, the next wait below. On Home and the tiles left of
             it, where the row stands higher, those are not shown: that room is not theirs. -->
        <div class="lanes" style:transform="translateY(calc({-level} * var(--lane)))">
          <div class="lane" class:above={level > 0}>
            {#each inLane(0, games) as game, i (game.id)}
              {@const focused = level === 0 && i + FIRST_GAME === position}
              <!-- Moving a game slides its neighbour into the freed place. -->
              <div class="slot" class:carried={editing && focused} animate:flip={glide}>
                <Cover
                  {game}
                  {focused}
                  held={editing && focused}
                  pulsing={game.id === launchingId}
                />
              </div>
            {/each}
            <Tile focused={level === 0 && slots[position] === ADD} dimmed={editing} label="Add games">
              <span class="icon"><PlaceIcon place="add" active={showing(ADD)} /></span>
            </Tile>
          </div>
          {#each pinned as pin, k (pin.id)}
            {@const box = pin.theme?.case}
            {@const compact = shelved(box)}
            {@const shownLane = level === k + 1}
            {@const count = pin.games.length + (settings.addCards ? 1 : 0)}
            <!-- How far a box stands aside for the one before it that faces you. -->
            {@const aside = (i: number) => (!box || !compact || !shownLane || !amongGames ? 0 : i > position - FIRST_GAME ? opening(box) : i === position - FIRST_GAME && i > 0 ? FACING_ROOM : 0)}
            <div class="lane pinned" class:compact style:--spine-gap="{SPINE_GAP}vh" class:above={level > k + 1} class:dimmed={level !== k + 1 && (editing || !amongGames)} style:--at={k + 1}>
              {#each inLane(k + 1, pin.games) as game, i (game.id)}
                {@const focused = level === k + 1 && i + FIRST_GAME === position}
                <div
                  class="slot"
                  class:boxed={box}
                  class:carried={editing && focused}
                  style:--box-width={box && (compact ? caseDepth(box) : caseWidth(box))}
                  animate:flip={glide}
                >
                  {#if !box}
                    <Cover {game} {focused} held={editing && focused} pulsing={game.id === launchingId} />
                  {:else if boxDrawn(k + 1, i, box, count)}
                    <div class="stand" style:transform="translateX({aside(i)}vh)">
                      <BoxTile {game} {box} {focused} shelved={compact} faced={boxFaced(box, i)} held={editing && focused} pulsing={game.id === launchingId} />
                    </div>
                  {/if}
                </div>
              {/each}
              <!-- The + of this shelf, in what its games stand in. -->
              {#if settings.addCards}
                {@const focused = level === k + 1 && slots[position] === ADD}
                {#if !box}
                  <Tile {focused} dimmed={editing} label="Add to {pin.name}">
                    <span class="icon"><PlaceIcon place="add" active={focused} /></span>
                  </Tile>
                {:else}
                  <div class="slot boxed" style:--box-width={compact ? caseDepth(box) : caseWidth(box)}>
                    {#if boxDrawn(k + 1, pin.games.length, box, count)}
                      <div class="stand" style:transform="translateX({aside(pin.games.length)}vh)">
                        <BoxTile game={null} {box} {focused} shelved={compact} label="Add to {pin.name}" />
                      </div>
                    {/if}
                  </div>
                {/if}
              {/if}
            </div>
          {/each}
        </div>
      </div>
    </div>
    </div>

  </section>

  {#if cards.length > 0}
    <Feed
      items={cards}
      games={owned}
      peeking={overFeed}
      {paged}
      bind:level={feedLevel}
      bind:at={cardAt}
      {onStore}
      onGame={(game) => onFeedGame?.(game, false)}
      onLeft={(game) => onFeedGame?.(game, true)}
      onFind={find}
      onWishlist={() => onWishlist?.()}
    />
  {/if}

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

  .backdrop {
    position: absolute;
    inset: 0;
    transition: opacity var(--motion-scene) var(--ease-scene);
  }

  .bottom {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 5vh;
    /* Grows from the foot of its first tile, so that one keeps its place. */
    transform-origin: var(--edge) 100%;
    transform: translateY(0) scale(1);
    transition:
      transform var(--motion-scene) var(--ease-scene),
      opacity var(--motion-scene) var(--ease-scene);
  }

  .bottom.small {
    transform: translateY(0) scale(var(--small));
  }

  .bottom.lowered {
    transform: translateY(var(--lower)) scale(1);
  }

  .bottom.small.lowered {
    transform: translateY(var(--lower)) scale(var(--small));
  }

  /* On the Home tile, with the tops of the feed's cards under it. */
  .bottom.over-feed {
    transform: translateY(calc(-1 * var(--feed-raise))) scale(var(--small));
  }

  /* Down in the feed: the cards come up in its place, and it goes on up, out of their way. */
  .bottom.reading {
    transform: translateY(calc(-1 * var(--feed-raise) - 22vh)) scale(var(--small));
    opacity: 0;
    transition-duration: var(--motion-scene), var(--motion-element);
  }

  /* Exploring: the row descends slowly, as if something were happening. */
  .bottom.exploring {
    transition-duration: var(--motion-descent);
    transition-timing-function: var(--ease-descent);
  }

  .bottom.gone,
  .bottom.small.gone {
    transform: translateY(calc(var(--lower) + var(--gone))) scale(var(--small));
    opacity: 0;
  }

  /* A game's page opens: the other covers make way for it. */
  .bottom.paged {
    transform: translateY(calc(var(--lower) + 3vh)) scale(1);
    opacity: 0;
    transition-duration: var(--motion-element);
    transition-timing-function: var(--ease-leave);
  }

  .bottom.returning {
    transition-duration: calc(var(--motion-page) * 0.8);
    transition-timing-function: var(--ease-page);
  }

  .bottom.editing {
    /* From the bottom of the screen to its vertical centre. */
    transform: translateY(calc(-1 * var(--edit-raise))) scale(1);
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

  /* The lanes of games right of the Home tile: the shown one in the row,
     the others stacked under it, all sliding up a lane at a time. */
  .lanes {
    position: relative;
    display: flex;
    --lane: calc(var(--cover-height) + 4vh);
    transition: transform var(--motion-scene) var(--ease-scene);
  }

  .lane {
    display: flex;
    gap: var(--gap);
    transition: opacity var(--motion-scene) var(--ease-scene);
  }

  .lane.pinned {
    position: absolute;
    top: calc(var(--at) * var(--lane));
    left: 0;
  }

  /* Lanes passed by go up and fade away; while moving a game, or off the games, the others hide. */
  .lane.above,
  .lane.dimmed {
    opacity: 0;
    /* Gone before it reaches the title above the row. */
    transition-duration: var(--motion-element);
  }

  .heading {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 4vh;
    margin: 0 var(--edge) 1vh;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
  }

  /* Where the row is smaller its buttons are not: as large as everywhere, at the screen's edge. */
  .small .heading {
    width: calc((100vw - 2 * var(--edge)) / var(--small));
  }

  .small .hints {
    transform: scale(calc(1 / var(--small)));
    transform-origin: 100% 100%;
  }

  .title {
    min-width: 0;
    margin: 0;
    font-size: 3.4vh;
    font-weight: 600;
    white-space: nowrap;
    /* Room for the shadow: cut at the letters, it ends in a hard box. */
    overflow: clip;
    overflow-clip-margin: 3vh;
    text-overflow: ellipsis;
  }

  .shelf {
    --cover-height: 30vh;
    /* Room for the focused or held tile to grow without being clipped; the
       negative margin keeps the row where it was. */
    margin: -2vh -60vw 0 calc(-1 * var(--edge));
    padding: 5.5vh 0 1vh calc(2 * var(--edge));
    /* Sideways the row is cut, out past the screen's edges (it may stand there
       smaller, and reach them all the same); up and down the lanes can pass
       (going away above, coming in from below). */
    overflow-x: clip;
  }

  .track {
    display: flex;
    gap: var(--gap);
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

  /* Boxes stand on the shelf, whatever their height. */
  .boxed {
    align-items: flex-end;
    width: calc(var(--cover-height) * var(--box-width));
    height: var(--cover-height);
  }

  .lane.compact {
    gap: var(--spine-gap);
  }

  /* Moves aside for the box that faces you. */
  .stand {
    display: flex;
    flex: none;
    transition: transform var(--motion-glide) var(--ease-glide);
  }

  /* The shelf's theme names it, across from the game's title. */
  .mark {
    height: 3.6vh;
    align-self: center;
    filter: drop-shadow(0 0.2vh 0.8vh rgb(0 0 0 / 0.5));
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
