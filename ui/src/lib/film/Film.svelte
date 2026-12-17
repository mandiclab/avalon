<script lang="ts">
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue, setMasterVolume, setVolumes } from "../audio";
  import Hints from "../components/Hints.svelte";
  import Menu, { type MenuOption } from "../components/Menu.svelte";
  import { clock as clockOf } from "../format";
  import { onAction, onContinue, onMedia, onMenu, startInput, type Action } from "../input";
  import { clock } from "../media.svelte";
  import { duration } from "../motion";
  import { DESIGNED_VOLUME, settings } from "../settings.svelte";
  import { film, trackName, type FilmState, type Programme, type Tracks } from "./film";

  // avalon's window over a film (src-tauri/src/film). Only the film is seen
  // until something is pressed: then its name is on top and its timeline along
  // the foot for a moment, and while it is paused.
  //
  // A or X pauses, left and right go ten seconds back and on, the bumpers a
  // minute, up and down are the volume, Y goes through the subtitles, the menu
  // button has the rest. B leaves; the film goes on from there the next time.

  const SEEK_S = 10;
  const FAR_S = 60;
  const VOLUME_STEP = 0.05;
  const DELAY_STEP_S = 0.25;
  const BAR_MS = 3500;
  const NOTE_MS = 2500;
  /** Held, a seek is told to the engine this often; it shows at once. */
  const SEEK_EVERY_MS = 220;
  /** After this the engine's own word counts again. */
  const SEEK_SETTLES_MS = 900;
  /** A file that says nothing for this long is not going to. */
  const GIVE_UP_MS = 20_000;
  const NEXT_AFTER_S = 8;

  /** This window's own, so it never writes over avalon's settings. */
  const VOLUME_KEY = "avalon.film";
  let volume = $state(readVolume());

  function readVolume(): number {
    const saved = Number.parseFloat(localStorage.getItem(VOLUME_KEY) ?? "");
    return saved >= 0 && saved <= 1 ? saved : 1;
  }

  /** The window covers everything: going in, and going out. */
  let covered = $state(false);
  let leaving = $state(false);
  /** Which opening this is: what is left of an earlier one does nothing. */
  let opening = 0;
  let programme = $state.raw<Programme | null>(null);
  let at = $state(0);
  let told = $state.raw<FilmState | null>(null);
  let bar = $state(false);
  let loudness = $state(false);
  let menu = $state<"main" | "audio" | "subtitles" | null>(null);
  let delay = $state(0);
  let note = $state<string | null>(null);
  /** The film is over: the next one comes in this many seconds. */
  let coming = $state<number | null>(null);
  /** Where a seek is going, until the engine is there. */
  let target = $state<number | null>(null);
  let now = $state(Date.now());

  const showing = $derived(programme?.films[at] ?? null);
  const next = $derived(programme?.films[at + 1] ?? null);
  const paused = $derived(told?.phase === "paused");
  const position = $derived(target ?? told?.position ?? 0);
  const length = $derived(told?.duration ?? 0);
  const barShows = $derived((bar || paused) && !covered && coming === null && menu === null);

  const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

  async function open(asked: Programme) {
    leaving = false;
    programme = asked;
    at = asked.at;
    covered = true;
    await wait(duration.screen);
    begin(asked.anew);
  }

  /** The film at `at`, behind the cover. */
  async function begin(anew: boolean) {
    const mine = ++opening;
    const { path } = programme!.films[at];
    told = target = coming = menu = null;
    delay = 0;
    try {
      await film.begin(path, anew, volume * settings.volume);
    } catch (cause) {
      if (mine === opening) giveUp(String(cause));
      return;
    }
    setTimeout(() => mine === opening && covered && giveUp("This file does not play"), GIVE_UP_MS);
  }

  async function giveUp(why: string) {
    note = why;
    await wait(NOTE_MS);
    leave();
  }

  async function leave() {
    if (leaving) return;
    leaving = true;
    const mine = ++opening;
    cue("leave");
    menu = coming = null;
    covered = true;
    await wait(duration.screen);
    await film.end();
    told = null;
    covered = false;
    await wait(duration.screen);
    // Asked for another meanwhile: it stays.
    if (mine === opening) await film.hide();
  }

  async function goTo(index: number) {
    covered = true;
    coming = null;
    await wait(duration.screen);
    at = index;
    // One already seen is seen from its beginning again.
    begin(false);
  }

  function hear(state: FilmState) {
    if (leaving || state.path !== showing?.path) return;
    told = state;
    if (covered && state.phase === "playing") {
      covered = false;
      showBar();
    }
    if (state.phase === "failed") giveUp("This file does not play");
    if (state.phase === "ended") {
      if (next) coming = NEXT_AFTER_S;
      else leave();
    }
  }

  $effect(() => {
    if (coming === null) return;
    if (coming <= 0) return void goTo(at + 1);
    const tick = setTimeout(() => coming !== null && coming--, 1000);
    return () => clearTimeout(tick);
  });

  $effect(() => {
    if (!note) return;
    const gone = setTimeout(() => (note = null), NOTE_MS);
    return () => clearTimeout(gone);
  });

  let hideBar = 0;
  function showBar() {
    bar = true;
    now = Date.now();
    clearTimeout(hideBar);
    hideBar = window.setTimeout(() => (bar = false), BAR_MS);
  }

  function toggle() {
    if (!told) return;
    showBar();
    film.control({ kind: "pause", value: !paused });
  }

  let seeking = 0;
  let settling = 0;
  function seek(by: number) {
    if (!length) return cue("bump");
    showBar();
    target = Math.min(Math.max(position + by, 0), Math.max(length - 2, 0));
    if (!seeking) {
      seeking = window.setTimeout(() => {
        seeking = 0;
        if (target !== null) film.control({ kind: "seek", value: target });
      }, SEEK_EVERY_MS);
    }
    clearTimeout(settling);
    settling = window.setTimeout(() => (target = null), SEEK_EVERY_MS + SEEK_SETTLES_MS);
  }

  let hideLoudness = 0;
  function louder(by: number) {
    const level = Math.round((volume + by) * 100) / 100;
    loudness = true;
    clearTimeout(hideLoudness);
    hideLoudness = window.setTimeout(() => (loudness = false), BAR_MS);
    if (level < 0 || level > 1) return cue("bump");
    volume = level;
    localStorage.setItem(VOLUME_KEY, String(level));
  }
  $effect(() => {
    film.control({ kind: "volume", value: volume * settings.volume });
  });

  function chooseSubtitles(id: number) {
    const track = told?.subtitles.all.find((track) => track.id === id);
    film.control({ kind: "subtitles", value: id });
    if (told) told = { ...told, subtitles: { ...told.subtitles, chosen: id } };
    note = track ? `Subtitles: ${trackName(track.name)}` : "Subtitles off";
  }

  /** Y: each of them in turn, then none. */
  function turnSubtitles() {
    if (menu || covered || !told) return cue("bump");
    const { chosen, all } = told.subtitles;
    if (all.length === 0) {
      note = "This film has no subtitles";
      return cue("bump");
    }
    cue("move");
    const index = all.findIndex((track) => track.id === chosen);
    chooseSubtitles(all[index + 1]?.id ?? -1);
  }

  $effect(() => {
    if (!menu) return onAction(handle);
  });

  function handle(action: Action) {
    if (action === "back") {
      cue(null);
      return void leave();
    }
    if (coming !== null) {
      if (action !== "confirm") return cue("bump");
      return void goTo(at + 1);
    }
    cue(null);
    if (covered || leaving) return;
    switch (action) {
      case "confirm":
      case "pause":
        return toggle();
      case "left":
      case "right":
        return seek(action === "left" ? -SEEK_S : SEEK_S);
      case "previous":
      case "next":
        return seek(action === "previous" ? -FAR_S : FAR_S);
      case "up":
      case "down":
        return louder(action === "up" ? VOLUME_STEP : -VOLUME_STEP);
      case "options":
        return openMenu();
    }
  }

  function openMenu() {
    if (menu || covered || leaving || coming !== null) return;
    cue("menuOpen");
    menu = "main";
  }

  const ICONS = {
    subtitles: "M3 5.5h18v13H3zM6.5 12h5M14 12h3.5M6.5 15h3M12 15h5.5",
    audio: "M4 9h4l5-4v14l-5-4H4zM16.5 9a4 4 0 0 1 0 6M19 6.5a7.5 7.5 0 0 1 0 11",
    later: "M4 12h15M13 6l6 6-6 6",
    earlier: "M20 12H5M11 6l-6 6 6 6",
    next: "M5 5l10.5 7L5 19zM19 5v14",
    anew: "M4 5v5h5M4.5 10a8 8 0 1 1-.5 4",
    leave: "M5 5l14 14M19 5L5 19",
    chosen: "M4 12.5l5 5L20 6.5",
    none: "M5 12h14",
  };

  function closeMenu() {
    cue("menuClose");
    menu = null;
  }

  /** From the menu, which closes first. */
  const then = (task: () => void) => () => {
    closeMenu();
    task();
  };

  function shift(by: number) {
    cue("move");
    delay = Math.round((delay + by) * 100) / 100;
    film.control({ kind: "subtitleDelay", value: delay });
  }

  const delayed = $derived(delay === 0 ? "" : ` (${delay > 0 ? "+" : "−"}${Math.abs(delay)} s)`);

  const options = $derived.by((): MenuOption[] => [
    ...(told && told.subtitles.all.length > 0 ? [{ label: "Subtitles", icon: ICONS.subtitles, run: () => (menu = "subtitles") }] : []),
    ...(told && told.audio.all.length > 1 ? [{ label: "Language", icon: ICONS.audio, run: () => (menu = "audio") }] : []),
    ...(next ? [{ label: "Next episode", icon: ICONS.next, run: then(() => goTo(at + 1)) }] : []),
    {
      label: "Start over",
      icon: ICONS.anew,
      run: then(() => {
        film.control({ kind: "seek", value: 0 });
        film.control({ kind: "pause", value: false });
        showBar();
      }),
    },
    { label: "Leave", icon: ICONS.leave, run: then(leave) },
  ]);

  const tracks = ({ chosen, all }: Tracks, choose: (id: number) => void): MenuOption[] =>
    all.map(({ id, name }) => ({ label: trackName(name), icon: id === chosen ? ICONS.chosen : ICONS.none, run: then(() => choose(id)) }));

  const subtitleOptions = (all: Tracks): MenuOption[] => [
    { label: "Off", icon: all.chosen === -1 ? ICONS.chosen : ICONS.none, run: then(() => chooseSubtitles(-1)) },
    ...tracks(all, chooseSubtitles),
    ...(all.chosen === -1
      ? []
      : [
          { label: `Earlier${delay < 0 ? delayed : ""}`, icon: ICONS.earlier, run: () => shift(-DELAY_STEP_S) },
          { label: `Later${delay > 0 ? delayed : ""}`, icon: ICONS.later, run: () => shift(DELAY_STEP_S) },
        ]),
  ];

  $effect(() => setMasterVolume(settings.volume));
  $effect(() => setVolumes(settings.sounds / DESIGNED_VOLUME, 0));

  onMount(() => {
    // Seen through, down to the film.
    document.documentElement.style.background = "transparent";
    document.body.style.background = "transparent";
    const asked = async () => {
      const programme = await film.asked();
      if (programme) open(programme);
    };
    const heard = [listen("film-open", asked), listen<FilmState>("film-state", ({ payload }) => hear(payload))];
    // A window just made was not there to hear it.
    Promise.all(heard).then(asked);
    const closing = getCurrentWindow().onCloseRequested((event) => {
      event.preventDefault();
      leave();
    });
    const toggleMenu = () => (menu ? closeMenu() : openMenu());
    const stops = [startInput(), onMenu(toggleMenu), onMedia(toggleMenu), onContinue(turnSubtitles)];
    return () => {
      stops.forEach((stop) => stop());
      for (const listening of [...heard, closing]) listening.then((stop) => stop());
    };
  });
