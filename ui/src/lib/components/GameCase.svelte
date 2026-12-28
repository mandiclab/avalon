<script lang="ts">
  import { fade } from "svelte/transition";
  import { imageSources } from "../api";
  import type { Cursor } from "../cursors.svelte";
  import { downloads } from "../downloads.svelte";
  import { duration } from "../motion";
  import type { Case } from "../shelfThemes.svelte";
  import type { Game } from "../types";
  import { played } from "../versions";
  import Badge from "./Badge.svelte";
  import FallbackImage from "./FallbackImage.svelte";
  import PlaceIcon from "./PlaceIcon.svelte";
  import SpineName from "./SpineName.svelte";

  // A game in its box, a real one in space: a front with the game's cover and
  // a spine with its name. On the shelf it stands turned aside, spine showing
  // (or with nothing but the spine to you, as on a real one: `shelved`);
  // chosen, it turns to you. Its height comes from --cover-height.
  //
  // Only transforms move, and each side is one flat picture, so the box is
  // drawn once and turned by the GPU.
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
    /** The sign in the corner of its front, and which (Badge). */
    marked?: boolean;
    mark?: "home" | "tick";
  }

  let { game, box, chosen = false, frames = [], shelved = false, faced = true, pulsing = false, marked = false, mark = "home" }: Props = $props();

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
  <div class="shadow"></div>
  <div class="body">
    <div class="side spine">
      {#if box.spine}<img src={box.spine} alt="" />{/if}
      {#if box.title && game}
        <SpineName name={game.title} title={box.title} depth={box.depth} />
      {:else if !game}
        <span class="add" style:--text={box.title?.ink}><PlaceIcon place="add" /></span>
      {/if}
      <div class="shade"></div>
    </div>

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
  </div>
</div>

<style>
  .case {
    --turn: 34deg;
    position: relative;
    flex: none;
    perspective: 130vh;
  }

  .case.chosen {
    --turn: 18deg;
  }

  .body {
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

  .front {
    border-radius: 0 var(--round) var(--round) 0;
    transform: translateZ(calc(var(--depth) / 2));
  }

  /* With the front, and gone with it when that turns away. */
  .cursor-line {
    transform: translateZ(calc(var(--depth) / 2 + 1px));
    backface-visibility: hidden;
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
