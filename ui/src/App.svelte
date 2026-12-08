<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "./lib/api";
  import { startInput } from "./lib/input";
  import type { Game } from "./lib/types";
  import AddGames from "./lib/views/AddGames.svelte";
  import Home from "./lib/views/Home.svelte";

  type View = "home" | "add-games";

  let view = $state<View>("home");
  let library = $state<Game[]>([]);
  let installed = $state<Game[]>([]);
  let launchingId = $state<string | null>(null);
  let error = $state<string | null>(null);

  const libraryIds = $derived(new Set(library.map((game) => game.id)));

  // Reload whenever Avalon comes back to the front: games may have been
  // installed or removed in Steam meanwhile.
  const refreshLibrary = () => run(async () => (library = await api.library()));

  onMount(() => {
    refreshLibrary();
    window.addEventListener("focus", refreshLibrary);
    const stopInput = startInput();
    return () => {
      window.removeEventListener("focus", refreshLibrary);
      stopInput();
    };
  });

  async function openAddGames() {
    await run(async () => {
      installed = await api.installedGames();
      view = "add-games";
    });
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

{#if view === "home"}
  <Home games={library} {launchingId} onLaunch={launch} onAddGames={openAddGames} />
{:else}
  <AddGames games={installed} {libraryIds} onToggle={toggle} onBack={() => (view = "home")} />
{/if}

{#if error}
  <div class="error" role="alert">{error}</div>
{/if}

<style>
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