</script>

{#if showing}
  <!-- Both stay in the page and only fade: nothing is built while the film plays. -->
  <div class="bar" class:shown={barShows}>
    <header>
      <div>
        <h1>{showing.title}</h1>
        <p>{showing.line}</p>
      </div>
      <span class="clock">{clockOf(new Date(now), settings.clock24)}</span>
    </header>
    <footer>
      <div class="line"><div class="played" style:transform="scaleX({length ? position / length : 0})"></div></div>
      <div class="times">
        <svg viewBox="0 0 24 24" aria-label={paused ? "Paused" : "Playing"}>
          <path d={paused ? "M6.5 4.5h4v15h-4zM13.5 4.5h4v15h-4z" : "M7 4l13 8-13 8z"} />
        </svg>
        <span>{clock(position)}</span>
        {#if length > 0}
          <span class="dim">{clock(length)}</span>
          <span class="dim">Ends at {clockOf(new Date(now + (length - position) * 1000), settings.clock24)}</span>
        {/if}
        <div class="hints">
          <Hints
            hints={[
              { button: "confirm", label: paused ? "Play" : "Pause" },
              { button: "move", label: "Seek" },
              { button: "continue", label: "Subtitles" },
              { button: "options", label: "Menu" },
              { button: "back", label: "Leave" },
            ]}
          />
        </div>
      </div>
    </footer>
  </div>
{/if}

<!-- The volume, as in the music player: a line filled as loud as it is. -->
<div class="volume" class:shown={loudness && !covered} aria-label="Volume {Math.round(volume * 100)}%">
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
    {#if volume > 0}
      <path d="M15.5 9a4 4 0 0 1 0 6" />
      {#if volume > 0.5}<path d="M18 6.5a7.5 7.5 0 0 1 0 11" />{/if}
    {:else}
      <path d="M15.5 9.5l5 5M20.5 9.5l-5 5" />
    {/if}
  </svg>
  <div class="level"><div class="fill" style:transform="scaleX({volume})"></div></div>
</div>

{#if menu === "main"}
  <Menu title={showing?.title} {options} onClose={closeMenu} />
{:else if menu === "audio" && told}
  <Menu
    title="Language"
    options={tracks(told.audio, (id) => film.control({ kind: "audio", value: id }))}
    start={Math.max(told.audio.all.findIndex(({ id }) => id === told?.audio.chosen), 0)}
    onClose={closeMenu}
  />
{:else if menu === "subtitles" && told}
  <Menu
    title="Subtitles"
    options={subtitleOptions(told.subtitles)}
    start={told.subtitles.all.findIndex(({ id }) => id === told?.subtitles.chosen) + 1}
    onClose={closeMenu}
  />
{/if}

{#if coming !== null && next}
  <div class="next" transition:fade={{ duration: duration.element }}>
    <p>Next in {coming}</p>
    <h2>{next.title}</h2>
    <p>{next.line}</p>
    <Hints
      hints={[
        { button: "confirm", label: "Play now" },
        { button: "back", label: "Leave" },
      ]}
    />
  </div>
{/if}

{#if covered}
  <div class="cover" transition:fade={{ duration: duration.screen, easing: cubicOut }}>
    {#if !leaving && showing}
      <h2>{showing.title}</h2>
      <p>{showing.line}</p>
      <div class="coming"></div>
    {/if}
  </div>
{/if}

{#if note}
  <p class="note" transition:fade={{ duration: duration.micro }}>{note}</p>
{/if}

<style>
  .bar {
    position: fixed;
    inset: 0;
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .bar.shown,
  .volume.shown {
    opacity: 1;
  }

  header,
  footer {
    position: absolute;
    left: 0;
    right: 0;
    padding: 0 var(--edge);
  }

  header {
    top: 0;
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    padding-top: 6vh;
    padding-bottom: 8vh;
    background: linear-gradient(rgb(0 0 0 / 0.75), transparent);
  }

  footer {
    bottom: 0;
    padding-top: 12vh;
    padding-bottom: 5vh;
    background: linear-gradient(transparent, rgb(0 0 0 / 0.85));
  }

  h1,
  h2,
  p {
    margin: 0;
  }

  h1 {
    font-size: 3.6vh;
    font-weight: 600;
  }

  header p {
    margin-top: 0.6vh;
    font-size: 2vh;
    font-weight: 500;
    opacity: 0.75;
  }

  .clock {
    font-size: 2.6vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .line {
    height: 0.6vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.25);
  }

  .played,
  .fill {
    width: 100%;
    height: 100%;
    background: var(--accent);
    transform-origin: 0 50%;
  }

  .times {
    display: flex;
    align-items: center;
    gap: 2vh;
    margin-top: 2vh;
    font-size: 2vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .times svg {
    width: 2.6vh;
    height: 2.6vh;
    fill: var(--text);
  }

  .dim {
    font-weight: 500;
    opacity: 0.7;
  }

  .hints {
    margin-left: auto;
  }

  .volume {
    position: fixed;
    top: 50%;
    right: var(--edge);
    display: flex;
    align-items: center;
    gap: 1.4vh;
    padding: 1.6vh 2.2vh;
    translate: 0 -50%;
    background: rgb(9 12 24 / 0.85);
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .volume svg {
    width: 3vh;
    height: 3vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.6;
  }

  .level {
    width: 20vh;
    height: 0.5vh;
    background: rgb(255 255 255 / 0.2);
  }

  .fill {
    transition: transform var(--motion-micro) var(--ease-out);
  }

  .next,
  .cover {
    position: fixed;
    inset: 0;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 1.6vh;
    background: radial-gradient(circle at 50% 42%, #18203c, #070911 70%);
    text-align: center;
  }

  .next p,
  .cover p {
    font-size: 2.2vh;
    font-weight: 500;
    color: var(--text-dim);
    font-variant-numeric: tabular-nums;
  }

  .next h2,
  .cover h2 {
    max-width: 80vw;
    font-size: 4.4vh;
    font-weight: 600;
  }

  .next :global(.hints) {
    margin-top: 3vh;
  }

  /* A light going along a line while the film comes. */
  .coming {
    width: 34vh;
    height: 0.2vh;
    margin-top: 2vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.12);
  }

  .coming::after {
    content: "";
    display: block;
    width: 35%;
    height: 100%;
    background: linear-gradient(to right, transparent, var(--accent), transparent);
    animation: along 1.5s var(--ease-in-out) infinite;
  }

  @keyframes along {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(290%);
    }
  }

  .note {
    position: fixed;
    bottom: 16vh;
    left: 50%;
    padding: 1.4vh 2.6vh;
    translate: -50% 0;
    background: rgb(9 12 24 / 0.94);
    font-size: 2vh;
    font-weight: 600;
  }
</style>
