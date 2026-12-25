<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { api, imageSources } from "../api";
  import { cue } from "../audio";
  import { gallery, readGallery } from "../gallery.svelte";
  import { onAction, type Action } from "../input";
  import { explain, say } from "../lang";
  import { duration } from "../motion";
  import { Led, takeSpots } from "../pointer.svelte";
  import { glide, type Glider } from "../scroll";
  import type { ArtworkKind, GalleryPicture, Game } from "../types";
  import FallbackImage from "./FallbackImage.svelte";
  import Hints from "./Hints.svelte";

  // Another cover, background or logo for a game: one from this computer (the
  // first place), or one of those others made, from SteamGridDB, as many as
  // there are. A takes the chosen one at once.
  interface Props {
    game: Game;
    kind: ArtworkKind;
    /** Something else is over it (where the key is written). */
    covered: boolean;
    /** Picks a file from this computer. */
    onOwn: () => void;
    /** Asks for the key. */
    onKey: () => void;
    /** It has new art. */
    onTaken: () => void;
    onClose: () => void;
  }

  let { game, kind, covered, onOwn, onKey, onTaken, onClose }: Props = $props();

  const NAMES: Record<ArtworkKind, string> = { cover: say.game.cover, hero: say.game.background, logo: say.game.logo };
  /** How many stand in a row, and how they are cut (width over height). */
  const SHAPES: Record<ArtworkKind, { columns: number; ratio: number }> = {
    cover: { columns: 7, ratio: 2 / 3 },
    hero: { columns: 3, ratio: 96 / 31 },
    logo: { columns: 4, ratio: 16 / 9 },
  };
  const { columns, ratio } = $derived(SHAPES[kind]);

  let pictures = $state.raw<GalleryPicture[]>([]);
  let page = 0;
  let more = $state(true);
  let doing = $state<"idle" | "reading" | "failed">("idle");
  let wrong = $state("");
  /** The one being fetched to become the game's. */
  let taking = $state<number | null>(null);
  let gone = false;
  $effect(() => () => {
    gone = true;
  });

  if (untrack(() => gallery.ready === null)) readGallery().catch(() => {});

  async function readMore() {
    if (!gallery.ready || doing === "reading" || !more) return;
    doing = "reading";
    try {
      const read = await api.galleryPictures(game.id, kind, page);
      if (gone) return;
      page += 1;
      pictures = [...pictures, ...read.pictures];
      more = read.more;
      doing = "idle";
    } catch (cause) {
      wrong = explain(cause);
      doing = "failed";
    }
  }
  // As soon as there is a key, and again once another one has been given.
  $effect(() => {
    if (gallery.ready && !covered) untrack(readMore);
  });

  /** From this computer, then the pictures; without a key, the way to one. */
  const count = $derived(1 + (gallery.ready === false ? 1 : pictures.length));
  let at = $state(0);
  // The first picture is chosen once there are any: the way to a file is behind it.
  $effect(() => {
    if (pictures.length > 0 && untrack(() => at === 0 && !moved)) at = 1;
  });
  let moved = false;

  // The rows, in vh: as wide as the screen lets them be.
  const GAP = 1.6;
  let wide = $state(window.innerWidth);
  let tall = $state(window.innerHeight);
  const tileWidth = $derived(((wide * 0.9) / tall) * 100 / columns - (GAP * (columns - 1)) / columns);
  const rowHeight = $derived(tileWidth / ratio + GAP);
  const row = $derived(Math.floor(at / columns));
  const rows = $derived(Math.ceil(count / columns));
  const TOP = 17;
  let sheet: HTMLElement;
  let glider: Glider | undefined;
  /** Two fingers take them anywhere (vh). */
  const led = new Led(
    () => Math.max(Math.min(TOP + (row + 0.5) * rowHeight - 50, TOP + rows * rowHeight + 5 - 100), 0),
    () => TOP + rows * rowHeight + 5 - 100,
  );
  /** The row in the middle of the screen, or the chosen one's. */
  const middle = $derived(led.at === null ? row : Math.round((led.now + 50 - TOP) / rowHeight - 0.5));
  $effect(() => {
    glider ??= glide(sheet);
    glider.to((led.now * tall) / 100, led.at !== null);
  });
  $effect(() => () => glider?.stop());
  const near = (i: number) => Math.abs(Math.floor(i / columns) - middle) <= Math.ceil(100 / rowHeight);

  $effect(() => {
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => sheet,
        here: () => `${at}`,
        choose: (spot) => taking === null && go(Number(spot)),
        scroll: (_, y) => {
          led.by((y / tall) * 100);
          // Near the end of them the next ones are asked for.
          if (led.now > TOP + (rows - 2) * rowHeight - 100) void readMore();
        },
        led,
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function handle(action: Action) {
    if (taking !== null && action !== "back") return cue("bump");
    switch (action) {
      case "left":
      case "right": {
        const next = at + (action === "left" ? -1 : 1);
        return next < 0 || next >= count || Math.floor(next / columns) !== row ? cue("bump") : go(next);
      }
      case "up":
        return at < columns ? cue("bump") : go(at - columns);
      case "down":
        return row === rows - 1 ? cue("bump") : go(Math.min(at + columns, count - 1));
      case "confirm":
        if (at === 0) return onOwn();
        if (gallery.ready === false) return onKey();
        return void take(at - 1);
      case "options":
        return gallery.ready ? onKey() : cue("bump");
      case "back":
        return onClose();
      default:
        cue("bump");
    }
  }

  function go(next: number) {
    moved = true;
    at = next;
    // Two rows before the end the next ones are asked for.
    if (next >= count - columns * 2) void readMore();
  }

  async function take(which: number) {
    const picture = pictures[which];
    if (!picture) return cue("bump");
    cue("enter");
    taking = which;
    try {
      await api.galleryTake(game.id, kind, picture.url);
      if (!gone) onTaken();
    } catch (cause) {
      wrong = explain(cause);
      doing = "failed";
      cue("bump");
    } finally {
      taking = null;
    }
  }

  const said = $derived(
    gallery.ready === false
      ? ""
      : doing === "failed"
        ? wrong
        : taking !== null
          ? say.artwork.fetching
          : pictures.length === 0
            ? doing === "reading" || gallery.ready === null
              ? say.artwork.looking
              : say.artwork.none
            : say.artwork.from,
  );
</script>

<svelte:window bind:innerWidth={wide} bind:innerHeight={tall} />

<div class="picker" transition:fade={{ duration: duration.element, easing: cubicOut }}>
  <div class="sheet" bind:this={sheet} style:padding-top="{TOP}vh">
    <div class="grid {kind}" style:--width="{tileWidth}vh" style:--height="{tileWidth / ratio}vh" style:--gap="{GAP}vh" style:--columns={columns}>
      <div class="tile own" data-spot={0} class:focused={at === 0}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 5.5h6l2 2.5h10v11H3z" /></svg>
        {say.artwork.ownFile}
      </div>
      {#if gallery.ready === false}
        <div class="tile own" data-spot={1} class:focused={at === 1}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 12a4 4 0 1 0 0 .01M12 12h9.5v3.5M17.5 12v2.5" /></svg>
          {say.artwork.withKey}
        </div>
      {/if}
      {#each pictures as picture, i (picture.url)}
        <div class="tile" data-spot={i + 1} class:focused={at === i + 1} class:taking={taking === i}>
          {#if near(i + 1)}<FallbackImage sources={imageSources([{ kind: "url", value: picture.thumb }])} alt="" />{/if}
        </div>
      {/each}
    </div>
  </div>
  <header>
    <div>
      <h1>{NAMES[kind]}</h1>
      <p>{game.title}</p>
    </div>
    <div class="side">
      <Hints
        hints={[
          { button: "confirm", label: at === 0 ? say.artwork.chooseFile : gallery.ready === false ? say.artwork.enterKey : say.artwork.use },
          ...(gallery.ready ? [{ button: "options" as const, label: say.artwork.key }] : []),
          { button: "back", label: say.common.back },
        ]}
      />
      <p aria-live="polite">{said}</p>
    </div>
  </header>
</div>

<style>
  .picker {
    position: fixed;
    inset: 0;
    z-index: 2;
    overflow: hidden;
    background: #06080f;
  }

  header {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    padding: 5vh var(--edge) 3.4vh;
    background: linear-gradient(#06080f 80%, transparent);
  }

  h1 {
    margin: 0;
    font-size: 4.2vh;
    font-weight: 600;
    line-height: 1.1;
  }

  p {
    margin: 0.7vh 0 0;
    font-size: 2vh;
    color: var(--text-dim);
  }

  .side {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    padding-top: 1vh;
  }

  .sheet {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    will-change: transform;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(var(--columns), var(--width));
    gap: var(--gap);
    margin: 0 var(--edge);
  }

  .tile {
    position: relative;
    height: var(--height);
    overflow: hidden;
    background: rgb(255 255 255 / 0.06);
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .tile::after {
    content: "";
    position: absolute;
    inset: 0;
    border: 0.45vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused::after {
    opacity: 1;
  }

  /* While it is on its way. */
  .taking {
    opacity: 0.5;
  }

  /* A logo whole, with room around it, on a ground both light and dark ones are seen on. */
  .logo .tile:not(.own) {
    background: #3a4258;
  }

  .logo .tile :global(img) {
    padding: 2vh;
    object-fit: contain;
  }

  .own {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 1.6vh;
    padding: 1.6vh;
    font-size: 1.9vh;
    font-weight: 600;
    text-align: center;
  }

  .own svg {
    width: 4.4vh;
    height: 4.4vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.3;
  }
</style>
