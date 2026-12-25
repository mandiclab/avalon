<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { cue } from "../audio";
  import Keyboard, { type Typist } from "../browser/Keyboard.svelte";
  import { api, imageSources } from "../api";
  import Batteries from "../components/Batteries.svelte";
  import FallbackImage from "../components/FallbackImage.svelte";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import { inOrder } from "../achievements";
  import { clock as clockOf, lasting } from "../format";
  import { onAction, padBatteries, startInput, type Action, type Charge } from "../input";
  import { usedDevice, type Device } from "../input/device.svelte";
  import { explain, say } from "../lang";
  import Pointer from "../components/Pointer.svelte";
  import { sharePhone } from "../phone.svelte";
  import { takeSpots } from "../pointer.svelte";
  import { settings } from "../settings.svelte";
  import { readSound, setComputerVolume, sound, stepVolume } from "../sound.svelte";
  import { stage } from "../stage.svelte";
  import type { Achievement, Game, GameId } from "../types";

  // avalon's own overlay, in its own see-through window over the game (see
  // src-tauri/src/overlay.rs): the main button brings it up while a game is
  // played. Over the game, dimmed, a panel from the left: the time and the
  // controllers' batteries, the game, how long it has been played, its newest
  // achievements, how loud the computer is, and the way back: to the game (B, or
  // the main button again), to avalon with the game left running, or out of it.
  //
  // The same window shows avalon's keyboard over a launcher or a game, alone:
  // it writes into whatever has the front (src-tauri/src/mouse).

  type Playing = { id: GameId; since: number; mayPause: boolean; paused: boolean; mouse: boolean };

  let playing = $state<Playing | null>(null);
  let game = $state<Game | null>(null);
  let achievements = $state<Achievement[]>([]);
  let now = $state(Date.now());
  /** Counts each time it is called up, so the panel slides in again. */
  let shown = $state(0);
  let focus = $state(0);

  let batteries = $state.raw<Charge[]>([]);
  /** Quit game was chosen once: it asks to be sure. */
  let quitting = $state(false);
  let error = $state<string | null>(null);

  type Row = { name: string; is?: string; mouse?: true } & ({ run: () => void } | { volume: true });

  const back = () => invoke("overlay_close");
  const rows = $derived<Row[]>([
    { name: say.overlay.toGame, run: back },
    // Not for a game played over a network, or one with an anti-cheat.
    ...(playing?.mayPause ? [{ name: playing.paused ? say.overlay.resume : say.overlay.pause, run: pause }] : []),
    // Where the system lets it be set.
    ...(sound.volume === null ? [] : [{ name: say.common.volume, volume: true as const }]),
    {
      name: say.overlay.mouse,
      is: playing?.mouse ? say.common.on : say.common.off,
      mouse: true,
      run: () => invoke("overlay_mouse", { on: !playing?.mouse }),
    },
    { name: say.overlay.toAvalon, run: () => invoke("overlay_to_avalon") },
    { name: quitting ? say.common.sure : say.game.quit, run: quit },
  ]);

  /** The game stands still behind the menu, also when avalon is gone to; back in the game it goes on. */
  async function pause() {
    if (!playing) return;
    const on = !playing.paused;
    try {
      await invoke("overlay_pause", { on });
      playing.paused = on;
      error = null;
    } catch (cause) {
      error = explain(cause);
    }
  }

  function quit() {
    if (!quitting) {
      quitting = true;
      return;
    }
    quitting = false;
    invoke("overlay_quit").catch((cause) => (error = explain(cause)));
  }

  /** What the controller does then. */
  const MOUSE_HINTS: Hint[] = [
    { button: "sticks", label: say.overlay.aMouse },
    { button: "confirm", label: say.overlay.click },
    { button: "continue", label: say.keyboard.name },
  ];

  const readBatteries = () => padBatteries().then((read) => (batteries = read), () => {});

  let typing = $state(false);
  const strike = (key: string) => invoke("mouse_strike", { key });
  const typist: Typist = {
    type: (text) => invoke("mouse_write", { text }),
    erase: () => strike("erase"),
    enter: () => strike("enter"),
    move: (by) => strike(by < 0 ? "left" : "right"),
    step: (by) => {
      strike(by < 0 ? "up" : "down");
      return "text";
    },
    close: () => invoke("overlay_keyboard_close"),
  };

  /** Shown over what is to be written into, without the focus. */
  function write(device: Device) {
    usedDevice(device);
    stage.unfocused = typing = true;
  }

  async function load() {
    stage.unfocused = typing = false;
    shown++;
    focus = 0;
    quitting = false;
    error = null;
    now = Date.now();
    readBatteries();
    readSound().catch(() => {});
    playing = await invoke<Playing | null>("overlay_playing").catch(() => null);
    if (!playing) return;
    const id = playing.id;
    const games = await api.allGames().catch(() => [] as Game[]);
    game = games.find((g) => g.id === id || g.merged.includes(id)) ?? null;
    achievements = inOrder(await api.achievements(game ? [game.id, ...game.merged] : [id]).catch(() => []));
  }

  onMount(() => {
    // Seen through: nothing of avalon's own background.
    document.documentElement.style.background = "transparent";
    document.body.style.background = "transparent";
    const stopInput = startInput();
    const stopPhone = sharePhone(() => ({ playing: null }), () => {});
    const clock = setInterval(() => {
      if (document.hidden) return;
      now = Date.now();
      readBatteries();
    }, 15_000);
    const offs = [
      listen("overlay-shown", load),
      // From a phone, which has the menu come first.
      listen("overlay-paused", () => playing && (playing.paused = true)),
      listen<string>("overlay-keyboard", ({ payload }) => write(payload === "playstation" ? "playstation" : "xbox")),
    ];
    // Gone, it is the menu again.
    const hidden = () => {
      if (document.hidden) stage.unfocused = typing = false;
    };
    document.addEventListener("visibilitychange", hidden);
    load();
    return () => {
      stopInput();
      stopPhone();
      clearInterval(clock);
      document.removeEventListener("visibilitychange", hidden);
      for (const off of offs) off.then((stop) => stop());
    };
  });

  let list = $state<HTMLElement>();
  $effect(() => {
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => list,
        here: () => `${focus}`,
        choose: (spot) => {
          if (focus === Number(spot)) return;
          focus = Number(spot);
          quitting = false;
        },
        slide: (_, part) => {
          const level = Math.round(part * 20) / 20;
          if (level !== sound.volume) setComputerVolume(level).catch(() => {});
        },
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = Math.min(Math.max(focus + (action === "up" ? -1 : 1), 0), rows.length - 1);
        if (next === focus) return cue("bump");
        focus = next;
        quitting = false;
        cue("move");
        break;
      }
      case "left":
      case "right":
        if (!("volume" in rows[focus])) return cue("bump");
        // The computer's, the game with it.
        cue(stepVolume(action === "left" ? -1 : 1) ? "move" : "bump");
        break;
      case "confirm": {
        const row = rows[focus];
        if (!("run" in row)) return cue("bump");
        cue("enter");
        row.run();
        break;
      }
      case "back":
        cue("leave");
        back();
        break;
      default:
        cue("bump");
    }
  }

  const clock = $derived(clockOf(new Date(now), settings.clock24));

  const session = $derived.by(() => {
    if (!playing?.since) return null;
    return lasting(now / 1000 - playing.since);
  });

  const unlocked = $derived(achievements.filter((a) => a.unlockedAt !== null));
