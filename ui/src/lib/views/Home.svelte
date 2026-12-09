<script lang="ts">
  import { flip } from "svelte/animate";
  import Backdrop from "../components/Backdrop.svelte";
  import Cover from "../components/Cover.svelte";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import Tile from "../components/Tile.svelte";
  import { onAction, type Action } from "../input";
  import { prefetchBackdrop, prepareBackdrop } from "../images";
  import { glide, textRise } from "../motion";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";

  interface Props {
    games: Game[];
    launchingId: string | null;
    /** What has focus: a game id, a tile id (library, home, add, edit), or null for
        the home tile, where avalon opens. Bindable so the parent can restore it when coming back. */
    focus?: string | null;
    onLaunch: (game: Game) => void;
    onLibrary: () => void;
    onAddGames: () => void;
    /** The user rearranged the games; called with the new order. */
    onReorder: (games: Game[]) => void;
  }

  const LIBRARY = "library";
  const HOME = "home";
  const ADD = "add";
  const EDIT = "edit";

  let {
    games,
    launchingId,
    focus = $bindable(null),
    onLaunch,
    onLibrary,
    onAddGames,
    onReorder,
  }: Props = $props();

  // Edit mode: A picks a game up, left/right carry it, A puts it down. While a
  // game is held, `draft` is the order on screen; it is only saved on A.
  let editing = $state(false);
  // Up on the Home tile: the row steps down and the theme's lights show which game
  // each one is and how long it was played. Down or B comes back.
  let exploring = $state(false);
  let draft = $state<Game[] | null>(null);
  const shelf = $derived(draft ?? games);

  // The row: library tile, home tile, games, add tile, edit tile. Focus is kept by
  // identity, so it survives games being added, removed or moved.
  const slots = $derived([LIBRARY, HOME, ...shelf.map((game) => game.id), ADD, EDIT]);
  const FIRST_GAME = 2;
  const lastGame = $derived(FIRST_GAME + shelf.length - 1);
  const position = $derived.by(() => {
    const at = focus === null ? -1 : slots.indexOf(focus);
    if (at !== -1) return at;
    return slots.indexOf(HOME);
  });
  const focusedGame = $derived(shelf[position - FIRST_GAME] ?? null);
  const focusAt = (next: number) => (focus = slots[next]);

  const tileTitles: Record<string, string> = {
    [LIBRARY]: "Library",
    [HOME]: "Home",
    [ADD]: "Add games",
    [EDIT]: "Edit library",
  };
  const title = $derived(focusedGame?.title ?? tileTitles[slots[position]]);
  const hints: Hint[] = $derived(
    draft
      ? [
          { button: "move", label: "Move" },
          { button: "confirm", label: "Place" },
          { button: "back", label: "Cancel" },
        ]
      : editing && focusedGame
        ? [
            { button: "confirm", label: "Move" },
            { button: "back", label: "Done" },
          ]
        : editing
          ? [{ button: "confirm", label: "Done" }]
          : exploring
            ? [{ button: "back", label: "Back" }]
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
    // While exploring the lights the theme shows, not the game's art.
    const game = exploring ? null : focusedGame;
    const prepare = setTimeout(() => game && prepareBackdrop(game), PREPARE_DELAY_MS);
    const timer = setTimeout(() => (backdropGame = game), BACKDROP_DELAY_MS);
    return () => {
      clearTimeout(prepare);
      clearTimeout(timer);
    };
  });

  // Where the row will rest (its moves are still under way), told to the theme
  // so its lights spread over all the free room. Layout offsets ignore
  // transforms; the row's own shifts are added from the same state that drives them.
  const ROW_RAISE_VH = 12;
  const ROW_EDIT_RAISE_VH = 25;
  // Exploring: about 60% of the covers stay in view at the bottom.
  const ROW_LOWER_VH = 18;
  const raised = $derived(!editing && !exploring && position <= slots.indexOf(HOME));
  let section: HTMLElement;
  let track: HTMLElement;

  $effect(() => {
    const at = position;
    const lift = raised ? ROW_RAISE_VH : editing ? ROW_EDIT_RAISE_VH : exploring ? -ROW_LOWER_VH : 0;
    void slots.length;
    const publish = () => {
      const tiles = track.children as HTMLCollectionOf<HTMLElement>;
      const last = tiles[tiles.length - 1];
      if (!last) return;
      const step = tiles.length > 1 ? tiles[1].offsetLeft - tiles[0].offsetLeft : 0;
      stage.shelf = {
        top: section.offsetTop - (lift * window.innerHeight) / 100,
        right: section.offsetLeft + last.offsetLeft + last.offsetWidth - at * step,
      };
    };
    publish();
    window.addEventListener("resize", publish);
    return () => window.removeEventListener("resize", publish);
  });
  $effect(() => () => (stage.shelf = null));
  $effect(() => {
    stage.exploring = exploring;
    return () => (stage.exploring = false);
  });

  $effect(() => onAction(handle));

  function handle(action: Action) {
    if (draft) carry(action, draft);
    else if (editing) edit(action);
    else if (exploring) explore(action);
    else browse(action);
  }

  function explore(action: Action) {
    if (action === "down" || action === "back") exploring = false;
    // Left or right leave and move on along the row in the same press.
    if (action === "left" || action === "right") {
      exploring = false;
      browse(action);
    }
  }

  function browse(action: Action) {
    switch (action) {
      case "up":
        // Only from the Home tile.
        if (slots[position] === HOME) exploring = true;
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
        // Focus stays on the pencil: only the row moves (up to the middle).
        else if (slot === EDIT && games.length > 0) editing = true;
        break;
      }
    }
  }

  function edit(action: Action) {
    switch (action) {
      // Games and the pencil only (A on the pencil finishes, like B); the add
      // tile in between is stepped over.
      case "left":
        focusAt(slots[position] === EDIT ? lastGame : Math.max(position - 1, FIRST_GAME));
        break;
      case "right":
        if (focusedGame) focusAt(position === lastGame ? slots.indexOf(EDIT) : position + 1);
        break;
      case "confirm":
        if (focusedGame) draft = [...games];
        else editing = false;
        break;
      case "back":
        // Stays on the game in focus: that is where the user is looking.
        editing = false;
        break;
    }
  }

  function carry(action: Action, order: Game[]) {
    switch (action) {
      case "left":
      case "right": {
        const from = position - FIRST_GAME;
        const to = from + (action === "left" ? -1 : 1);
        if (to < 0 || to >= order.length) return;
        const next = [...order];
        [next[from], next[to]] = [next[to], next[from]];
        draft = next;
        break;
      }
      case "confirm":
        onReorder(order);
        draft = null;
        break;
      case "back":
        draft = null;
        break;
    }
  }
