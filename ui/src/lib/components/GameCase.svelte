<script lang="ts">
  import { fade } from "svelte/transition";
  import { imageSources } from "../api";
  import type { Cursor } from "../cursors.svelte";
  import { downloads } from "../downloads.svelte";
  import { duration, easing } from "../motion";
  import type { Case } from "../shelfThemes.svelte";
  import type { Game } from "../types";
  import { played } from "../versions";
  import Badge from "./Badge.svelte";
  import FallbackImage from "./FallbackImage.svelte";
  import GameDisc from "./GameDisc.svelte";
  import PlaceIcon from "./PlaceIcon.svelte";
  import SpineName from "./SpineName.svelte";

  // A game in its box, a real one in space: a front with the game's cover and
  // a spine with its name. On the shelf it stands turned aside, spine showing
  // (or with nothing but the spine to you, as on a real one: `shelved`);
  // chosen, it turns to you. `open()` opens it and takes the disc out (what is
  // inside is only there with `opens`). Its height comes from --cover-height.
  //
  // Only transforms and opacity move, and each side is one flat picture, so
  // the box is drawn once and turned by the GPU.
  interface Props {
    /** None: an empty box with a + where the cover goes, for adding a game to the shelf. */
    game: Game | null;
    box: Case;
    /** It faces you; otherwise it stands aside. */
    chosen?: boolean;
    /** Whose cursors are on it: their frames go round its front. */
    frames?: Cursor[];
    /** It stands among others on a shelf, spine to you, unless it is chosen. */
    shelved?: boolean;
    /** The front is drawn. One that is far from being chosen does without, while only its spine shows. */
    faced?: boolean;
    /** Steam is opening its install dialog. */
    pulsing?: boolean;
    /** It can be opened: what is inside is drawn too. */
    opens?: boolean;
    /** The sign in the corner of its front, and which (Badge). */
    marked?: boolean;
    mark?: "home" | "tick";
  }

  let { game, box, chosen = false, frames = [], shelved = false, faced = true, pulsing = false, opens = false, marked = false, mark = "home" }: Props = $props();

  /** The + of an empty box, as a share of --cover-height: as large as on a tile of the home row. */
  const PLUS_SIZE = 0.227;

  const progress = $derived(game ? downloads[played(game).id] : undefined);

  /** The last cover stays under the new one until that has fully come. */
  const beneath = (_node: Element) => ({ duration: duration.element });
  const mm = (length: number) => `calc(var(--mm) * ${length})`;

  // Its front stays until it has turned back, however far off the chosen one is by then.
  let turning = $state(false);
  $effect(() => {
    if (chosen) return void (turning = true);
    const timer = setTimeout(() => (turning = false), duration.glide);
    return () => clearTimeout(timer);
  });

  let body: HTMLElement;
  let shadow: HTMLElement;
  let lid: HTMLElement;
  let fold = $state<HTMLElement>();
  let disc = $state<HTMLElement>();
  let platter = $state<HTMLElement>();

  /**
   * The lid swings open, the disc comes out and spins up towards you, the box
   * goes, and the disc lies down and slides away. Resolves once it is gone.
   */
  export async function open(): Promise<void> {
    if (!disc || !platter || !fold || !box.disc) return;
    const unit = body.offsetHeight / box.height;
    const hold = { fill: "forwards" } as const;
    const half = (box.width / 2) * unit;
    // Open, a box is twice as wide: it moves over, so both halves are in the middle.
    body.animate([{ transform: "rotateY(var(--turn))" }, { transform: `translateX(${half}px) rotateY(0deg)` }], {
      duration: 900,
      delay: 250,
      easing: easing.descent,
      ...hold,
    });
    lid.animate([{ transform: "none" }, { transform: "rotateY(-164deg)" }], {
      duration: 950,
      delay: 300,
      easing: easing.descent,
      ...hold,
    });
    fold.animate([{ transform: "translateZ(calc(var(--depth) / -2)) scaleX(0)" }, { transform: "translateZ(calc(var(--depth) / -2))" }], {
      duration: 950,
      delay: 300,
      easing: easing.descent,
      ...hold,
    });
    // Out of the tray to the middle of the screen, a little nearer, upright.
    const [x, y] = box.disc.center;
    const middle = `translate3d(${-half + (box.width / 2 - x) * unit}px, ${(box.height / 2 - y) * unit}px, ${75 * unit}px)`;
    disc.animate([{ transform: "none" }, { transform: `translateZ(${40 * unit}px)`, offset: 0.35 }, { transform: middle }], {
      duration: 1000,
      delay: 1150,
      easing: easing.descent,
      ...hold,
    });
    platter.animate([{ transform: "none" }, { transform: "rotate(1620deg)" }], {
      duration: 2600,
      delay: 1250,
      easing: "cubic-bezier(0.5, 0, 0.75, 0.75)",
      ...hold,
    });
    for (const side of [shadow, ...body.querySelectorAll(".side")])
      side.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 600, delay: 1650, easing: easing.leave, ...hold });
    // Flat, as a drive takes it, and away.
    const flat = `translate3d(${-half + (box.width / 2 - x) * unit}px, ${(box.height / 2 - y + 62) * unit}px, ${20 * unit}px) rotateX(80deg)`;
    const leaving = disc.animate([{ transform: `${middle} rotateX(0deg)` }, { transform: flat }], {
      duration: 850,
      delay: 2900,
      easing: easing.descent,
      ...hold,
    });
    disc.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 380, delay: 3370, easing: easing.leave, ...hold });
    // Taken off the screen midway, it is simply over.
    await leaving.finished.catch(() => {});
  }
