<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { cue } from "../audio";
  import { api, imageSources } from "../api";
  import FallbackImage from "../components/FallbackImage.svelte";
  import Hints from "../components/Hints.svelte";
  import { inOrder } from "../components/AchievementStrip.svelte";
  import { doing, friends, refreshFriends } from "../friends.svelte";
  import { onAction, startInput, type Action } from "../input";
  import { settings } from "../settings.svelte";
  import type { Achievement, Game, GameId } from "../types";

  // avalon's own overlay, in its own see-through window over the game (see
  // src-tauri/src/overlay.rs): the Xbox button brings it up while a game is
  // played. Over the game, dimmed, a panel from the left: the time, the game,
  // how long it has been played, its newest achievements, the friends in a
  // game, and the way back: to the game (B, or the Xbox button again) or to
  // avalon, the game left running.

  type Playing = { id: GameId; since: number };

  let playing = $state<Playing | null>(null);
  let game = $state<Game | null>(null);
  let achievements = $state<Achievement[]>([]);
  let now = $state(Date.now());
  /** Counts each time it is called up, so the panel slides in again. */
  let shown = $state(0);
  let focus = $state(0);

  const ACTIONS = [
    { name: "Back to game", run: () => invoke("overlay_close") },
    { name: "Go to avalon", run: () => invoke("overlay_to_avalon") },
  ];

  async function load() {
    shown++;
    focus = 0;
    now = Date.now();
    playing = await invoke<Playing | null>("overlay_playing").catch(() => null);
    if (!playing) return;
    const id = playing.id;
    const games = await api.allGames().catch(() => [] as Game[]);
    game = games.find((g) => g.id === id || g.merged.includes(id)) ?? null;
    achievements = inOrder(await api.achievements(game ? [game.id, ...game.merged] : [id]).catch(() => []));
    if (settings.friends) refreshFriends();
  }

  onMount(() => {
    // Seen through: nothing of avalon's own background.
    document.documentElement.style.background = "transparent";
    document.body.style.background = "transparent";
    const stopInput = startInput();
    const clock = setInterval(() => (now = Date.now()), 15_000);
    const off = listen("overlay-shown", load);
    load();
    return () => {
      stopInput();
      clearInterval(clock);
      off.then((stop) => stop());
    };
  });

  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = Math.min(Math.max(focus + (action === "up" ? -1 : 1), 0), ACTIONS.length - 1);
        if (next === focus) return cue("bump");
        focus = next;
        cue("move");
        break;
      }
      case "confirm":
        cue("enter");
        ACTIONS[focus].run();
        break;
      case "back":
        cue("leave");
        ACTIONS[0].run();
        break;
      default:
        cue("bump");
    }
  }

  const clock = $derived.by(() => {
    const date = new Date(now);
    const minutes = String(date.getMinutes()).padStart(2, "0");
    if (settings.clock24) return `${String(date.getHours()).padStart(2, "0")}:${minutes}`;
    return `${date.getHours() % 12 || 12}:${minutes} ${date.getHours() < 12 ? "AM" : "PM"}`;
  });

  const session = $derived.by(() => {
    if (!playing?.since) return null;
    const minutes = Math.max(0, Math.floor((now / 1000 - playing.since) / 60));
    return minutes < 60 ? `${minutes} min` : `${Math.floor(minutes / 60)} h ${String(minutes % 60).padStart(2, "0")} min`;
  });

  const unlocked = $derived(achievements.filter((a) => a.unlockedAt !== null));
  const inGame = $derived(settings.friends ? (friends.list ?? []).filter((f) => f.playing).slice(0, 4) : []);
</script>

