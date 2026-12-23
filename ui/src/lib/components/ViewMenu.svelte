<script lang="ts" module>
  /** Where the menu's strips go. */
  export type Destination = "search" | "home" | "library" | "browser" | "media" | "wishlist" | "trophies" | "downloads" | "settings";
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import { batteryWatch } from "../batteries.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { clock, command, heard, media, positionNow, setVolume, songName, tagsOf, type Tags } from "../media.svelte";
  import { duration } from "../motion";
  import { settings } from "../settings.svelte";
  import { EXIT, POWER, RESTART, SLEEP } from "../shapes";
  import type { GoingAway } from "../stage.svelte";
  import type { Game } from "../types";
  import Batteries from "./Batteries.svelte";
  import ButtonGlyph from "./ButtonGlyph.svelte";
  import Hints from "./Hints.svelte";
  import PlaceIcon from "./PlaceIcon.svelte";
  import Progress from "./Progress.svelte";
  import Record from "./Record.svelte";

  // The View button's menu, from the left: on top the player as a small
  // widget (the sleeve and the record, the song, its line, its buttons), and
  // under it strips to the search and straight to avalon's main places, and under those the way
  // out: the computer asleep or restarted, avalon left, the computer off. A on the player opens it
  // out into a whole player: the record bigger, the time line (left and right
  // seek), the volume under the buttons (up and down), and previous, play /
  // pause and next with the buttons that do them.
  // X, the bumpers and Y work on the music wherever the cursor is. In its corner
  // is how full the controllers are.
  interface Props {
    games: Map<string, Game>;
    onTravel: (to: Destination) => void;
    /** Out of avalon, or the computer off: the same goodbye as the main menu's. */
    onPower: (next: GoingAway) => void;
    onSleep: () => void;
    onClose: () => void;
  }

  let { games, onTravel, onPower, onSleep, onClose }: Props = $props();

  /** One step of seeking (s), and of the volume. */
  const SEEK_S = 10;
  const VOLUME_STEP = 0.1;
  const PLACES: { to: Destination; place: Destination; name: string }[] = [
    { to: "search", place: "search", name: say.places.search },
    { to: "home", place: "home", name: say.places.home },
    { to: "library", place: "library", name: say.places.library },
    { to: "browser", place: "browser", name: say.places.browser },
    { to: "media", place: "media", name: say.places.media },
    { to: "wishlist", place: "wishlist", name: say.places.wishlist },
    { to: "trophies", place: "trophies", name: say.places.trophies },
    { to: "downloads", place: "downloads", name: say.places.downloads },
    { to: "settings", place: "settings", name: say.places.settings },
  ];
  // Exit avalon last but one: two presses up from where the menu opens.
  const POWER_OFF: { next: GoingAway | "sleep"; icon: string; name: string }[] = [
    { next: "sleep", icon: SLEEP, name: say.power.sleep },
    { next: "restart", icon: RESTART, name: say.power.restart },
    { next: "exit", icon: EXIT, name: say.power.exit },
    { next: "shutdown", icon: POWER, name: say.power.shutdown },
  ];

  let open = $state(false);
  /** 0 the player (chosen as the menu opens), then the places, then the way out. */
  let focus = $state(0);

  const batteries = batteryWatch();
  const now = $derived(media.now);
  // Music already on as the menu opens: its gramophone is there as it is, the
  // record turning and the needle on its groove. Music that starts later comes in.
  let settled = $state(untrack(() => media.now !== null));
  $effect(() => {
    if (!now) settled = false;
  });
  const game = $derived(now?.game ? games.get(now.game) : undefined);
  let tags = $state<Tags | undefined>();
  const file = $derived(now?.file ?? null);
  $effect(() => {
    tags = undefined;
    if (!file) return;
    let current = true;
    tagsOf(file).then((read) => current && (tags = read));
    return () => (current = false);
  });
  const title = $derived(now ? (now.title ?? songName(now.file, tags)) : "");
  const artist = $derived(now ? ((now.title ? null : tags?.artist) ?? game?.title ?? "") : "");

  // The times under the line tick each second while it plays.
  let tick = $state(0);
  $effect(() => {
    if (!now?.playing) return;
    const timer = setInterval(() => tick++, 1000);
    return () => clearInterval(timer);
  });
  const elapsed = $derived.by(() => {
    void tick;
    return now ? positionNow(now) : 0;
  });

  // The player's buttons, pressed in a little as their button is.
  const controls: { previous?: Element; pause?: Element; next?: Element } = $state({
    previous: undefined,
    pause: undefined,
    next: undefined,
  });
  function press(control: keyof typeof controls) {
    controls[control]?.animate(
      [{ transform: "scale(1)" }, { transform: "scale(0.9)", offset: 0.3 }, { transform: "scale(1)" }],
      { duration: 240, easing: "ease-out" },
    );
  }

  $effect(() => onAction(handle));

  function handle(action: Action) {
    // The music, from anywhere in the menu.
    if (action === "pause" || action === "previous" || action === "next" || (open && action === "confirm")) {
      if (!now) return cue("bump");
      if (action === "previous" || action === "next") {
        cue("move");
        press(action);
        command({ action });
      } else {
        cue(heard(now) ? "toggleOff" : "toggleOn");
        press("pause");
        command({ action: heard(now) ? "pause" : "resume" });
      }
      return;
    }
    if (open) {
      if (action === "back") {
        cue("leave");
        open = false;
      } else if ((action === "left" || action === "right") && now?.duration) {
        const position = positionNow(now) + (action === "left" ? -SEEK_S : SEEK_S);
        command({ action: "seek", position: Math.min(Math.max(position, 0), now.duration) });
      } else if (action === "up" || action === "down") {
        const level = Math.round((settings.player + (action === "up" ? VOLUME_STEP : -VOLUME_STEP)) * 10) / 10;
        if (level < 0 || level > 1) return cue("bump");
        cue("move");
        setVolume(level);
      } else cue("bump");
      return;
    }
    switch (action) {
      case "up":
      case "down": {
        // Round and round: up from the top is the way out, two presses from leaving.
        const count = 1 + PLACES.length + POWER_OFF.length;
        cue("move");
        focus = (focus + (action === "up" ? -1 : 1) + count) % count;
        return;
      }
      case "confirm":
        if (focus > PLACES.length) {
          const { next } = POWER_OFF[focus - 1 - PLACES.length];
          return next === "sleep" ? onSleep() : onPower(next);
        }
        if (focus > 0) return onTravel(PLACES[focus - 1].to);
        if (!now) return cue("bump");
        cue("enter");
        open = true;
        return;
      case "back":
        cue("menuClose");
        onClose();
        return;
      default:
        cue("bump");
    }
  }

  // The panel comes in from the left edge and goes back the same way.
  function slide(_node: Element) {
    return {
      duration: duration.scene,
      easing: cubicOut,
      css: (t: number) => `transform: translateX(${(t - 1) * 100}%)`,
    };
  }

  const crossfade = { duration: duration.element, easing: cubicOut };
