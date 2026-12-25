<script lang="ts">
  import { untrack } from "svelte";
  import { api, imageSources } from "../api";
  import { cue } from "../audio";
  import FallbackImage from "../components/FallbackImage.svelte";
  import Hints from "../components/Hints.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { transfers, type Transfer } from "../downloads.svelte";
  import { lasting, size } from "../format";
  import { onAction, type Action } from "../input";
  import { listSpots, takeSpots } from "../pointer.svelte";
  import { say } from "../lang";
  import Rows from "../media/Rows.svelte";
  import type { Game, GameId, Room } from "../types";

  // What is being downloaded and how much longer it takes, and under it what
  // every game takes up, the largest first; beside them the disks. A opens a
  // game's page, its options are in Steam (pausing, uninstalling).
  interface Props {
    games: Map<GameId, Game>;
    /** Goes up each time the games are read: the disks are then too. */
    reads: number;
    /** What the cursor is on, kept for coming back. */
    focus: string | null;
    run: (task: () => Promise<unknown>) => Promise<void>;
    onOpen: (game: Game) => void;
    onOptions: (game: Game, downloading: boolean) => void;
    onBack: () => void;
  }

  let { games, reads, focus = $bindable(null), run, onOpen, onOptions, onBack }: Props = $props();

  let room = $state.raw<Room | null>(null);
  $effect(() => {
    void reads;
    untrack(() => run(async () => (room = await api.storage())));
  });

  type Row =
    | { key: string; heading: string }
    | { key: string; heading: null; game: Game; line: string; value: string; progress: number | null; begun?: boolean };

  const coming = $derived(transfers.all.filter(({ id }) => games.has(id)));
  const rows = $derived.by((): Row[] => [
    { key: "coming", heading: coming.length > 0 ? say.downloads.downloading : say.downloads.none },
    ...coming.map((transfer) => ({
      key: `down/${transfer.id}`,
      heading: null,
      game: games.get(transfer.id)!,
      line: said(transfer),
      value: transfer.phase === "waiting" && transfer.progress === 0 ? "" : `${Math.floor(transfer.progress * 100)}%`,
      progress: transfer.progress,
      begun: transfer.progress > 0,
    })),
    ...(room && room.games.length > 0 ? [{ key: "games", heading: say.downloads.onDisks }] : []),
    ...(room?.games ?? [])
      .filter(({ game }) => games.has(game))
      .map(({ game, size: bytes, drive }) => ({
        key: `disk/${game}`,
        heading: null,
        game: games.get(game)!,
        line: room!.drives[drive].name,
        value: size(bytes),
        progress: null,
      })),
  ]);

  /** "4.2 of 12.6 GB · 18.3 MB/s · 7 min left". */
  function said({ phase, downloaded, size: all, speed, left }: Transfer): string {
    if (phase === "waiting") return say.downloads.waiting;
    if (phase === "installing") return say.downloads.installing;
    return [
      say.downloads.soFar(size(downloaded), size(all)),
      ...(speed ? [say.downloads.speed(size(speed))] : []),
      ...(left !== null ? [left < 60 ? say.downloads.soon : say.time.left(lasting(left))] : []),
    ].join(" · ");
  }

  const first = $derived(rows.findIndex(({ heading }) => heading === null));
  // Where the cursor was, if its row has gone (downloaded, uninstalled).
  let last = 0;
  const at = $derived.by(() => {
    const kept = rows.findIndex(({ key }) => key === focus);
    if (kept !== -1) return kept;
    const near = Math.min(last, rows.length - 1);
    return near > 0 && rows[near].heading === null ? near : Math.max(first, 0);
  });
  $effect(() => {
    last = at;
  });
  const chosen = $derived(rows[at]?.heading === null ? rows[at] : null);

  let list = $state<Rows>();
  $effect(() => {
    const stops = [onAction(handle), takeSpots(listSpots(() => list, (row) => (focus = rows[row].key)))];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const by = action === "up" ? -1 : 1;
        let next = at + by;
        if (rows[next] && rows[next].heading !== null) next += by;
        if (!rows[next]) return cue("bump");
        focus = rows[next].key;
        return;
      }
      case "confirm":
        return chosen ? onOpen(chosen.game) : cue("bump");
      case "options":
        return chosen ? onOptions(chosen.game, chosen.progress !== null) : cue("bump");
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }
</script>

