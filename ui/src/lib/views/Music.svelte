<script lang="ts">
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import SongCover from "../components/SongCover.svelte";
  import { imageSources } from "../api";
  import { onAction, onLoudness, type Action } from "../input";
  import { say } from "../lang";
  import { clock, loudnessOf, positionNow, setVolume, songName, tagsOf, type Tags } from "../media.svelte";
  import Rows from "../media/Rows.svelte";
  import type { Repeat } from "../media/songs.svelte";
  import { duration } from "../motion";
  import { cliffOf } from "../player/cliffs.svelte";
  import Elapsed from "../player/Elapsed.svelte";
  import { lightOf, PLAIN, type Colour } from "../player/light";
  import Quality from "../player/Quality.svelte";
  import { gradeOf, wordOf } from "../player/quality";
  import Room from "../player/Room.svelte";
  import Seek from "../player/Seek.svelte";
  import SongRow from "../player/SongRow.svelte";
  import { openPlayers, SIGNS, type Player } from "../players.svelte";
  import { settings } from "../settings.svelte";
  import { stage } from "../stage.svelte";
  import type { Game } from "../types";

  // The whole player: the cover, large, with the song's name under it, the list
  // it is from, how far it is across the whole screen, and the buttons. The room
  // around it is lit by the cover. For the user's songs, and for a game's music.
  interface Props {
    which: Player["id"];
    games: Map<string, Game>;
    /** A menu is open over it. */
    covered: boolean;
    onBack: () => void;
  }

  let { which, games, covered, onBack }: Props = $props();

  const SEEK_S = 5;
  const VOLUME_STEP = 0.05;
  const ROW_VH = 7.22;
  const ROWS_SEEN = 7;

  const found = $derived(openPlayers().find(({ id }) => id === which));
  // What it showed last stands while it leaves.
  let kept = $state.raw<Player | undefined>();
  $effect.pre(() => {
    if (found?.list) kept = found;
  });
  const player = $derived(found?.list ? found : kept);
  // There is nothing to play any more: its game was left, or none of the songs can be read.
  $effect(() => {
    if (!found?.list) onBack();
  });

  const list = $derived(player?.list);
  const what = $derived(player && "song" in player.what ? player.what : null);
  const file = $derived(what?.song.file);
  const source = $derived(what?.source);
  const game = $derived(what?.song.game ? games.get(what.song.game) : undefined);
  const playing = $derived(player?.playing ?? false);

  let tags = $state<Tags | undefined>();
  $effect(() => {
    tags = undefined;
    if (!file) return;
    let current = true;
    tagsOf(file, source).then((read) => current && (tags = read));
    return () => (current = false);
  });
  const format = $derived((list && list.at >= 0 ? list.song(list.at).format : null) ?? tags?.format);
  const grade = $derived(format && gradeOf(format, file ? cliffOf(file) : null));
  const title = $derived(what && (what.song.title ?? songName(what.song.file, tags)));
  const by = $derived([game ? null : tags?.artist, game?.title ?? tags?.album].filter(Boolean).join(" · "));

  let colour = $state.raw<Colour>(PLAIN);
  $effect(() => {
    if (!tags || !file || !source) return;
    let current = true;
    const pictures = tags.picture ? [source.picture(file), source.picture(file, true)] : game ? imageSources(game.artwork.cover) : [];
    lightOf(pictures).then((light) => current && (colour = light));
    return () => (current = false);
  });

  // The room hides all of the theme.
  $effect(() => {
    stage.filmShows = true;
    return () => (stage.filmShows = false);
  });

  type Part = "shuffle" | "previous" | "play" | "next" | "repeat";
  const parts = $derived<Part[]>([...(player?.shuffle ? ["shuffle" as const] : []), "previous", "play", "next", ...(player?.repeat ? ["repeat" as const] : [])]);
  let zone = $state<"list" | "seek" | "buttons">("buttons");
  let part = $state<Part>("play");
  let row = $state(0);
  /** The one on now is in sight while the cursor is elsewhere. */
  const shownRow = $derived(zone === "list" ? Math.min(row, (list?.count ?? 1) - 1) : Math.max(list?.at ?? 0, 0));

  $effect(() => {
    if (covered) return;
    const stops = [onAction(handle), onLoudness(louder)];
    return () => stops.forEach((stop) => stop());
  });

  const level = $derived(settings[loudnessOf(source ?? null)]);
  function louder(by: 1 | -1) {
    const next = Math.round(Math.min(Math.max(level + by * VOLUME_STEP, 0), 1) * 100) / 100;
    if (next !== level) setVolume(loudnessOf(source ?? null), next);
  }

  function handle(action: Action) {
    if (!player || !list) return action === "back" ? onBack() : undefined;
    switch (action) {
      case "up":
      case "down":
        return step(action === "up" ? -1 : 1);
      case "left":
      case "right":
        return across(action === "left" ? -1 : 1);
      case "confirm":
        if (zone === "list") {
          if (row === list.at) return press("play");
          cue("toggleOn");
          return list.play(row);
        }
        return zone === "seek" ? press("play") : press(part);
      case "pause":
        return press("play");
      case "previous":
      case "next":
        return press(action);
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }

  /** From the list down to the line and the buttons, and up again. */
  function step(by: 1 | -1) {
    if (zone === "buttons") {
      if (by > 0) return cue("bump");
      zone = "seek";
    } else if (zone === "seek") {
      if (by > 0) zone = "buttons";
      else [zone, row] = ["list", Math.max(list!.at, 0)];
    } else if (row + by >= list!.count) zone = "seek";
    else if (row + by < 0) cue("bump");
    else row += by;
  }

  function across(by: 1 | -1) {
    if (zone === "seek") {
      cue(null);
      const { moment } = player!;
      return player!.seek?.(Math.min(Math.max(positionNow(moment) + by * SEEK_S, 0), Math.max((moment.duration ?? Infinity) - 1, 0)));
    }
    if (zone === "list") {
      // However long the list is, the buttons are one step away.
      [zone, part] = ["buttons", "play"];
      return;
    }
    const next = parts[parts.indexOf(part) + by];
    if (!next) return cue("bump");
    part = next;
  }

  const REPEATS: Repeat[] = ["off", "all", "one"];
  const buttons: Partial<Record<Part, Element>> = $state({});

  function press(which: Part) {
    const { shuffle, repeat } = player!;
    buttons[which]?.animate([{ transform: "scale(1)" }, { transform: "scale(0.88)", offset: 0.3 }, { transform: "scale(1)" }], { duration: 240, easing: "ease-out" });
    switch (which) {
      case "play":
        cue(playing ? "toggleOff" : "toggleOn");
        return player!.toggle();
      case "previous":
      case "next":
        cue("move");
        return player![which]?.();
      case "shuffle":
        cue(shuffle!.on ? "toggleOff" : "toggleOn");
        return shuffle!.set(!shuffle!.on);
      case "repeat": {
        const how = REPEATS[(REPEATS.indexOf(repeat!.how) + 1) % REPEATS.length];
        cue(how === "off" ? "toggleOff" : "toggleOn");
        return repeat!.set(how);
      }
    }
  }

  const SHAPES = {
    shuffle: "M3 6.5h4l9 11h5M3 17.5h4l2.6-3.2M13.4 9.7L16 6.5h5M18.5 4L21 6.5 18.5 9M18.5 15l2.5 2.5-2.5 2.5",
    repeat: "M4 11V7h15M16.5 4.5L19 7l-2.5 2.5M20 13v4H5M7.5 19.5L5 17l2.5-2.5",
    previous: "M5 5h2.5v14H5zM19 5v14L8.5 12z",
    next: "M16.5 5H19v14h-2.5zM5 5v14l10.5-7z",
    play: "M7 4l13 8-13 8z",
    pause: "M6.5 4.5h4v15h-4zM13.5 4.5h4v15h-4z",
  };
  const NAMES = $derived<Record<Part, string>>({
    shuffle: say.media.shuffle,
    repeat: say.player.repeats[REPEATS.indexOf(player?.repeat?.how ?? "off")],
    previous: say.viewMenu.previous,
    next: say.viewMenu.next,
    play: playing ? say.viewMenu.pause : say.viewMenu.play,
  });

  const hints = $derived.by((): Hint[] => [
    ...(zone === "seek" ? [{ button: "move" as const, label: say.player.seek }] : []),
    { button: "pause", label: playing ? say.viewMenu.pause : say.viewMenu.play },
    { button: "bumpers", label: say.player.song },
    { button: "loudness", label: say.common.volume },
    { button: "back", label: say.common.back },
  ]);
</script>

<Room {colour} />

<header>
  <h1><svg viewBox="0 0 24 24" aria-hidden="true"><path d={player?.sign ?? SIGNS.music} /></svg>{player?.name}</h1>
  <div class="hints"><Hints {hints} /></div>
</header>

{#if player && what && list}
  <div class="cover"><SongCover now={what.song} {game} {tags} source={what.source} whole /></div>
  <div class="about">
    {#key what.song.file}
      <div class="words" in:fade={{ duration: duration.element }}>
        <h2>{title}</h2>
        <p class="by">{by}</p>
        {#if format && grade}
          <p class="quality"><Quality {grade} />{wordOf(grade)}<span>{format.kind}</span></p>
        {/if}
      </div>
    {/key}
  </div>

  <div class="list">
    <Rows count={list.count} at={shownRow} rowVh={ROW_VH} seen={ROWS_SEEN}>
      {#snippet row(i)}
        <SongRow song={list.song(i)} number={i + 1} source={what.source} on={i !== list.at ? null : playing ? "heard" : "paused"} focused={zone === "list" && i === shownRow} />
      {/snippet}
    </Rows>
  </div>
  <p class="where">
    {[list.name || (list.game ? games.get(list.game)?.title : ""), say.player.of(list.at + 1, list.count)].filter(Boolean).join(" · ")}
  </p>

  <div class="line"><Seek now={player.moment} focused={zone === "seek"} /></div>

  <div class="bottom">
    <p class="time">
      <Elapsed now={player.moment} />{#if player.moment.duration}<span>&nbsp;/ {clock(player.moment.duration)}</span>{/if}
    </p>
    <div class="buttons">
      {#each parts as one (one)}
        {@const drawn = one === "shuffle" || one === "repeat"}
        {@const on = one === "shuffle" ? player.shuffle!.on : one === "repeat" ? player.repeat!.how !== "off" : true}
        <span class="button {one}" class:drawn class:off={!on} class:focused={zone === "buttons" && one === part} role="img" aria-label={NAMES[one]}>
          <svg bind:this={buttons[one]} viewBox="0 0 24 24" aria-hidden="true">
            <path d={SHAPES[one === "play" && playing ? "pause" : one]} />
            {#if one === "repeat" && player.repeat!.how === "one"}<text x="12" y="14.6">1</text>{/if}
          </svg>
        </span>
      {/each}
    </div>
    <p class="volume">
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4zM15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11" /></svg>
      <span class="level"><i style:transform="scaleX({level})"></i></span>
      <span class="percent">{Math.round(level * 100)}%</span>
    </p>
  </div>
{/if}

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 5vh var(--edge) 0;
  }

  h1 {
    display: flex;
    align-items: center;
    gap: 1.8vh;
    margin: 0;
    font-size: 4.4vh;
    font-weight: 600;
    line-height: 1;
  }

  svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
  }

  h1 svg {
    flex: none;
    width: 5.6vh;
    height: 5.6vh;
    stroke-width: 1.2;
  }

  .cover {
    --size: 46vh;
    position: fixed;
    left: var(--edge);
    top: 15vh;
    box-shadow: 0 2vh 7vh rgb(0 0 0 / 0.5);
  }

  .about {
    position: fixed;
    left: var(--edge);
    top: 63vh;
    width: 46vh;
  }

  h2,
  p {
    margin: 0;
  }

  h2,
  .by {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  h2 {
    font-size: 4.1vh;
    font-weight: 600;
    line-height: 1.2;
  }

  .by {
    margin-top: 0.4vh;
    font-size: 2.4vh;
    font-weight: 500;
    line-height: 1.4;
    color: rgb(244 244 245 / 0.62);
  }

  .quality {
    display: flex;
    align-items: center;
    gap: 0.9vh;
    margin-top: 0.8vh;
    font-size: 1.9vh;
    font-weight: 600;
  }

  .quality span {
    font-weight: 500;
    color: rgb(244 244 245 / 0.62);
  }

  .list {
    position: fixed;
    left: calc(var(--edge) + 53.1vh);
    right: var(--edge);
    top: 15vh;
  }

  .where {
    position: fixed;
    left: calc(var(--edge) + 53.1vh);
    top: 69.6vh;
    font-size: 1.9vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.62);
  }

  .line {
    position: fixed;
    left: var(--edge);
    right: var(--edge);
    top: 81.9vh;
  }

  .bottom {
    position: fixed;
    left: var(--edge);
    right: var(--edge);
    top: 85.6vh;
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    height: 8.4vh;
  }

  .time {
    font-size: 2.4vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .time span {
    font-weight: 500;
    color: rgb(244 244 245 / 0.62);
  }

  .buttons {
    display: flex;
    align-items: center;
    gap: 2.2vh;
  }

  .button {
    position: relative;
    display: grid;
    place-items: center;
    width: 6.4vh;
    height: 6.4vh;
  }

  .button svg {
    width: 3.1vh;
    height: 3.1vh;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .button:not(.drawn) svg {
    fill: currentColor;
    stroke: none;
  }

  .play {
    width: 8.2vh;
    height: 8.2vh;
  }

  .play svg {
    width: 4.6vh;
    height: 4.6vh;
  }

  .off svg {
    opacity: 0.42;
  }

  .drawn text {
    fill: currentColor;
    stroke: none;
    font-size: 7.5px;
    font-weight: 700;
    text-anchor: middle;
  }

  .button::after {
    content: "";
    position: absolute;
    inset: 0;
    background: rgb(255 255 255 / 0.08);
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused::after {
    opacity: 1;
  }

  .volume {
    display: flex;
    align-items: center;
    justify-self: end;
    gap: 1.4vh;
    font-size: 2vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .volume svg {
    width: 2.7vh;
    height: 2.7vh;
  }

  .level {
    position: relative;
    width: 20vh;
    height: 0.4vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.22);
  }

  .level i {
    position: absolute;
    inset: 0;
    background: var(--accent);
    transform-origin: 0 50%;
    transition: transform var(--motion-micro) var(--ease-out);
  }

  .percent {
    width: 5.6vh;
    text-align: right;
  }
</style>
