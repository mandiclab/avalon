<script lang="ts">
  import { atBeats } from "../drift";
  import { make, type Made, type Metal, type Studio } from "../trophy/studio";
  import type { Story } from "../trophy/engraving";
  import type { Game } from "../types";

  // A trophy standing in the cabinet. It is drawn once and stands there as a
  // picture; the chosen one is drawn as it turns.
  interface Props {
    game: Game;
    story: Story;
    metal: Metal;
    studio: Studio;
    turns: boolean;
  }

  let { game, story, metal, studio, turns }: Props = $props();

  /** A little from the side, and from a little above. */
  const REST = { turn: -0.42, tilt: 0.04, near: 1, aim: 0, time: 0 };
  const ROUND = Math.PI * 2;
  /** Radians a second. */
  const PACE = 0.55;
  /** What is cut in it is as sharp as it is seen: half as large as in the hands. */
  const DETAIL = 0.5;
  /** The chosen one is shown this much larger (Trophies.svelte): the picture has room for it. */
  const LARGER = 1.13;

  let canvas: HTMLCanvasElement;
  let [width, height] = $state([0, 0]);
  let made = $state.raw<Made | null>(null);

  // What it is changes (how rare its achievements are is heard): the one before stands there meanwhile.
  $effect(() => {
    let there = true;
    make(game, story, metal, DETAIL, () => there).then(
      (one) => one && there && (made = one),
      () => {}, // Its place stays empty; its name is said above.
    );
    return () => (there = false);
  });

  /** How it stands: turned, and its planet's own time. */
  let { turn, time } = REST;
  const HOME_MS = 600;

  $effect(() => {
    if (!made || !width) return;
    const one = made;
    const sharp = Math.min(window.devicePixelRatio || 1, 2) * LARGER;
    canvas.width = Math.round(width * sharp);
    canvas.height = Math.round(height * sharp);
    studio.draw(one, canvas, { ...REST, turn, time });
    if (!turns) studio.drop(one);
    // The cursor went on: it turns back to how it stands, the nearer way round.
    const from = ((((turn - REST.turn) % ROUND) + ROUND * 1.5) % ROUND) - ROUND / 2;
    let left = 1;
    if (!turns && from === 0) return;
    const stop = atBeats(1, (passed) => {
      if (turns) {
        turn += (PACE * passed) / 1000;
        time += passed;
      } else {
        left = Math.max(left - passed / HOME_MS, 0);
        turn = REST.turn + from * left ** 3;
      }
      studio.draw(one, canvas, { ...REST, turn, time });
      if (left === 0) stop();
    });
    return () => {
      stop();
      studio.drop(one);
    };
  });
</script>

<canvas bind:this={canvas} bind:clientWidth={width} bind:clientHeight={height} class:there={made} aria-label={game.title}></canvas>

<style>
  canvas {
    width: 100%;
    height: 100%;
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .there {
    opacity: 1;
  }
</style>