</script>

<div class="overlay">
  {#if typing}
    <Keyboard {typist} enter={say.keyboard.enter} what={say.phone.writes} suggests={false} />
  {:else}
  {#key shown}
    <div class="scrim"></div>
    <aside class="panel">
      <header>
        <p class="clock">{clock}</p>
        <Batteries {batteries} />
      </header>

      {#if game}
        <div class="game">
          <div class="logo">
            <FallbackImage sources={imageSources(game.artwork.logo)} alt={game.title}>
              {#snippet fallback()}
                <h1>{game?.title}</h1>
              {/snippet}
            </FallbackImage>
          </div>
          {#if session}<p class="quiet">{playing?.paused ? say.overlay.paused : say.overlay.playingFor(session)}</p>{/if}
        </div>
      {/if}

      {#if achievements.length > 0}
        <section>
          <h2>{say.common.achievements} <span class="count">{unlocked.length} / {achievements.length}</span></h2>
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

      {#if error}<p class="error">{error}</p>{/if}

      <ul class="actions" bind:this={list}>
        {#each rows as row, i (i)}
          <li data-spot={i} class:focused={focus === i}>
            <div class="plate"></div>
            <span>{row.name}</span>
            {#if row.is}<span class="value">{row.is}</span>{/if}
            {#if "volume" in row}
              {@const level = sound.volume ?? 0}
              <div class="volume" role="meter" aria-label={say.common.volume} aria-valuenow={level * 100}>
                <div class="track" data-slide><div class="fill" style:transform="scaleX({level})"></div></div>
                <span class="value">{level === 0 ? say.common.off : `${Math.round(level * 100)}%`}</span>
              </div>
            {/if}
          </li>
        {/each}
      </ul>

      <div class="hints">
        <Hints
          hints={rows[focus]?.mouse ? MOUSE_HINTS : [
            "volume" in (rows[focus] ?? rows[0]) ? { button: "move", label: say.common.volume } : { button: "confirm", label: say.common.select },
            { button: "back", label: say.overlay.toGame },
          ]}
        />
      </div>
    </aside>
  {/key}
  {/if}
</div>
<Pointer />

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
    gap: 2.2vh;
    width: 56vh;
    padding: 5vh 4.5vh 4.5vh;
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

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .error {
    margin: auto 0 0;
    font-size: 1.7vh;
    font-weight: 500;
  }

  .error + .actions {
    margin-top: 0;
  }

  .clock {
    flex: none;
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
    height: 10vh;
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
    gap: 0.7vh;
    margin-top: auto;
  }

  .actions li {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 4.9vh;
    padding: 0 2.4vh;
    font-size: 2.2vh;
    font-weight: 700;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .actions li span {
    position: relative;
  }

  .volume {
    position: relative;
    display: flex;
    align-items: center;
    gap: 1.6vh;
  }

  .value {
    min-width: 5.5vh;
    font-size: 1.8vh;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .track {
    width: 18vh;
    height: 0.5vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.18);
  }

  .fill {
    height: 100%;
    background: #fff;
    transform-origin: left;
    transition: transform var(--motion-micro) var(--ease-out);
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