<div class="overlay">
  {#key shown}
    <div class="scrim"></div>
    <aside class="panel">
      <p class="clock">{clock}</p>

      {#if game}
        <div class="game">
          <div class="logo">
            <FallbackImage sources={imageSources(game.artwork.logo)} alt={game.title}>
              {#snippet fallback()}
                <h1>{game?.title}</h1>
              {/snippet}
            </FallbackImage>
          </div>
          {#if session}<p class="quiet">Playing for {session}</p>{/if}
        </div>
      {/if}

      {#if achievements.length > 0}
        <section>
          <h2>Achievements <span class="count">{unlocked.length} / {achievements.length}</span></h2>
          <ul class="list">
            {#each unlocked.slice(0, 3) as achievement (achievement.id)}
              <li>
                <div class="badge">
                  <FallbackImage sources={imageSources(achievement.icon ? [achievement.icon] : [])} alt="" />
                </div>
                <div class="text">
                  <span class="name">{achievement.name}</span>
                  <span class="quiet">{achievement.description}</span>
                </div>
              </li>
            {/each}
          </ul>
        </section>
      {/if}

      {#if inGame.length > 0}
        <section>
          <h2>Friends in a game</h2>
          <ul class="list">
            {#each inGame as friend (friend.steamId)}
              <li>
                <div class="badge round">
                  <FallbackImage sources={imageSources(friend.avatar ? [friend.avatar] : [])} alt="" />
                </div>
                <div class="text">
                  <span class="name">{friend.name}</span>
                  <span class="quiet">{doing(friend)}</span>
                </div>
              </li>
            {/each}
          </ul>
        </section>
      {/if}

      <ul class="actions">
        {#each ACTIONS as action, i (action.name)}
          <li class:focused={focus === i}>
            <div class="plate"></div>
            <span>{action.name}</span>
          </li>
        {/each}
      </ul>

      <div class="hints">
        <Hints
          hints={[
            { button: "confirm", label: "Select" },
            { button: "back", label: "Back to game" },
          ]}
        />
      </div>
    </aside>
  {/key}
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
  }

  /* The game behind, dimmed. */
  .scrim {
    position: absolute;
    inset: 0;
    background: rgb(0 0 0 / 0.55);
    animation: fade-in var(--motion-element) var(--ease-out) both;
  }

  /* The panel comes in from the left edge. */
  .panel {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    display: flex;
    flex-direction: column;
    gap: 3.6vh;
    width: 56vh;
    padding: 6vh 4.5vh 5vh;
    background: rgb(8 8 10 / 0.88);
    box-shadow: 1vh 0 4vh rgb(0 0 0 / 0.5);
    animation: slide-in var(--motion-scene) var(--ease-scene) both;
    will-change: transform;
  }

  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }

  @keyframes slide-in {
    from {
      transform: translateX(-100%);
    }
  }

  .clock {
    margin: 0;
    font-size: 4.4vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .game {
    display: flex;
    flex-direction: column;
    gap: 1.4vh;
  }

  .logo {
    width: 40vh;
    height: 11vh;
  }

  .logo :global(img) {
    object-fit: contain;
    object-position: left bottom;
  }

  h1 {
    display: flex;
    align-items: flex-end;
    height: 100%;
    margin: 0;
    font-size: 3.6vh;
    font-weight: 700;
  }

  h2 {
    margin: 0 0 1.4vh;
    font-size: 1.8vh;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-dim);
  }

  .count {
    margin-left: 1vh;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }

  .quiet {
    margin: 0;
    font-size: 1.7vh;
    font-weight: 500;
    color: var(--text-dim);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: 1.2vh;
  }

  .list li {
    display: flex;
    align-items: center;
    gap: 1.6vh;
  }

  .badge {
    flex: none;
    width: 5.4vh;
    height: 5.4vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.08);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 0.3vh;
    min-width: 0;
  }

  .text .quiet {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .name {
    font-size: 1.9vh;
    font-weight: 700;
  }

  /* The way back, at the panel's foot. */
  .actions {
    display: flex;
    flex-direction: column;
    gap: 1.2vh;
    margin-top: auto;
  }

  .actions li {
    position: relative;
    display: flex;
    align-items: center;
    height: 6.6vh;
    padding: 0 2.4vh;
    font-size: 2.2vh;
    font-weight: 700;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .actions li span {
    position: relative;
  }

  .plate {
    position: absolute;
    inset: 0;
    background: rgb(255 255 255 / 0.06);
    outline: 0.35vh solid transparent;
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  .actions li.focused {
    transform: scale(1.025);
  }

  .focused .plate {
    outline-color: var(--accent);
  }
</style>
