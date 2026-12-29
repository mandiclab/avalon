<script lang="ts">
  import { untrack } from "svelte";
  import { flip } from "svelte/animate";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import Backdrop from "../components/Backdrop.svelte";
  import Cover from "../components/Cover.svelte";
  import BoxTile from "../components/BoxTile.svelte";
  import Cube from "../components/Cube.svelte";
  import Feed, { type FeedLevel } from "../components/Feed.svelte";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import PlaceIcon from "../components/PlaceIcon.svelte";
  import Tile from "../components/Tile.svelte";
  import { blockWidth, cubeWidth, GAP, homeCubes, SIDE, step, type CubeStep } from "../cubes";
  import { standing, takeFloor, type Floor } from "../cursors.svelte";
  import { pinnedCubes, type Pin } from "../pins.svelte";
  import { isDirection, markSteered, onAction, takeSteering, touchSteer, type Action } from "../input";
  import type { SeriesCard } from "../media/feedCard";
  import type { FeedItem } from "../feed.svelte";
  import { Hurry } from "../hurry.svelte";
  import { prefetchBackdrop, prepareBackdrop } from "../images";
  import { LANE_VH, slideLanes, type Lanes } from "../lanes";
  import { say } from "../lang";
  import { duration, glide, textRise } from "../motion";
  import { Led, Steps, takeSpots } from "../pointer.svelte";
  import { settings } from "../settings.svelte";
  import { columnAt, COVER_VH, FACING_ROOM, firstSeen, frontWidth, lengthOf, opening, shelfRow, SPINE_GAP, type ShelfRow } from "../shelfRow";
  import { boxWidth, CASES, type Case, type ShelfTheme } from "../shelfThemes.svelte";
  import { stage } from "../stage.svelte";
  import { isPerfect } from "../stats";
  import type { Game, GameId } from "../types";

  interface Props {
    games: Game[];
    launchingId: string | null;
    /** What has focus: a game id, a cube or a tile (`homeCubes`, `HOME`, `ADD`), or null for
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
    onBrowser: () => void;
    onMedia: () => void;
    onTrophies: () => void;
    /** Something pinned: it is opened, or what can be done with it is asked for. */
    onPin: (pin: Pin) => void;
    onPinOptions: (pin: Pin) => void;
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
    /** The feed's series: its next episode, or its page. */
    onFeedSeries?: (card: SeriesCard) => void;
    /** To the whole wishlist, from the feed's last card or with X on the Store cube. */
    onWishlist?: () => void;
    /** LB or RB: they are the pinned player's here. */
    onBumper?: (part: "previous" | "next") => void;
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
    /** What a game of it stands in: its own box, or the theme's; null: a plain cover. */
    boxOf: (game: Game) => Case | null;
  }

  const LIBRARY = "library";
  const HOME = "home";
  const ADD = "add";
  const SETTINGS = "settings";
  const STORE = "store";
  const BROWSER = "browser";
  const MEDIA = "media";
  const TROPHIES = "trophies";

  let {
    games,
    launchingId,
    focus = $bindable(null),
    shelfId = $bindable(null),
    onLaunch,
    onLibrary,
    onAddGames,
    onSettings,
    onBrowser,
    onMedia,
    onTrophies,
    onPin,
    onPinOptions,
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
    onFeedSeries,
    onWishlist,
    onBumper,
  }: Props = $props();

  // The pinned shelves: lanes of games right of the Home tile, one at a time.
  // The row itself stays put (the cubes and Home never move up or down): from a
  // game, down brings the next shelf's games up into the lane and the ones there
  // go up and away; up brings back the one before. The cursor keeps its column,
  // also past a shelf that is shorter. Left from any lane's first game is the
  // Home tile, and so is B from any of its games. `level` 0 is the row's own
  // games (and what is left when the shown shelf goes), 1 the first pinned shelf.
  const level = $derived(pinned.findIndex((pin) => pin.id === shelfId) + 1);
  const pinnedShelf = $derived(pinned[level - 1] ?? null);
  /** The column the cursor goes up and down in, for as long as it does nothing else (`focus`: where that left it). */
  let kept = $state.raw<{ focus: string | null; column: number } | null>(null);
  // Gone through one after another (the button held), the lanes pass by like a
  // list: their boxes keep their spines out, and the chosen one of the lane it
  // ends at turns once it is there. The lanes on the way are drawn until then.
  const hurry = new Hurry();
  let passing = $state.raw<[number, number]>(untrack(() => [level, level]));
  let passed = 0;
  let stack: HTMLElement;
  let lanes: Lanes | undefined;
  $effect(() => {
    void pinned.length;
    const [to, quickly] = [level, untrack(() => hurry.on)];
    lanes ??= slideLanes(stack, (at) => stack.querySelector<HTMLElement>(`[data-lane="${at}"]`), to);
    lanes.to(to, quickly);
  });
  $effect(() => () => {
    lanes?.stop();
    hurry.stop();
    clearTimeout(passed);
  });
  /** A step from one lane to another is made. */
  function leaveLane() {
    hurry.step();
    passing = [Math.min(passing[0], level), Math.max(passing[1], level)];
    clearTimeout(passed);
    passed = window.setTimeout(() => (passing = [level, level]), duration.scene);
  }

  // Moving a game (Options > Move) along the lane it is in: it is picked up,
  // left/right carry it, A puts it down, B puts it back. While it is held,
  // `draft` is the order on screen; it is only saved on A. Held by the right
  // trigger instead, letting go of it puts the game down too. A pinned shelf
  // is the Library's, so it is in the new order there too.
  let draft = $state.raw<Game[] | null>(null);
  let grabbed = false;
  const editing = $derived(draft !== null);
  // Up on the Home tile (or the upper cubes left of it): the row steps down and the theme's scene can be
  // explored. The left stick moves, the right stick turns, the triggers zoom
  // (names show once zoomed in). While the row still peeks out, down or B
  // comes back; once anything is steered the row goes away completely, the
  // D-pad rests and only B comes back.
  let exploring = $state(false);
  let roaming = $state(false);

  // The feed lies under the row: on the Home tile and the cubes the row stands a little higher and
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
  const inLane = (at: number, own: Game[]) => (draft && at === level ? draft : own);

  // Browsing, the focused tile stays at the left edge and the row slides under
  // it. A carried game instead keeps two tiles of room on each side, so it is
  // clear where it is going: the row slides back to show them when it is
  // picked up, and only follows once the game reaches that room.
  const CARRY_ROOM = 2;
  let view = $state(0);

  /** The first tile shown while a game is carried at `at`, moving on from `from`: Home at the furthest. */
  function follow(at: number, from: number): number {
    // By the widest of what stands there: the 2:3 tiles, or this shelf's boxes.
    const step = ((Math.max(...row.boxes.map(frontWidth), HOME_WIDTH) + GAP) * screenHeight) / 100;
    const fit = Math.max(1, Math.floor((section.clientWidth - track.offsetLeft) / step));
    const room = Math.min(CARRY_ROOM, Math.floor((fit - 1) / 2));
    const first = Math.min(Math.max(from, at + room - (fit - 1)), at - room);
    return Math.max(HOME_AT, Math.min(first, slots.length - fit));
  }

  // The row: the block of cubes (lib/cubes.ts), the Home tile, then the games.
  // Focus is kept by identity, so it survives games being added, removed or moved.
  // All of it stands still while the cursor is on the cubes or on Home: both are whole on the screen.
  const cubes = $derived(homeCubes(settings.trophiesOnHome, pinnedCubes()));
  const HOME_AT = $derived(cubes.length);
  /** The width of the Home tile (vh). */
  const HOME_WIDTH = (COVER_VH * 2) / 3;
  /** How far into the row (vh) what stands at `at` begins, up to the first game. */
  const lead = (at: number) => (at < HOME_AT ? 0 : blockWidth(cubes) + GAP + (at === HOME_AT ? 0 : HOME_WIDTH + GAP));
  /** How far the row has slid with `at` as the first shown: only a carried game takes all the room beside Home. */
  const anchor = (at: number) => (at === HOME_AT && !editing ? 0 : lead(at));
  const slots = $derived([...cubes.map(({ id }) => id), HOME, ...lane.map((game) => game.id), ...(pinnedShelf && !settings.addCards ? [] : [ADD])]);
  const FIRST_GAME = $derived(HOME_AT + 1);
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
  // A chosen cube or tile shows what its place is for (its icon comes alive), unless games are being moved.
  const showing = (tile: string) => slots[position] === tile && !editing;

  // The tile the row is lined up on: the focused one, or while carrying the view.
  const shown = $derived(editing ? view : position);
  const focusedGame = $derived(lane[position - FIRST_GAME] ?? null);
  // A step that goes nowhere (the end of the row) knocks instead of ticking.
  const focusAt = (next: number) => {
    if (next === position) cue("bump");
    focus = slots[next];
  };

  const tileTitles: Record<string, string> = $derived({
    [HOME]: say.places.home,
    [ADD]: say.places.addGames,
    ...Object.fromEntries(cubes.map(({ id, name }) => [id, name])),
  });
  const title = $derived(
    focusedGame?.title ??
      (pinnedShelf && slots[position] === ADD ? say.shelves.addTo(pinnedShelf.name) : tileTitles[slots[position]]),
  );
  const chosenGame = $derived(feedItem?.game ?? focusedGame);
  const hints: Hint[] = $derived(
    draft
      ? [
          { button: "move", label: say.common.move },
          { button: "confirm", label: say.common.place },
          { button: "back", label: say.common.cancel },
        ]
      : exploring
        ? [
            { button: "stick", label: say.common.move },
            { button: "turn", label: say.home.rotate },
            { button: "zoom", label: say.common.zoom },
            { button: "back", label: say.common.back },
          ]
        : [],
  );
  /** What X does on the chosen cube, said under its name. */
  const second: Hint | null = $derived.by(() => {
    const label = { [STORE]: say.places.wishlist, [LIBRARY]: say.places.trophies }[slots[position]];
    return label && hints.length === 0 ? { button: "pause", label } : null;
  });

  // The background follows focus after a short pause, so scrolling fast
  // through the shelf does not load and animate every hero along the way.
  const BACKDROP_DELAY_MS = 180;
  // Decoding starts sooner, as soon as focus rests for a moment, so the art is
  // ready by the time the swap begins; held keys (faster than this) skip it.
  const PREPARE_DELAY_MS = 60;
  // Behind the feed's cards the scene stays (out of focus): each has art of its
  // own. A card's game has the screen only once its page is open.
  let rested = $state.raw<{ game: Game | null; card: boolean }>({ game: null, card: false });
  const backdropGame = $derived(rested.card && !paged ? null : rested.game);
  // The art of every game in the lane is fetched once up front (downloaded and cached if remote).
  $effect(() => lane.forEach(prefetchBackdrop));
  $effect(() => cards.forEach(({ game }) => prefetchBackdrop(game)));
  $effect(() => {
    // While exploring the scene the theme shows, not the game's art.
    const game = exploring ? null : chosenGame;
    const card = feedItem !== null;
    const prepare = setTimeout(() => game && !card && prepareBackdrop(game), PREPARE_DELAY_MS);
    const timer = setTimeout(() => (rested = { game, card }), BACKDROP_DELAY_MS);
    return () => {
      clearTimeout(prepare);
      clearTimeout(timer);
    };
  });

  // Nor does its music play as the feed is gone through. The controllers' light
  // goes with the card, but one only wished for is none of the player's games.
  $effect(() => {
    stage.game = backdropGame;
    stage.card = rested.card && feedItem?.own !== false ? rested.game : null;
    return () => (stage.game = stage.card = null);
  });

  // A pinned shelf's theme: its scene comes behind the shelf as the art of its
  // first game does, stays for the + at its end, and goes with the cursor. The game's page is the game's
  // own: there its art shows whole.
  const theme = $derived(pinnedShelf?.theme ?? null);
  let screenWidth = $state(window.innerWidth);
  let screenHeight = $state(window.innerHeight);
  /** The room for the row between the edges of the screen (vh). */
  const roomAcross = $derived(((screenWidth * 0.9) / screenHeight) * 100);

  // What every lane's games stand in, and the + after them, and where. A +
  // among boxes is an empty one: the theme's, or avalon's own where each game has its own.
  // Compact (a setting): the boxes of a shelf stand side by side, spines out, and
  // the chosen one turns to you, the ones after it making room. The cursor goes
  // along the shelf, and the shelf only slides to keep it near the middle. All
  // lengths in vh, as transforms: a step moves one box aside, nothing else.
  const rows = $derived([
    shelfRow([...inLane(0, games), null].map(() => null), false),
    ...pinned.map((pin, k) => {
      const boxes = inLane(k + 1, pin.games).map(pin.boxOf);
      const empty = pin.theme?.case ?? (boxes.every((box) => box !== null) ? CASES.case : null);
      return shelfRow(settings.addCards ? [...boxes, empty] : boxes, settings.compactShelves);
    }),
  ]);
  /** The shown lane's. */
  const row = $derived(rows[level] ?? rows[0]);
  /** Which of a compact shelf's is the first at the left, with the cursor at `at`. */
  const firstShown = (row: ShelfRow, at = position) =>
    firstSeen(row, at - FIRST_GAME, roomAcross, 1 + facing.filter((column) => column !== at - FIRST_GAME).length);
  // The cubes are one step however many, and Home one; among the games it is
  // the width of what the shown shelf's games stand in, plus the gap. Written as a transform,
  // not as variables the CSS adds up: a variable changing here would have every
  // game in the row worked out again on every step.
  const placeAcross = (by: number) => `translateX(${-by.toFixed(3)}vh)`;
  /** How far to the left the row has slid (vh). */
  function chosenAcross(row: ShelfRow, at: number, shown: number): number {
    if (at >= FIRST_GAME && row.compact) return lead(FIRST_GAME) + row.starts[firstShown(row, at)];
    return anchor(shown) + (row.starts[Math.max(shown - FIRST_GAME, 0)] ?? 0);
  }
  /** How far two fingers take the row: until its last one is at the right edge, with `open` of its boxes facing someone. */
  const mostAcross = (row: ShelfRow, open: number[]) => lead(FIRST_GAME) + lengthOf(row, open) - roomAcross;
  /** The row while fingers lead it (vh). */
  const led = new Led(
    () => chosenAcross(row, position, shown),
    () => mostAcross(row, open),
  );
  const isLed = $derived(led.at !== null);
  /** By it, how many of its games have gone out to the left; null: it follows what is chosen. */
  const ledPast = $derived(led.at === null ? null : columnAt(row, led.now - lead(FIRST_GAME)));
  /** The row has left the cubes: only an edge of them looks in. */
  const cubesAside = $derived(led.at === null ? position > HOME_AT : led.now > SIDE);
  /** Where the shown lane is, and the cubes and Home with it. */
  const across = $derived(placeAcross(led.now));
  /** Any other lane is already where it will be once the cursor steps to it: it only ever goes straight up or down. */
  function acrossOf(at: number, own: Game[]): string {
    if (at === level) return across;
    if (led.at !== null) return placeAcross(Math.max(Math.min(led.now, mostAcross(rows[at], [])), 0));
    const column = kept?.focus === focus ? kept.column : Math.max(position - FIRST_GAME, 0);
    const there = FIRST_GAME + Math.max(Math.min(column, own.length - 1), 0);
    return placeAcross(chosenAcross(rows[at], there, there));
  }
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

  // The other players' cursors (cursors.svelte.ts) go about on their own among
  // what of the row is on the screen: the cubes, Home, the shown lane's games.
  // The row does not slide for them; going further, one of them leads.
  const FLOOR = "home";
  const placeOf = (slot: string) => (slots.indexOf(slot) < FIRST_GAME ? slot : `${shelfId ?? ""}/${slot}`);
  /** Whose are on it. */
  const guestsOn = (slot: string) => standing(FLOOR, placeOf(slot));
  /** The columns of the shown shelf whose boxes face the others: those after them stand aside for these too. */
  const facing = $derived(row.compact ? slots.slice(FIRST_GAME).flatMap((slot, column) => (guestsOn(slot).length > 0 ? [column] : [])) : []);
  const slotOf = (place: string) => slots.findIndex((slot) => placeOf(slot) === place);
  /** The cursor is among the games: only then are the pinned shelves after the shown one there, waiting under the screen. */
  const amongGames = $derived(position >= FIRST_GAME);
  /** The columns of the boxes that face someone. */
  const open = $derived([...new Set([...(amongGames ? [position - FIRST_GAME] : []), ...facing])]);
  /** Whether what stands at `at` is whole on the screen; for one that comes there `from` another. */
  function inSight(at: number, from = at): boolean {
    const column = at - FIRST_GAME;
    const facingBefore = row.compact ? open.filter((one) => one < column && one !== from - FIRST_GAME) : [];
    const aside = facingBefore.reduce((sum, one) => sum + opening(row.boxes[one] ?? null), 0);
    const [begins, width] =
      at < HOME_AT
        ? [cubes[at].col * (SIDE + GAP), cubeWidth(cubes[at])]
        : at === HOME_AT
          ? [blockWidth(cubes) + GAP, HOME_WIDTH]
          : [lead(FIRST_GAME) + row.starts[column], frontWidth(row.boxes[column] ?? null)];
    const left = begins + aside - led.now;
    return left > -0.1 && left + width < roomAcross + 0.1;
  }
  const floor: Floor = {
    name: FLOOR,
    closed: () => editing || exploring,
    here: () => placeOf(slots[position]),
    has: (place) => slotOf(place) !== -1 && inSight(slotOf(place)),
    step(from, to) {
      const at = slotOf(from);
      let next = at + (to === "left" ? -1 : 1);
      if (at < HOME_AT || (at === HOME_AT && to === "left")) {
        const cube = cubes[at];
        const there = step(cubes, cube ? { id: cube.id, row: cube.row, col: cube.col } : null, to);
        // Up from the upper row is the scene, down from the lower one the feed, and those are everybody's.
        if (there === null) return to === "up" || (to === "down" && overFeed) ? "lead" : false;
        next = there === "home" ? HOME_AT : slots.indexOf(there.id);
      } else if (to === "up" || to === "down") {
        const lane = level + (to === "up" ? -1 : 1);
        return at === HOME_AT || (lane >= 0 && lane <= pinned.length) ? "lead" : false;
      }
      if (next >= slots.length) return false;
      return inSight(next, at) ? { place: placeOf(slots[next]) } : "lead";
    },
    enter: (place) => (focus = slots[slotOf(place)]),
  };

  // Boxes are several pictures each, so only those on screen (and a few to
  // come) are drawn, on the shelf shown and the ones next to it.
  function boxDrawn(at: number, i: number): boolean {
    if (at < Math.min(level, passing[0]) - 1 || at > Math.max(level, passing[1]) + 1) return false;
    return i >= inView[at][0] && i <= inView[at][1];
  }
  /** Of every lane, the first and the last on the screen, with a few spines more at either end, or a whole box. */
  const inView = $derived(
    rows.map((row) => {
      const first = ledPast ?? (row.compact ? firstShown(row) : Math.max(shown - FIRST_GAME, 0));
      const last = columnAt(row, (row.starts[first] ?? 0) + (screenWidth / screenHeight) * 100);
      return row.compact ? [first - 4, last + 4] : [first - 2, last + 1];
    }),
  );

  /** Its front is drawn: it may be the next to turn. */
  const FACED_NEAR = 3;
  const boxFaced = (row: ShelfRow, i: number) => !row.compact || [Math.max(position - FIRST_GAME, 0), ...facing].some((column) => Math.abs(i - column) <= FACED_NEAR);

  // Where the row will rest (its moves are still under way), told to the theme
  // so its lights spread over all the free room. Layout offsets ignore
  // transforms; the row's own shifts are added from the same state that drives them.
  const ROW_EDIT_RAISE_VH = 25;
  // The row is always as large, and low on the screen: the rest is the theme's
  // or the game's. Over the feed it stands a little higher, only as much as the
  // tops of the cards under it take. Exploring (up from Home) steps it down
  // much further, so only its top peeks out.
  const ROW_EXPLORE_LOWER_VH = 24;
  const ROW_GAMES_LOWER_VH = 4;
  /** Over the feed: lowered less, by the room its cards' tops take. */
  const ROW_FEED_LOWER_VH = 1.8;
  const ROW_LOWER_VH = $derived(exploring ? ROW_EXPLORE_LOWER_VH : ROW_GAMES_LOWER_VH);
  const overFeed = $derived(!editing && !exploring && position < FIRST_GAME && cards.length > 0);
  const lowered = $derived(!editing && !overFeed);
  // Roaming the scene: the row leaves the screen, and the scene has all of it.
  const ROW_GONE_VH = 30;
  let section: HTMLElement;
  let track: HTMLElement;

  $effect(() => {
    const at = ledPast === null ? shown : ledPast === 0 ? HOME_AT : FIRST_GAME + ledPast;
    const lift = editing ? ROW_EDIT_RAISE_VH : overFeed ? -ROW_FEED_LOWER_VH : -ROW_LOWER_VH;
    void roaming;
    void exploring;
    void slots.length;
    const publish = () => {
      const slid = ((anchor(at) + Math.max(at - FIRST_GAME, 0) * (HOME_WIDTH + GAP)) * window.innerHeight) / 100;
      stage.shelf = {
        top: roaming ? window.innerHeight : section.offsetTop - (lift * window.innerHeight) / 100,
        // Into exploring (and away) the row descends slowly; back it comes at the usual pace.
        motion: exploring ? "descent" : "scene",
        right: section.offsetLeft + stack.offsetLeft + stack.offsetWidth - slid,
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

  // A touchpad (pointer.svelte.ts): what the pearl comes to is chosen, a carried
  // game goes where it is, and two fingers take the row along, or from one lane
  // to the next. On the cards looking in at the foot it opens the feed.
  let home: HTMLElement;
  const FEED = "feed ";
  const upDown = new Steps((by) => {
    if (editing) return;
    if (position < FIRST_GAME) {
      // From Home up into the scene, down into the feed.
      if (by < 0) exploring = true;
      else if (overFeed) browse("down");
    } else if (by > 0 ? level < pinned.length : level > 0) toLane(level + by);
  });
  function choose(spot: string) {
    const at = slotOf(spot);
    if (at === -1 || at === position) return;
    if (draft) {
      const [from, to] = [position - FIRST_GAME, at - FIRST_GAME];
      if (!draft[to]) return;
      const next = [...draft];
      next.splice(to, 0, ...next.splice(from, 1));
      draft = next;
      return;
    }
    focus = slots[at];
    kept = null;
  }

  // In the feed the buttons are the feed's.
  $effect(() => {
    if (reading) return;
    const stops = [
      onAction(handle),
      takeFloor(floor),
      takeSpots({
        root: () => home,
        here: () => placeOf(slots[position]),
        choose,
        carries: () => draft !== null,
        press: (spot) => {
          if (!spot.startsWith(FEED)) return false;
          if (overFeed) [cardAt, feedLevel] = [Number(spot.slice(FEED.length)), "cards"];
          return true;
        },
        scroll: (x, y) => {
          led.by((x / screenHeight) * 100);
          upDown.by(y);
        },
        led,
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });
  $effect(() => {
    if (!exploring) return;
    const stops = [
      takeSteering("scene", () => (roaming = true)),
      // One finger takes it all along, two go round it.
      takeSpots({
        drag: (x, y) => touchSteer({ x: x / screenHeight, y: y / screenHeight }),
        scroll: (x, y) => touchSteer({ turn: x / screenHeight, tilt: -y / screenHeight }),
      }),
    ];
    // Looking for a game, the scene is all there is from the start.
    if (untrack(() => stage.find) !== null) markSteered();
    return () => {
      stops.forEach((stop) => stop());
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
    const column = kept && kept.focus === focus ? kept.column : position - FIRST_GAME;
    leaveLane();
    const next = pinned[to - 1];
    const there = next?.games ?? games;
    shelfId = next?.id ?? null;
    focus = there[Math.min(column, there.length - 1)]?.id ?? HOME;
    kept = { focus, column };
    cue("move");
  }

  function explore(action: Action) {
    // Up and down only arrive while the row still peeks out: down comes back,
    // up goes on into the scene and the row steps away, as when steering.
    if (action === "back" || action === "down") exploring = false;
    else if (action === "up") markSteered();
    else if (action !== "grab" && action !== "drop") cue("bump");
  }

  /** Where the cursor was among the cubes last: from Home it goes back into the same row. */
  let cubeAt: CubeStep = untrack(() => {
    const cube = cubes.find(({ id }) => id === focus);
    return cube ? { id: cube.id, row: cube.row, col: cube.col } : { id: "", row: 0, col: 0 };
  });

  /** A direction among the cubes, or from Home into them; false: it is none of theirs. */
  function amongCubes(to: "left" | "right" | "up" | "down"): boolean {
    if (position > HOME_AT || (position === HOME_AT && to !== "left")) return false;
    const cube = cubes[position];
    // Where it was come to, unless it has moved since.
    if (cube && !(cubeAt.id === cube.id && cubeAt.row === cube.row && cubeAt.col >= cube.col && cubeAt.col < cube.col + cube.span)) cubeAt = { id: cube.id, row: cube.row, col: cube.col };
    const next = step(cubes, cube ? cubeAt : null, to, cubeAt.row);
    if (next === null) {
      // Over the upper row there is the scene, as over Home, and under the lower one the feed.
      if (to === "up" || overFeed) return false;
      cue("bump");
    } else if (next === "home") focus = HOME;
    else {
      cubeAt = next;
      focus = next.id;
    }
    return true;
  }

  function browse(action: Action) {
    if (isDirection(action) && amongCubes(action)) return;
    switch (action) {
      case "up":
        // From the Home tile and the upper cubes into the scene.
        if (position < FIRST_GAME) exploring = true;
        else if (level > 0) toLane(level - 1);
        else cue("bump");
        break;
      case "down":
        // From the Home tile and the lower cubes into the feed; from a game (or the + after them)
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
        // From a game, on whichever shelf and however far along it: to the Home tile.
        if (position < FIRST_GAME) return cue(null);
        if (level > 0) {
          leaveLane();
          shelfId = null;
        }
        focus = HOME;
        cue("move");
        break;
      case "options":
        if (cubes[position]?.pin) onPinOptions(cubes[position].pin);
        if (!focusedGame) break;
        if (pinnedShelf) onShelfOptions?.(focusedGame, pinnedShelf.id);
        else onOptions(focusedGame);
        break;
      case "pause":
        // X on the Store cube: what the player wishes for there; on the Library: what was won in its games.
        if (slots[position] === STORE) onWishlist?.();
        else if (slots[position] === LIBRARY) onTrophies();
        break;
      case "previous":
      case "next":
        onBumper?.(action);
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
        else if (slot === BROWSER) onBrowser();
        else if (slot === MEDIA) onMedia();
        else if (slot === TROPHIES) onTrophies();
        else if (cubes[position]?.pin) onPin(cubes[position].pin);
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

<main class="home" bind:this={home}>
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
    class:editing
    class:lowered
    class:exploring
    class:gone={roaming}
    class:over-feed={overFeed}
    class:reading
    class:paged={paged && !reading}
    class:returning
    bind:this={section}
    style:--lower="{ROW_LOWER_VH}vh"
    style:--edit-raise="{ROW_EDIT_RAISE_VH}vh"
    style:--gone="{ROW_GONE_VH}vh"
    style:--feed-lower="{ROW_FEED_LOWER_VH}vh"
  >
    <div class="block">
    <div class="heading">
      {#key slots[position]}
        <h1 class="title" in:textRise>{title}</h1>
        {#if second}
          <div class="second" in:textRise><Hints hints={[second]} /></div>
        {/if}
      {/key}
      {#if hints.length > 0}
        <Hints {hints} />
      {:else if sceneTheme?.mark}
        {#key sceneTheme.id}
          <img class="mark" src={sceneTheme.mark} alt={sceneTheme.name} in:fade={{ duration: duration.scene }} />
        {/key}
      {/if}
    </div>
    <div class="shelf">
      <!-- The focused tile stays anchored at the left edge and the row slides under
           it; a carried game keeps room on both sides (`shown`). -->
      <div class="track" class:rearranging={draft !== null} bind:this={track}>
        <div class="leading across" class:led={isLed} style:transform={across}>
          <div class="cubes" style:width="{blockWidth(cubes)}vh">
            {#each cubes as cube (cube.id)}
              <Cube {cube} focused={slots[position] === cube.id} guests={guestsOn(cube.id)} dimmed={editing} active={showing(cube.id)} aside={cubesAside} spot={cube.id} />
            {/each}
          </div>
          <Tile place spot={HOME} focused={slots[position] === HOME} guests={guestsOn(HOME)} dimmed={editing} label={say.places.home}>
            <span class="icon"><PlaceIcon place="home" active={showing(HOME)} /></span>
          </Tile>
        </div>
        <!-- The lanes: the row's own games (and +), then each pinned shelf's,
             stacked; the one shown stands in the row, those before it have
             gone up and away, the next wait below. On Home and the cubes left of
             it, where the row stands higher, those are not shown: that room is not theirs. -->
        <div class="lanes" style:--lane="{LANE_VH}vh" bind:this={stack}>
          <div class="lane" class:across={level === 0} class:led={isLed && level === 0} data-lane={0} style:transform={acrossOf(0, games)}>
            {#each inLane(0, games) as game, i (game.id)}
              {@const focused = level === 0 && i + FIRST_GAME === position}
              <!-- Moving a game slides its neighbour into the freed place. -->
              <div class="slot" class:carried={editing && focused} data-spot={level === 0 ? placeOf(game.id) : undefined} animate:flip={glide}>
                <Cover
                  {game}
                  {focused}
                  guests={level === 0 ? guestsOn(game.id) : []}
                  held={editing && focused}
                  pulsing={game.id === launchingId}
                />
              </div>
            {/each}
            <Tile place spot={level === 0 ? placeOf(ADD) : undefined} focused={level === 0 && slots[position] === ADD} guests={level === 0 ? guestsOn(ADD) : []} dimmed={editing} label={say.places.addGames}>
              <span class="icon"><PlaceIcon place="add" active={showing(ADD)} /></span>
            </Tile>
          </div>
          {#each pinned as pin, k (pin.id)}
            {@const { boxes, compact } = rows[k + 1]}
            {@const shownLane = level === k + 1}
            <!-- How far a box stands aside for the one before it that faces you. -->
            {@const aside = (i: number) => (!compact || !shownLane || hurry.on ? 0 : open.reduce((sum, column) => sum + (i > column ? opening(boxes[column] ?? null) : i === column && i > 0 ? FACING_ROOM : 0), 0))}
            <div class="pinned" class:dimmed={level !== k + 1 && (editing || !amongGames)} style:--at={k + 1}>
            <div class="lane" class:across={shownLane} class:led={isLed && shownLane} class:compact style:--spine-gap="{SPINE_GAP}vh" data-lane={k + 1} style:transform={acrossOf(k + 1, pin.games)}>
              {#each inLane(k + 1, pin.games) as game, i (game.id)}
                {@const focused = level === k + 1 && i + FIRST_GAME === position}
                {@const box = boxes[i]}
                <div
                  class="slot"
                  data-spot={shownLane ? placeOf(game.id) : undefined}
                  class:boxed={box}
                  class:carried={editing && focused}
                  style:--box-width={box && boxWidth(box, compact)}
                  animate:flip={glide}
                >
                  {#if !box}
                    <Cover {game} {focused} guests={shownLane ? guestsOn(game.id) : []} held={editing && focused} pulsing={game.id === launchingId} />
                  {:else if boxDrawn(k + 1, i)}
                    <div class="stand" style:transform="translateX({aside(i)}vh)">
                      <BoxTile {game} {box} focused={focused && !hurry.on} guests={shownLane && !hurry.on ? guestsOn(game.id) : []} shelved={compact} faced={boxFaced(rows[k + 1], i)} held={editing && focused} pulsing={game.id === launchingId} />
                    </div>
                  {/if}
                </div>
              {/each}
              <!-- The + of this shelf, in what its games stand in. -->
              {#if settings.addCards}
                {@const focused = level === k + 1 && slots[position] === ADD}
                {@const box = boxes[pin.games.length]}
                {#if !box}
                  <Tile place spot={shownLane ? placeOf(ADD) : undefined} {focused} guests={shownLane ? guestsOn(ADD) : []} dimmed={editing} label={say.shelves.addTo(pin.name)}>
                    <span class="icon"><PlaceIcon place="add" active={focused} /></span>
                  </Tile>
                {:else}
                  <div class="slot boxed" data-spot={shownLane ? placeOf(ADD) : undefined} style:--box-width={boxWidth(box, compact)}>
                    {#if boxDrawn(k + 1, pin.games.length)}
                      <div class="stand" style:transform="translateX({aside(pin.games.length)}vh)">
                        <BoxTile game={null} {box} focused={focused && !hurry.on} guests={shownLane && !hurry.on ? guestsOn(ADD) : []} shelved={compact} label={say.shelves.addTo(pin.name)} />
                      </div>
                    {/if}
                  </div>
                {/if}
              {/if}
            </div>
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
      {onBumper}
      onSeries={(card) => onFeedSeries?.(card)}
    />
  {/if}

  <!-- Roaming the scene everything else has gone: only the way back stays, bottom right. -->
  {#if roaming}
    <div class="way-back" transition:fade={{ duration: duration.scene, easing: cubicOut }}>
      <Hints hints={[{ button: "back", label: say.common.back }]} />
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
    transition:
      transform var(--motion-scene) var(--ease-scene),
      opacity var(--motion-scene) var(--ease-scene);
  }

  .bottom.lowered {
    transform: translateY(var(--lower));
  }

  /* On the Home tile, with the tops of the feed's cards under it. */
  .bottom.over-feed {
    transform: translateY(var(--feed-lower));
  }

  /* Down in the feed: the cards come up in its place, and it goes on up, out of their way. */
  .bottom.reading {
    transform: translateY(calc(var(--feed-lower) - 22vh));
    opacity: 0;
    transition-duration: var(--motion-scene), var(--motion-element);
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

  /* A game's page opens: the other covers make way for it. */
  .bottom.paged {
    transform: translateY(calc(var(--lower) + 3vh));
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

  /* The lanes of games right of the Home tile: the shown one in the row,
     the others stacked under it, all sliding up a lane at a time. */
  .lanes {
    position: relative;
    display: flex;
  }

  .lane {
    display: flex;
    gap: var(--gap);
  }

  .pinned {
    position: absolute;
    top: calc(var(--at) * var(--lane));
    left: 0;
    transition: opacity var(--motion-scene) var(--ease-scene);
  }

  /* Lanes passed by go up and fade away (lib/lanes.ts); while moving a game, or off the games, the others hide. */
  .dimmed {
    opacity: 0;
    transition-duration: var(--motion-element);
  }

  .heading {
    position: relative;
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 4vh;
    margin: 0 var(--edge) 1vh;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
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

  /* Under the name, in the room there is over the cubes: nothing moves for it. */
  .second {
    position: absolute;
    top: 100%;
    left: 0;
  }

  .shelf {
    --cover-height: 30vh;
    /* Room for the focused or held tile to grow without being clipped; the
       negative margin keeps the row where it was. */
    margin-top: -2vh;
    padding: 5.5vh var(--edge) 1vh;
    /* Sideways the row is cut at the screen's edges; up and down the lanes
       can pass (going away above, coming in from below). */
    overflow-x: clip;
  }

  .track,
  .leading {
    display: flex;
    gap: var(--gap);
  }

  .across {
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* Two fingers take it along: close behind them, and softly to its end. */
  .across.led {
    transition-duration: var(--motion-micro);
  }

  /* While a game is carried, the row moves with it at the same gentle pace. */
  .rearranging .across {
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

  .cubes {
    position: relative;
    flex: none;
    height: var(--cover-height);
  }

  /* The Home tile's line icon. */
  .icon {
    position: absolute;
    inset: 0;
    width: 34%;
    height: 100%;
    margin: auto;
  }
</style>