</script>

<div
  class="case"
  class:chosen
  class:shelved={shelved && !chosen}
  style:--mm="calc(var(--cover-height) * {box.size / box.height})"
  style:width={mm(box.width)}
  style:height={mm(box.height)}
  style:--depth={mm(box.depth)}
  style:--half={mm(box.width / 2)}
  style:--round={mm(box.round)}
  style:--plastic={box.plastic}
>
  <div class="shadow" bind:this={shadow}></div>
  <div class="body" bind:this={body}>
    <div class="side spine">
      {#if box.spine}<img src={box.spine} alt="" />{/if}
      {#if box.title && game}
        <SpineName name={game.title} title={box.title} depth={box.depth} />
      {:else if !game}
        <span class="add" style:--text={box.title?.ink}><PlaceIcon place="add" /></span>
      {/if}
      <div class="shade"></div>
    </div>

    {#if opens && game}
      <!-- The spine laid flat, once the box is open: it joins the two halves. -->
      <div class="side fold" bind:this={fold}></div>
      <div class="side tray">
        {#if box.tray}<img src={box.tray} alt="" />{/if}
      </div>
      {#if box.disc}
        {@const { diameter, center } = box.disc}
        <div
          class="disc"
          style:width={mm(diameter)}
          style:height={mm(diameter)}
          style:left={mm(center[0] - diameter / 2)}
          style:top={mm(center[1] - diameter / 2)}
          bind:this={disc}
        >
          <GameDisc {game} disc={box.disc} bind:platter />
        </div>
      {/if}
    {/if}

    <div class="lid" bind:this={lid}>
      {#if faced || turning}
      <div class="side front">
        <div
          class="art"
          class:pulsing
          style:left={mm(box.art[0])}
          style:top={mm(box.art[1])}
          style:width={mm(box.art[2])}
          style:height={mm(box.art[3])}
        >
          {#if game}
            {#key game.id}
              <div class="picture" in:fade={{ duration: duration.element }} out:beneath>
                <FallbackImage sources={imageSources(game.artwork.cover)} alt={game.title}>
                  {#snippet fallback()}<span class="untitled">{game.title}</span>{/snippet}
                </FallbackImage>
              </div>
            {/key}
          {:else}
            <div class="picture empty" style:--plus={PLUS_SIZE}><PlaceIcon place="add" active={chosen} /></div>
          {/if}
        </div>
        {#if box.front}<img src={box.front} alt="" />{/if}
        <div class="sheen"></div>
        <Badge on={marked} {mark} />
        <!-- While Steam downloads the game: a thin white line along the bottom, as on a plain cover. -->
        {#if progress !== undefined}
          <div class="download" style:transform="scaleX({progress})" transition:fade={{ duration: duration.element }}></div>
        {/if}
      </div>
      {#each frames as { id, colour, frame }, i (id)}
        <span class="cursor-line" data-frame={frame} style:--cursor={colour} style:margin="{-0.7 * i}vh" transition:fade={{ duration: duration.micro }}></span>
      {/each}
      {/if}
      {#if opens}
        <div class="side inside">
          {#if box.lid}<img src={box.lid} alt="" />{/if}
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .case {
    --turn: 34deg;
    position: relative;
    flex: none;
    perspective: var(--perspective, 130vh);
  }

  .case.chosen {
    --turn: 18deg;
  }

  .body,
  .lid {
    position: absolute;
    inset: 0;
    transform-style: preserve-3d;
  }

  .body {
    transform: translateX(0) translateZ(0) rotateY(var(--turn));
    transition: transform var(--motion-glide) var(--ease-glide);
  }

  /* The spine to you, at the left of the box's place and as near as its front
     would be; a hair past straight, so the front is out of sight from the middle of that place. */
  .shelved .body {
    transform: translateX(calc(var(--depth) / 2 - 50%)) translateZ(calc(var(--half) * -1)) rotateY(95deg);
  }

  .lid {
    transform-origin: left;
  }

  .side {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: var(--plastic);
    backface-visibility: hidden;
  }

  .side > img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  .front,
  .tray {
    border-radius: 0 var(--round) var(--round) 0;
  }

  .front {
    transform: translateZ(calc(var(--depth) / 2));
  }

  /* With the front, and gone with it when that turns away. */
  .cursor-line {
    transform: translateZ(calc(var(--depth) / 2 + 1px));
    backface-visibility: hidden;
  }

  .inside {
    border-radius: var(--round) 0 0 var(--round);
    transform: translateZ(calc(var(--depth) / 2)) rotateY(180deg);
  }

  .tray {
    transform: translateZ(calc(var(--depth) / -2));
  }

  .fold {
    left: calc(var(--depth) * -1);
    right: auto;
    width: calc(var(--depth) + 1px);
    background: linear-gradient(to right, rgb(0 0 0 / 0.5), rgb(0 0 0 / 0.15), rgb(0 0 0 / 0.5)) var(--plastic);
    transform-origin: right;
    transform: translateZ(calc(var(--depth) / -2)) scaleX(0);
  }

  .disc {
    position: absolute;
    /* In the tray, just above its floor. `open()` moves it from there. */
    translate: 0 0 calc(var(--depth) / -2 + var(--mm) * 3);
  }

  /* From the back edge to the front one, down the left side. */
  .spine {
    right: auto;
    width: var(--depth);
    transform-origin: left;
    transform: translateZ(calc(var(--depth) / -2)) rotateY(-90deg);
  }

  /* The spine lies away from the light, all but the edge it shares with the front. */
  .shade {
    position: absolute;
    inset: 0;
    background: linear-gradient(to right, rgb(0 0 0 / 0.5), rgb(0 0 0 / 0.18) 80%, rgb(0 0 0 / 0.04));
    transition: opacity var(--motion-glide) var(--ease-glide);
  }

  /* Facing you, it has the light. */
  .shelved .shade {
    opacity: 0.15;
  }

  .shelved .shadow {
    opacity: 0;
  }

  .add {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
  }

  .add :global(svg) {
    width: 70%;
    height: auto;
  }

  .art,
  .picture {
    position: absolute;
    overflow: hidden;
  }

  .picture {
    inset: 0;
    background: rgb(28 30 36);
  }

  .empty {
    display: grid;
    place-items: center;
    background: linear-gradient(to bottom, rgb(255 255 255 / 0.1), rgb(255 255 255 / 0.04)) var(--plastic);
  }

  .empty :global(svg) {
    width: calc(var(--cover-height) * var(--plus));
    height: calc(var(--cover-height) * var(--plus));
  }

  /* The box's own proportions cut the cover above and below: less above, where the name often is. */
  .picture :global(img) {
    object-position: center 20%;
  }

  .untitled {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    padding: 1.5vh;
    text-align: center;
    font-size: calc(var(--cover-height) * 0.07);
    font-weight: 600;
  }

  /* Light on the plastic. */
  .sheen {
    position: absolute;
    inset: 0 -60%;
    background: linear-gradient(104deg, transparent 34%, rgb(255 255 255 / 0.16) 42%, rgb(255 255 255 / 0.05) 50%, transparent 51%);
    transform: translateX(24%);
  }

  .download {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 0.5vh;
    background: var(--accent);
    transform-origin: left;
    transition: transform var(--motion-scene) var(--ease-scene);
  }

  .pulsing {
    animation: pulse 0.9s ease-in-out infinite alternate;
  }

  @keyframes pulse {
    to {
      opacity: 0.45;
    }
  }

  /* Where it stands. */
  .shadow {
    position: absolute;
    left: -6%;
    right: -6%;
    bottom: -2.2vh;
    height: 4.4vh;
    background: radial-gradient(closest-side, rgb(0 0 0 / 0.7), transparent);
    transition: opacity var(--motion-glide) var(--ease-glide);
  }
</style>
