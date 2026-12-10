<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import { clock, command, media, positionNow, songName, tagsOf, type Tags } from "../media.svelte";
  import { duration } from "../motion";
  import type { Game } from "../types";
  import ButtonGlyph from "./ButtonGlyph.svelte";
  import Hints from "./Hints.svelte";
  import Progress from "./Progress.svelte";
  import Record from "./Record.svelte";

  // The View button's menu: a short list from the left, for now only the
  // Player. A on it opens it out into a whole player: the turntable, the song,
  // the line of its time (left and right seek), and under it previous,
  // play / pause and next, each with the button that does it.
  interface Props {
    games: Map<string, Game>;
    /** Opened straight into the player (D-pad up from a game). */
    expanded?: boolean;
    onClose: () => void;
  }

  let { games, expanded = false, onClose }: Props = $props();

  /** One step of seeking (s). */
  const SEEK_S = 10;

  // svelte-ignore state_referenced_locally
  let open = $state(expanded);

  const now = $derived(media.now);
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

  $effect(() => onAction(handle));

  function handle(action: Action) {
    if (!open) {
      if (action === "confirm" || action === "right") {
        cue("enter");
        open = true;
      } else if (action === "back") {
        cue("menuClose");
        onClose();
      } else cue("bump");
      return;
    }
    switch (action) {
      case "back":
        cue("leave");
        open = false;
        return;
      case "confirm":
      case "pause":
        if (!now) return cue("bump");
        cue(now.playing ? "toggleOff" : "toggleOn");
        command({ action: now.playing ? "pause" : "resume" });
        return;
      case "previous":
      case "next":
        if (!now) return cue("bump");
        cue("move");
        command({ action });
        return;
      case "left":
      case "right": {
        if (!now?.duration) return cue("bump");
        const position = Math.min(Math.max(positionNow(now) + (action === "left" ? -SEEK_S : SEEK_S), 0), now.duration);
        command({ action: "seek", position });
        return;
      }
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

  // The player opens out under its row: rising a little into place.
  function unfold(_node: Element) {
    return {
      duration: duration.scene,
      easing: cubicOut,
      css: (t: number) => `opacity: ${t}; transform: translateY(${(1 - t) * -3}vh)`,
    };
  }
</script>

<div class="veil" transition:fade={{ duration: duration.element, easing: cubicOut }}></div>
<div class="panel" role="dialog" aria-label="View" transition:slide>
  <ul class="items">
    <li class:focused={!open} class:open>
      <!-- A record seen from above. -->
      <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z" />
      </svg>
      <span class="words">
        <span class="name">Player</span>
        <span class="detail">{now ? title : "Nothing playing"}</span>
      </span>
      <svg class="chevron" viewBox="0 0 24 24" aria-hidden="true"><path d="M9 5l7 7-7 7" /></svg>
    </li>
  </ul>

  {#if open}
    <section class="player" transition:unfold>
      {#if now}
        <div class="deck"><Record {now} {game} /></div>
        <div class="song">
          <span class="title">
            {title}
            {#if now.pinned}
              <svg class="pin" viewBox="0 0 24 24" aria-label="Continues"><path d="M9 3h6l-1 6 3 3v2h-4v7l-1 1-1-1v-7H7v-2l3-3z" /></svg>
            {/if}
          </span>
          <span class="artist">{artist}</span>
        </div>
        <div class="timeline">
          <Progress {now} />
          <div class="times">
            <span>{clock(elapsed)}</span>
            {#if now.duration}<span>{clock(now.duration)}</span>{/if}
          </div>
        </div>
        <div class="controls">
          <div class="control">
            <svg viewBox="0 0 24 24" aria-label="Previous"><path d="M5 5h2.5v14H5zM19 5v14L8.5 12z" /></svg>
            <ButtonGlyph button="previous" />
          </div>
          <div class="control main">
            <svg viewBox="0 0 24 24" aria-label={now.playing ? "Pause" : "Play"}>
              {#if now.playing}
                <path d="M6.5 4.5h4v15h-4zM13.5 4.5h4v15h-4z" />
              {:else}
                <path d="M7 4l13 8-13 8z" />
              {/if}
            </svg>
            <ButtonGlyph button="pause" />
          </div>
          <div class="control">
            <svg viewBox="0 0 24 24" aria-label="Next"><path d="M16.5 5H19v14h-2.5zM5 5v14l10.5-7z" /></svg>
            <ButtonGlyph button="next" />
          </div>
        </div>
      {:else}
        <p class="quiet">Nothing playing. Choose a game with music on Home.</p>
      {/if}
    </section>
  {/if}

  <footer>
    <Hints
      hints={open
        ? [
            ...(now
              ? [
                  { button: "move" as const, label: "Seek" },
                  { button: "continue" as const, label: now.pinned && now.playing ? "Pause" : "Continue" },
                ]
              : []),
            { button: "back", label: "Back" },
          ]
        : [
            { button: "confirm", label: "Open" },
            { button: "back", label: "Close" },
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
    width: max(30vw, 54vh);
    padding: 7vh 4.5vh 4.5vh var(--edge);
    background: linear-gradient(to right, rgb(5 7 14 / 0.97), rgb(5 7 14 / 0.9));
    box-shadow: 1vh 0 6vh rgb(0 0 0 / 0.5);
    will-change: transform;
  }

  .items {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* The chosen row is a white bar, like the options in a menu. */
  li {
    display: flex;
    align-items: center;
    gap: 1.8vh;
    height: 8vh;
    padding: 0 2vh;
    transition:
      background-color var(--motion-micro) var(--ease-out),
      color var(--motion-micro) var(--ease-out);
  }

  li.focused {
    background: var(--accent);
    color: #000;
  }

  .icon {
    flex: none;
    width: 3.2vh;
    height: 3.2vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
  }

  .words {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 0.3vh;
    min-width: 0;
  }

  .name {
    font-size: 2.4vh;
    font-weight: 700;
  }

  .detail {
    overflow: hidden;
    font-size: 1.6vh;
    font-weight: 500;
    white-space: nowrap;
    text-overflow: ellipsis;
    opacity: 0.65;
  }

  .chevron {
    flex: none;
    width: 2.2vh;
    height: 2.2vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.2;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .open .chevron {
    transform: rotate(90deg);
  }

  .player {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2.6vh;
    margin-top: 4vh;
  }

  .deck {
    --size: 24vh;
    /* The record in the middle; its arm reaches out on the right. */
    margin-left: 6vh;
  }

  .song {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.6vh;
    max-width: 100%;
    text-align: center;
  }

  .title {
    display: flex;
    align-items: center;
    gap: 1vh;
    font-size: 2.8vh;
    font-weight: 700;
  }

  .pin {
    flex: none;
    width: 2.2vh;
    height: 2.2vh;
    fill: var(--text);
  }

  .artist {
    font-size: 2vh;
    font-weight: 500;
    opacity: 0.75;
  }

  .timeline {
    align-self: stretch;
    --dot: 1.4vh;
    --line: 0.4vh;
  }

  .times {
    display: flex;
    justify-content: space-between;
    margin-top: 0.8vh;
    font-size: 1.6vh;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    opacity: 0.7;
  }

  .controls {
    display: flex;
    align-items: flex-start;
    gap: 6vh;
  }

  .control {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1.4vh;
    font-size: 1.8vh;
  }

  .control > svg {
    width: 4vh;
    height: 4vh;
    fill: var(--text);
  }

  .control.main > svg {
    width: 5.6vh;
    height: 5.6vh;
  }

  .quiet {
    margin: 0;
    font-size: 2vh;
    opacity: 0.6;
  }

  footer {
    margin-top: auto;
  }

  footer :global(.hints) {
    flex-wrap: wrap;
    row-gap: 1.2vh;
  }
</style>