<header>
  <ScreenTitle place="downloads" name={say.downloads.title} />
  <Hints
    hints={[
      ...(chosen ? [{ button: "confirm" as const, label: say.common.open }, { button: "options" as const, label: say.common.options }] : []),
      { button: "back", label: say.common.back },
    ]}
  />
</header>

<main>
  <section class="drives">
    {#each room?.drives ?? [] as drive (drive.name)}
      {@const other = Math.max(drive.size - drive.free - drive.games, 0)}
      <div class="drive">
        <span class="name">{drive.name}</span>
        <span class="free">{size(drive.free)} <small>{say.downloads.freeOf(size(drive.size))}</small></span>
        <!-- Games, then everything else on it, then what is free. -->
        <div class="bar">
          <div class="games" style:flex-grow={drive.games / drive.size}></div>
          <div class="other" style:flex-grow={other / drive.size}></div>
          <div style:flex-grow={drive.free / drive.size}></div>
        </div>
        <span class="legend"><i class="games"></i>{say.downloads.games} {size(drive.games)}<i class="other"></i>{say.downloads.other} {size(other)}</span>
      </div>
    {/each}
  </section>

  <section class="list">
    {#if room}
      <Rows bind:this={list} count={rows.length} {at} rowVh={10.4} seen={7.8} still={(i) => !rows[i] || rows[i].heading !== null}>
        {#snippet row(i)}
          {@const one = rows[i]}
          {#if one?.heading}
            <h2>{one.heading}</h2>
          {:else if one && one.heading === null}
            <div class="row" class:focused={i === at}>
              <div class="cover"><FallbackImage sources={imageSources(one.game.artwork.cover)} alt="" /></div>
              <div class="words">
                <span class="title">{one.game.title}</span>
                <span class="line">{one.line}</span>
              </div>
              <span class="value">{one.value}</span>
              {#if one.begun}
                <div class="progress"><div style:transform="scaleX({one.progress})"></div></div>
              {/if}
            </div>
          {/if}
        {/snippet}
      </Rows>
    {/if}
  </section>
</main>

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

  main {
    position: fixed;
    inset: 17vh var(--edge) 0;
    display: flex;
    gap: 5vw;
  }

  .drives {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: 5vh;
    width: 25vw;
    padding-top: 1vh;
  }

  .drive {
    display: flex;
    flex-direction: column;
  }

  .name {
    font-size: 2vh;
    font-weight: 600;
    color: var(--text-dim);
  }

  .free {
    margin-top: 0.6vh;
    font-size: 4vh;
    font-weight: 600;
  }

  small {
    font-size: 2vh;
    font-weight: 500;
    color: var(--text-dim);
  }

  .bar {
    display: flex;
    height: 1vh;
    margin-top: 1.6vh;
    background: rgb(255 255 255 / 0.1);
  }

  .games {
    background: var(--text);
  }

  .other {
    background: rgb(255 255 255 / 0.38);
  }

  .legend {
    display: flex;
    align-items: center;
    margin-top: 1.2vh;
    font-size: 1.7vh;
    font-weight: 500;
    color: var(--text-dim);
  }

  .legend i {
    width: 1.2vh;
    height: 1.2vh;
    margin-right: 0.8vh;
  }

  .legend i + i,
  .legend .other {
    margin-left: 2.4vh;
  }

  .list {
    flex: 1;
    min-width: 0;
  }

  h2 {
    display: flex;
    align-items: flex-end;
    height: 8.6vh;
    margin: 0;
    font-size: 2.6vh;
    font-weight: 700;
  }

  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2.4vh;
    height: 9.2vh;
    padding-right: 3vh;
    background: rgb(255 255 255 / 0.06);
    transition: transform var(--motion-element) var(--ease-out);
  }

  .row::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused {
    transform: scale(1.015);
  }

  .focused::after {
    opacity: 1;
  }

  .cover {
    position: relative;
    flex: none;
    width: 6.13vh;
    height: 9.2vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.08);
  }

  .words {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 0.6vh;
    min-width: 0;
  }

  .title,
  .line {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .title {
    font-size: 2.4vh;
    font-weight: 700;
  }

  .line {
    font-size: 1.9vh;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    color: rgb(244 244 245 / 0.72);
  }

  .value {
    flex: none;
    font-size: 2.2vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .progress {
    position: absolute;
    left: 6.13vh;
    right: 0;
    bottom: 0;
    height: 0.5vh;
    background: rgb(255 255 255 / 0.14);
  }

  .progress div {
    height: 100%;
    background: var(--text);
    transform-origin: 0 50%;
    transition: transform var(--motion-scene) var(--ease-out);
  }
</style>
