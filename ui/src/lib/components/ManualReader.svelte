<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { api, imageSources } from "../api";
  import { cue } from "../audio";
  import { noteFailure } from "../failures";
  import { holdPage, onAction, pulled, steer, takeSteering, type Action } from "../input";
  import { say } from "../lang";
  import type { Book } from "../manual/book";
  import { duration } from "../motion";
  import { go, Steps, takeSpots } from "../pointer.svelte";
  import type { Game } from "../types";
  import Hints from "./Hints.svelte";

  // A game's manual over the whole screen, as the booklet it was: left and
  // right turn its sheets (the stick drags them: pushed left, the next one
  // comes), A or the right trigger looks closely (then the stick and the D-pad
  // move the page freely and the bumpers turn the sheets), B closes. One that is on Steam is downloaded the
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
      book = new Book(paper, manual, () => cue("bump"), (closely) => (close = closely), untrack(() => at));
      places = book.last + 1;
      await book.ready;
      shown = !gone;
    };
    open().catch((cause) => {
      if (gone) return;
      noteFailure(cause);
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
  $effect(() => {
    // Fingers leaf through it; looked at closely, they move the page. A tap looks closely.
    const take = (x: number, y: number) => {
      if (close) book?.drag(x / innerHeight, y / innerHeight);
      else leaf.by(-x);
    };
    const stops = [onAction(handle), takeSpots({ drag: take, scroll: (x, y) => take(-x, -y), taps: true })];
    return () => stops.reverse().forEach((stop) => stop());
  });
  const leaf = new Steps((by) => go(by > 0 ? "right" : "left"), true);
  $effect(() => holdPage());

  /** How often the stick and the triggers are asked (ms): as often as they are read. */
  const STEER_MS = 6;
  $effect(() => {
    const timer = setInterval(() => {
      if (!shown) return;
      const { x, y } = steer();
      book?.steer(x, y);
      book?.zoomBy(pulled());
    }, STEER_MS);
    return () => clearInterval(timer);
  });
  $effect(() => {
    if (close) return takeSteering("page");
  });

  function handle(action: Action) {
    if (action === "back") {
      if (close) look(false);
      else onClose();
      return;
    }
    if (!book || !shown) return cue("bump");
    switch (action) {
      case "left":
      case "previous":
        turn(-1);
        break;
      case "right":
      case "next":
        turn(1);
        break;
      case "confirm":
        look(!close);
        break;
      default:
        cue("bump");
    }
  }

  /** Held on at the last page, it is felt once, not over and over. */
  const HELD_MS = 500;
  let ended = -Infinity;

  function turn(by: 1 | -1) {
    if (!book?.turn(by)) {
      const now = performance.now();
      cue(now - ended > HELD_MS ? "bump" : null);
      ended = now;
      return;
    }
    ended = -Infinity;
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
    <p class="note" in:fade={soft}>{say.reader.failed}</p>
  {:else if !shown}
    <div class="note" in:fade={{ ...soft, delay: duration.element }} out:fade={{ duration: duration.micro }}>
      {say.reader.opening}
      <div class="line"><div style:transform="scaleX({come})"></div></div>
    </div>
  {/if}
  <div class="foot" class:over={close}>
    <span>{#if shown}{at + 1} / {places}{/if}</span>
    <Hints
      hints={[
        ...(shown && !close && places > 1 ? [{ button: "move" as const, label: say.reader.turn }] : []),
        ...(shown && close ? [{ button: "stick" as const, label: say.reader.lookAround }] : []),
        ...(shown && close && places > 1 ? [{ button: "bumpers" as const, label: say.reader.turn }] : []),
        ...(shown ? [{ button: "zoom" as const, label: say.common.zoom }] : []),
        ...(shown && !close ? [{ button: "confirm" as const, label: say.reader.lookCloser }] : []),
        { button: "back", label: close ? say.reader.wholePage : say.common.back },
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
