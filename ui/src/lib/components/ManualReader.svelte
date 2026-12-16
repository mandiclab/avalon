<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { api, imageSources } from "../api";
  import { cue } from "../audio";
  import { onAction, type Action } from "../input";
  import type { Book } from "../manual/book";
  import { duration } from "../motion";
  import type { Game } from "../types";
  import Hints from "./Hints.svelte";

  // A game's manual over the whole screen, as the booklet it was: left and
  // right turn its sheets, A looks closely (then the arrows look around and the
  // bumpers turn the sheets), B closes. One that is on Steam is downloaded the
  // first time.
  let { game, onClose }: { game: Game; onClose: () => void } = $props();

  let canvas = $state<HTMLCanvasElement>();
  let book: Book | null = null;
  let shown = $state(false);
  let failed = $state(false);
  /** How much of it has been downloaded, while it is. */
  let come = $state(0);
  let at = $state(0);
  let places = $state(0);
  let close = $state(false);

  /** Opened anew when the graphics card has dropped the picture (a driver starting again, the computer waking). */
  let opening = $state(0);

  // The game is read again whenever avalon comes back to the front; what is
  // being read stays open all the same.
  const { id, merged, artwork } = untrack(() => game);

  $effect(() => {
    void opening;
    if (!canvas) return;
    const paper = canvas;
    let gone = false;
    const open = async () => {
      const files = await api.manualFiles([id, ...merged], (done) => (come = done));
      // Read with the rest of the reader only when a manual is.
      const [{ openManual }, { Book }] = await Promise.all([import("../manual/files"), import("../manual/book")]);
      const manual = await openManual(imageSources(files), imageSources(artwork.cover)[0] ?? null);
      if (gone) return manual.close();
      book = new Book(paper, manual, untrack(() => at));
      places = book.last + 1;
      await book.ready;
      shown = !gone;
    };
    open().catch((cause) => {
      if (gone) return;
      console.warn("the manual cannot be opened", cause);
      failed = true;
    });
    const lost = () => {
      if (gone) return;
      shown = close = false;
      opening += 1;
    };
    paper.addEventListener("webglcontextlost", lost);
    const resize = () => book?.resize();
    window.addEventListener("resize", resize);
    return () => {
      gone = true;
      window.removeEventListener("resize", resize);
      paper.removeEventListener("webglcontextlost", lost);
      book?.destroy();
      book = null;
    };
  });

  // Subscribed last, so the page underneath gets nothing while this is open.
  $effect(() => onAction(handle));

  const WAYS = { left: [-1, 0], right: [1, 0], up: [0, -1], down: [0, 1] } as const;

  function handle(action: Action) {
    if (action === "back") {
      if (close) look(false);
      else onClose();
      return;
    }
    if (!book || !shown) return cue("bump");
    switch (action) {
      case "left":
      case "right":
      case "up":
      case "down": {
        const [x, y] = WAYS[action];
        if (close) {
          if (!book.move(x, y)) cue("bump");
        } else if (x) turn(x);
        else cue("bump");
        break;
      }
      case "previous":
      case "next":
        turn(action === "next" ? 1 : -1);
        break;
      case "confirm":
        look(!close);
        break;
      default:
        cue("bump");
    }
  }

  function turn(by: 1 | -1) {
    if (!book?.turn(by)) return cue("bump");
    at = book.turned;
    cue("page");
  }

  function look(closely: boolean) {
    close = closely;
    book?.lookCloser(closely);
    cue(closely ? "confirm" : "back");
  }

  const soft = { duration: duration.element, easing: cubicOut };
</script>

<div class="reader" class:shown transition:fade={soft}>
  <!-- A new one each time: a canvas whose picture was dropped is of no more use. -->
  {#key opening}<canvas bind:this={canvas}></canvas>{/key}
  {#if failed}
    <p class="note" in:fade={soft}>This manual could not be opened</p>
  {:else if !shown}
    <div class="note" in:fade={{ ...soft, delay: duration.element }} out:fade={{ duration: duration.micro }}>
      Opening the manual
      <div class="line"><div style:transform="scaleX({come})"></div></div>
    </div>
  {/if}
  <div class="foot" class:over={close}>
    <span>{#if shown}{at + 1} / {places}{/if}</span>
    <Hints
      hints={[
        ...(shown && !close && places > 1 ? [{ button: "move" as const, label: "Turn" }] : []),
        ...(shown && close ? [{ button: "stick" as const, label: "Look around" }] : []),
        ...(shown && close && places > 1 ? [{ button: "bumpers" as const, label: "Turn" }] : []),
        ...(shown && !close ? [{ button: "confirm" as const, label: "Look closer" }] : []),
        { button: "back", label: close ? "Whole page" : "Back" },
      ]}
    />
  </div>
</div>

<style>
  .reader,
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  .reader {
    /* Over the page's cover too. */
    z-index: 2;
    background: rgb(5 5 8 / 0.4);
  }

  /* The booklet is laid down in front of you. */
  canvas {
    opacity: 0;
    transform: translateY(3vh) scale(0.96);
    transition:
      opacity var(--motion-level) var(--ease-leave),
      transform calc(var(--motion-level) * 1.4) var(--ease-page);
  }

  .shown canvas {
    opacity: 1;
    transform: none;
  }

  .note {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2.4vh;
    margin: 0;
    font-size: 2.2vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.75);
  }

  .line {
    width: 32vh;
    height: 0.3vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.25);
  }

  .line div {
    height: 100%;
    background: var(--accent);
    transform-origin: 0 0;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .foot {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    height: 12vh;
    padding: 0 var(--edge) 4.4vh;
    font-size: 1.9vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    background: linear-gradient(to top, rgb(0 0 0 / 0.7), transparent);
  }

  /* Looked at closely, the page runs under these words: they stand on more of a dark. */
  .foot::before {
    content: "";
    position: absolute;
    inset: 0;
    z-index: -1;
    background: linear-gradient(to top, rgb(0 0 0 / 0.9) 45%, transparent);
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .foot.over::before {
    opacity: 1;
  }
</style>