</script>

<main class="home">
  <Backdrop game={backdropGame} shaded={!exploring} />
  <!-- Edit mode: the art steps back and the row rises to the middle, so it is
       clear the games are being arranged, not chosen. -->
  <div class="veil" class:editing></div>

  <!-- On the home tile the row rises a little, showing the top of what lies
       below it; it stays up on the library tile next to it, so one step left
       does not drop it again. -->
  <section class="bottom" class:editing class:raised class:lowered={exploring} bind:this={section} style:--lower="{ROW_LOWER_VH}vh" style:--raise="{ROW_RAISE_VH}vh" style:--edit-raise="{ROW_EDIT_RAISE_VH}vh">
    <div class="heading">
      {#key slots[position]}
        <h1 class="title" in:textRise>{title}</h1>
      {/key}
      {#if hints.length > 0}
        <Hints {hints} />
      {/if}
    </div>
    <div class="shelf">
      <!-- The focused tile stays anchored at the left edge; the row slides under it. -->
      <div class="track" class:rearranging={draft !== null} style:--position={position} bind:this={track}>
        <Tile focused={position === 0} dimmed={editing} label="Library">
          <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
            <rect x="3.5" y="3.5" width="7" height="7" />
            <rect x="13.5" y="3.5" width="7" height="7" />
            <rect x="3.5" y="13.5" width="7" height="7" />
            <rect x="13.5" y="13.5" width="7" height="7" />
          </svg>
        </Tile>
        <Tile focused={slots[position] === HOME} dimmed={editing} label="Home">
          <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M2 11.5L12 3l10 8.5M5.5 8.5v12h13v-12" />
          </svg>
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
          <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M12 4v16M4 12h16" />
          </svg>
        </Tile>
        <Tile focused={slots[position] === EDIT} marked={editing} label="Edit library">
          <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M15.5 4.5l4 4L8 20H4v-4zM13 7l4 4" />
          </svg>
        </Tile>
      </div>
    </div>
  </section>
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
    transition: transform var(--motion-scene) var(--ease-scene);
  }

  .bottom.raised {
    transform: translateY(calc(-1 * var(--raise)));
  }

  .bottom.lowered {
    transform: translateY(var(--lower));
  }

  .bottom.editing {
    /* From the bottom of the screen to its vertical centre. */
    transform: translateY(calc(-1 * var(--edit-raise)));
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

  /* Line icons for the library, add and edit tiles, as thin as the old "+". */
  .icon {
    position: absolute;
    inset: 0;
    width: 34%;
    height: 100%;
    margin: auto;
    fill: none;
    stroke: var(--text);
    stroke-width: 1;
    stroke-linejoin: miter;
  }
</style>
