<script lang="ts">
  import { onMount } from "svelte";
  import { duration } from "../../lib/motion";
  import { stage } from "../../lib/stage.svelte";
  import type { Game } from "../../lib/types";
  import { Space } from "./engine";
  import { buildSystem } from "./system";

  // The space scene: every game you own as a glowing sphere in the colours of
  // its cover. The games played hundreds of hours form a cluster in the middle,
  // each circled by games of the class below (tens of hours), each of those by
  // the class below that, and so on; the most played nearest. A
  // body's volume is in step with its hours, and the more played glow more.
  let { owned }: { games: Game[]; owned: Game[] } = $props();

  let sky: HTMLCanvasElement;
  let names: HTMLCanvasElement;
  let space = $state<Space>();

  onMount(() => {
    space = new Space(sky, names, (soft) => (stage.softened = soft));
    return () => space?.destroy();
  });

  const system = $derived(buildSystem(owned));
  $effect(() => space?.setSystem(system));

  // Waking, the scene has the whole screen; as the home screen arrives, the
  // row pushes it up into its place. Going away it gets the whole screen back
  // as the row leaves.
  let wholeScreen = $state(true);
  $effect(() => {
    const power = stage.power;
    if (power !== "waking") {
      wholeScreen = power !== "on";
      return;
    }
    const pushed = setTimeout(() => (wholeScreen = false), duration.wake - duration.arrive);
    return () => clearTimeout(pushed);
  });
  const shelfTop = $derived(
    stage.starting ? null : wholeScreen || stage.journey ? window.innerHeight : (stage.shelf?.top ?? null),
  );
  $effect(() =>
    space?.setLayout({ exploring: stage.exploring, shelfTop, shelfMotion: stage.shelf?.motion ?? "scene", soft: stage.look !== "clear", journey: stage.journey }),
  );
  $effect(() => space?.setFound(stage.find));
  $effect(() => space?.setStarting(stage.starting));
  // It lights up as avalon wakes and goes out as it goes away.
  $effect(() => space?.setPower(stage.power));

  $effect(() => space?.setAwake(!stage.resting));

  /** Out of focus, as one small picture, `passed` ms on; to be copied at once. */
  export const picture = (passed: number) => space?.picture(passed / 1000) ?? null;
</script>

<canvas class="layer" bind:this={sky}></canvas>
<canvas class="layer" bind:this={names}></canvas>

<style>
  .layer {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
</style>
