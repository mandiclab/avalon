<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { say } from "../lang";
  import { clock, heard, positionNow, songName, tagsOf, type NowPlaying, type Tags } from "../media.svelte";
  import { duration } from "../motion";
  import { settings } from "../settings.svelte";
  import type { Game } from "../types";
  import ButtonGlyph from "./ButtonGlyph.svelte";
  import Progress from "./Progress.svelte";
  import Record from "./Record.svelte";

  // The music in the View menu: a small widget (the sleeve and the record, the
  // song, its line, its buttons) that opens out into a whole player: the record
  // bigger, the time line, and previous, play / pause and next with the buttons
  // that do them, the player's volume under those.
  interface Props {
    now: NowPlaying;
    game: Game | undefined;
    open: boolean;
    focused: boolean;
    /** The music was on before the menu was: its gramophone is there as it is, the
        record turning and the needle on its groove. Music that starts later comes in. */
    settled: boolean;
  }

  let { now, game, open, focused, settled }: Props = $props();
  const asItIs = untrack(() => settled);

  let tags = $state<Tags | undefined>();
  const file = $derived(now.file);
  $effect(() => {
    tags = undefined;
    let current = true;
    tagsOf(file).then((read) => current && (tags = read));
    return () => (current = false);
  });
  const title = $derived(now.title ?? songName(now.file, tags));
  const artist = $derived((now.title ? null : tags?.artist) ?? game?.title ?? "");

  // The times under the line tick each second while it plays.
  let tick = $state(0);
  $effect(() => {
    if (!now.playing) return;
    const timer = setInterval(() => tick++, 1000);
    return () => clearInterval(timer);
  });
  const elapsed = $derived.by(() => {
    void tick;
    return positionNow(now);
  });

  const controls: { previous?: Element; pause?: Element; next?: Element } = $state({
    previous: undefined,
    pause: undefined,
    next: undefined,
  });
  /** A button of the player, pressed in a little as the controller's is. */
  export function press(control: "previous" | "pause" | "next") {
    controls[control]?.animate(
      [{ transform: "scale(1)" }, { transform: "scale(0.9)", offset: 0.3 }, { transform: "scale(1)" }],
      { duration: 240, easing: "ease-out" },
    );
  }

  const crossfade = { duration: duration.element, easing: cubicOut };
</script>

<section class="player" class:open class:focused={focused && !open}>
  <div class="deck"><Record {now} {game} {tags} settled={asItIs} /></div>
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
</section>

<style>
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
</style>