</script>

<div class="veil" transition:fade={{ duration: duration.element, easing: cubicOut }}></div>
<div class="panel" role="dialog" aria-label={say.common.view} transition:slide>
  <div class="batteries"><Batteries batteries={batteries.all} /></div>
  <section class="player" class:open class:focused={focus === 0 && !open} class:quiet={!now}>
    {#if now}
      <div class="deck"><Record {now} {game} {tags} {settled} /></div>
      <!-- The volume, under the buttons in the whole player: a line filled as loud as it is. -->
      <div class="volume" aria-label={say.common.volumeAt(Math.round(settings.player * 100))}>
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path class="speaker" d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
          {#if settings.player > 0}
            <path d="M15.5 9a4 4 0 0 1 0 6" />
            {#if settings.player > 0.5}<path d="M18 6.5a7.5 7.5 0 0 1 0 11" />{/if}
          {:else}
            <path d="M15.5 9.5l5 5M20.5 9.5l-5 5" />
          {/if}
        </svg>
        <div class="level"><div class="fill" style:transform="scaleX({settings.player})"></div></div>
      </div>
      {#key open}
        <div class="song" in:fade={crossfade} out:fade={{ duration: duration.micro }}>
          <span class="title">{title}</span>
          <span class="artist">{artist}</span>
        </div>
      {/key}
      <div class="timeline">
        <Progress {now} />
        <div class="times">
          <span>{clock(elapsed)}</span>
          {#if now.duration}<span>{clock(now.duration)}</span>{/if}
        </div>
      </div>
      <div class="controls">
        <div class="control">
          <span class="symbol">
            <svg bind:this={controls.previous} viewBox="0 0 24 24" aria-label={say.viewMenu.previous}>
              <path d="M5 5h2.5v14H5zM19 5v14L8.5 12z" />
            </svg>
          </span>
          <span class="button"><ButtonGlyph button="previous" /></span>
        </div>
        <div class="control main">
          <span class="symbol">
            <svg bind:this={controls.pause} viewBox="0 0 24 24" aria-label={heard(now) ? say.viewMenu.pause : say.viewMenu.play}>
              {#if heard(now)}
                <path d="M6.5 4.5h4v15h-4zM13.5 4.5h4v15h-4z" />
              {:else}
                <path d="M7 4l13 8-13 8z" />
              {/if}
            </svg>
          </span>
          <span class="button"><ButtonGlyph button="pause" /></span>
        </div>
        <div class="control">
          <span class="symbol">
            <svg bind:this={controls.next} viewBox="0 0 24 24" aria-label={say.viewMenu.next}>
              <path d="M16.5 5H19v14h-2.5zM5 5v14l10.5-7z" />
            </svg>
          </span>
          <span class="button"><ButtonGlyph button="next" /></span>
        </div>
      </div>
    {:else}
      <p class="nothing">{say.viewMenu.nothing}</p>
    {/if}
  </section>

  <ul class="places" class:away={open}>
    {#each PLACES as { to, place, name }, i (to)}
      <li class:focused={focus === i + 1}>
        <span class="icon"><PlaceIcon {place} /></span>
        {name}
      </li>
    {/each}
    {#each POWER_OFF as { next, icon, name }, i (next)}
      <li class:focused={focus === PLACES.length + 1 + i} class:first={i === 0}>
        <svg class="icon line" viewBox="0 0 24 24" aria-hidden="true"><path d={icon} /></svg>
        {name}
      </li>
    {/each}
  </ul>

  <footer>
    <Hints
      hints={open
        ? [
            { button: "move", label: say.viewMenu.seek },
            { button: "volume", label: say.common.volume },
            { button: "continue", label: now?.pinned && heard(now) ? say.viewMenu.pause : say.viewMenu.goOn },
            { button: "back", label: say.common.back },
          ]
        : [
            { button: "confirm", label: focus === 0 ? say.common.open : focus > PLACES.length ? say.common.select : say.viewMenu.go },
            { button: "back", label: say.common.close },
          ]}
    />
  </footer>
</div>

<style>
  .veil {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.5);
  }

  .panel {
    position: fixed;
    top: 0;
    bottom: 0;
    left: 0;
    display: flex;
    flex-direction: column;
    gap: 2.4vh;
    width: max(30vw, 54vh);
    padding: 7vh 4.5vh 4.5vh var(--edge);
    overflow: hidden;
    background: linear-gradient(to right, rgb(5 7 14 / 0.97), rgb(5 7 14 / 0.9));
    box-shadow: 1vh 0 6vh rgb(0 0 0 / 0.5);
    will-change: transform;
  }

  .batteries {
    position: absolute;
    top: 2.8vh;
    right: 4.5vh;
  }

  /* The player: a widget that opens out in place. Everything in it is laid
     out for both sizes; the record moves and scales between them. */
  .player {
    position: relative;
    flex: none;
    height: 18vh;
    container-type: inline-size;
    background: rgb(255 255 255 / 0.06);
    outline: 0.3vh solid transparent;
    transition:
      height var(--motion-element) var(--ease-out),
      outline-color var(--motion-micro) var(--ease-out);
  }

  .player.open {
    height: 54vh;
  }

  .player.quiet {
    height: auto;
  }

  .player.focused {
    outline-color: var(--accent);
  }

  .deck {
    --size: 16vh;
    position: absolute;
    top: 0;
    left: 0;
    transform-origin: 0 0;
    transform: translate(2vh, 2vh) scale(0.44);
    transition: transform var(--motion-element) var(--ease-out);
  }

  .open .deck {
    transform: translate(calc(50cqw - 16vh), 2.5vh) scale(1);
  }

  /* Only in the whole player, under its buttons. */
  .volume {
    position: absolute;
    top: 48.4vh;
    left: 50%;
    display: flex;
    align-items: center;
    gap: 1.2vh;
    translate: -50% 0;
    opacity: 0;
    visibility: hidden;
    transition:
      opacity var(--motion-micro) var(--ease-out),
      visibility 0s linear var(--motion-micro);
  }

  .open .volume {
    opacity: 1;
    visibility: visible;
    transition:
      opacity var(--motion-element) var(--ease-out) 120ms,
      visibility 0s;
  }

  .level {
    width: 16vh;
    height: 0.4vh;
    background: rgb(255 255 255 / 0.2);
  }

  .fill {
    width: 100%;
    height: 100%;
    background: var(--text);
    transform-origin: 0 50%;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .volume svg {
    width: 2.6vh;
    height: 2.6vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .song {
    position: absolute;
    top: 2.4vh;
    left: 18vh;
    right: 2vh;
    display: flex;
    flex-direction: column;
    gap: 0.4vh;
    min-width: 0;
  }

  .open .song {
    top: 21vh;
    left: 3vh;
    right: 3vh;
    align-items: center;
    text-align: center;
  }

  .title,
  .artist {
    max-width: 100%;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .title {
    font-size: 2.1vh;
    font-weight: 700;
  }

  .artist {
    font-size: 1.6vh;
    font-weight: 500;
    opacity: 0.7;
  }

  .open .title {
    font-size: 2.8vh;
  }

  .open .artist {
    font-size: 2vh;
  }

  .timeline {
    position: absolute;
    top: 10.6vh;
    left: 2vh;
    right: 2vh;
    --dot: 1.1vh;
    --line: 0.3vh;
    transform-origin: 50% 0;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .open .timeline {
    transform: translateY(18vh);
  }

  .times {
    display: flex;
    justify-content: space-between;
    margin-top: 0.7vh;
    font-size: 1.4vh;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    opacity: 0.7;
  }

  /* Small and without their buttons in the widget; big with them, opened. */
  .controls {
    position: absolute;
    top: 13.6vh;
    left: 0;
    right: 0;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    gap: 5vh;
    transform-origin: 50% 0;
    transform: scale(0.5);
    transition: transform var(--motion-element) var(--ease-out);
  }

  .open .controls {
    transform: translateY(21.5vh);
  }

  .control {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1.4vh;
    font-size: 1.8vh;
  }

  /* Every symbol in a box as tall as the biggest, so all sit on one middle line. */
  .symbol {
    display: grid;
    place-items: center;
    height: 6vh;
  }

  .symbol > svg {
    width: 4.4vh;
    height: 4.4vh;
    fill: var(--text);
  }

  .main .symbol > svg {
    width: 6vh;
    height: 6vh;
  }

  /* The buttons that do them only in the whole player, not in the widget. */
  .button {
    display: flex;
    opacity: 0;
    visibility: hidden;
    transition:
      opacity var(--motion-micro) var(--ease-out),
      visibility 0s linear var(--motion-micro);
  }

  .open .button {
    opacity: 1;
    visibility: visible;
    transition:
      opacity var(--motion-micro) var(--ease-out) 120ms,
      visibility 0s;
  }

  .nothing {
    margin: 0;
    padding: 2.4vh 2vh;
    font-size: 1.9vh;
    opacity: 0.65;
  }

  /* Strips to the main places; they make way while the player is open. */
  .places {
    /* Under the opened player they may run past the bottom: hidden there, they make no room. */
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5vh;
    margin: 0;
    padding: 0;
    list-style: none;
    transition:
      opacity var(--motion-element) var(--ease-out),
      transform var(--motion-element) var(--ease-out);
  }

  .places.away {
    opacity: 0;
    transform: translateY(4vh);
  }

  li {
    display: flex;
    align-items: center;
    gap: 1.8vh;
    height: 4.5vh;
    padding: 0 2vh;
    font-size: 2.1vh;
    font-weight: 700;
    background: rgb(255 255 255 / 0.04);
    outline: 0.3vh solid transparent;
    transition:
      background-color var(--motion-micro) var(--ease-out),
      outline-color var(--motion-micro) var(--ease-out);
  }

  li.focused {
    background: var(--glass-chosen);
    outline-color: var(--accent);
  }

  .icon {
    width: 2.8vh;
    height: 2.8vh;
    --stroke: 1.4;
  }

  /* The way out stands apart from the places. */
  li.first {
    margin-top: 1.7vh;
  }

  .line {
    fill: none;
    stroke: var(--text);
    stroke-width: var(--stroke);
    stroke-linejoin: miter;
  }

  footer {
    margin-top: auto;
  }

  footer :global(.hints) {
    flex-wrap: wrap;
    row-gap: 1.2vh;
  }
</style>
