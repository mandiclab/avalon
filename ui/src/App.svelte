<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "./lib/api";
  import { onMenu, startInput } from "./lib/input";
  import type { Game } from "./lib/types";
  import { viewSwap } from "./lib/motion";
  import Ambient from "./lib/components/Ambient.svelte";
  import SystemMenu from "./lib/components/SystemMenu.svelte";
  import GameGrid from "./lib/views/GameGrid.svelte";
  import Home from "./lib/views/Home.svelte";

  type View = "home" | "library" | "add-games";

  let view = $state<View>("home");
  let library = $state<Game[]>([]);
  let allGames = $state<Game[]>([]);
  let launchingId = $state<string | null>(null);
  let menuOpen = $state(false);
  let error = $state<string | null>(null);
  // Home focus, kept here so coming back from another view lands where you left.
  let homeFocus = $state<string | null>(null);

  const libraryIds = $derived(new Set(library.map((game) => game.id)));

  // Reload whenever Avalon comes back to the front: games may have been
  // installed or removed in Steam meanwhile.
  const refreshLibrary = () => run(async () => (library = await api.library()));

  onMount(() => {
    refreshLibrary();
    window.addEventListener("focus", refreshLibrary);
    const stopInput = startInput();
    const stopMenu = onMenu(() => (menuOpen = !menuOpen));
    return () => {
      stopMenu();
      window.removeEventListener("focus", refreshLibrary);
      stopInput();
    };
  });

  async function open(next: Exclude<View, "home">) {
    await run(async () => {
      allGames = await api.allGames();
      view = next;
    });
  }

  function reorder(games: Game[]) {
    library = games; // shown at once; the saved order follows
    run(async () => (library = await api.reorderLibrary(games.map((game) => game.id))));
  }

  function toggle(game: Game) {
    const update = libraryIds.has(game.id) ? api.removeGame : api.addGame;
    run(async () => (library = await update(game.id)));
  }

  // Steam takes a few seconds to bring a game up; the cover pulses meanwhile.
  const LAUNCH_FEEDBACK_MS = 6000;

  function launch(game: Game) {
    if (launchingId) return;
    launchingId = game.id;
    setTimeout(() => (launchingId = null), LAUNCH_FEEDBACK_MS);
    run(() => api.launchGame(game.id));
  }

  const ERROR_VISIBLE_MS = 6000;

  async function run(task: () => Promise<unknown>) {
    try {
      await task();
    } catch (cause) {
      error = String(cause);
      setTimeout(() => (error = null), ERROR_VISIBLE_MS);
    }
  }
</script>

<!-- Avalon's theme, behind every view; game art covers it where there is one. -->
<Ambient games={library} />

{#if view === "home"}
  <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
    <Home
      games={library}
      {launchingId}
      bind:focus={homeFocus}
      onLaunch={launch}
      onLibrary={() => open("library")}
      onAddGames={() => open("add-games")}
      onReorder={reorder}
    />
  </div>
{:else if view === "library"}
  <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
    <GameGrid
      games={allGames}
      title="Library"
      status={(game) => (game.installed ? "Installed" : "Not installed")}
      hints={(game) => [
        { button: "confirm", label: game && !game.installed ? "Install" : "Play" },
        { button: "back", label: "Back" },
      ]}
      onConfirm={launch}
      onBack={() => (view = "home")}
    />
  </div>
{:else}
  <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
    <GameGrid
      games={allGames}
      title="Add games"
      status={(game) =>
        [libraryIds.has(game.id) ? "In library" : "Not in library", ...(game.installed ? [] : ["Not installed"])].join(
          " · ",
        )}
      hints={(game) => [
        { button: "confirm", label: game && libraryIds.has(game.id) ? "Remove" : "Add" },
        { button: "back", label: "Back" },
      ]}
      marked={(game) => libraryIds.has(game.id)}
      onConfirm={toggle}
      onBack={() => (view = "home")}
    />
  </div>
{/if}

{#if menuOpen}
  <SystemMenu
    onClose={() => (menuOpen = false)}
    onExit={() => run(api.exitApp)}
    onShutDown={() => run(api.shutDown)}
  />
{/if}

{#if error}
  <div class="error" role="alert">{error}</div>
{/if}

<style>
  /* Views overlap while one animates out and the next one in. */
  .view {
    position: fixed;
    inset: 0;
  }

  .error {
    position: fixed;
    top: 3vh;
    left: 50%;
    translate: -50% 0;
    max-width: 70vw;
    padding: 1.2vh 2vh;
    background: rgb(180 30 30 / 0.92);
    font-size: 1.9vh;
  }
</style>
