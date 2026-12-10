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
  // the class below that, and so on; the most recently played nearest. A
  // body's volume is in step with its hours, and the more played glow more.
  let { owned }: { games: Game[]; owned: Game[] } = $props();

  let sky: HTMLCanvasElement;
  let names: HTMLCanvasElement;
  let space = $state<Space>();

  onMount(() => {
    space = new Space(sky, names);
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
    stage.starting ? null : wholeScreen ? window.innerHeight : (stage.shelf?.top ?? null),
  );
  $effect(() =>
    space?.setLayout({ exploring: stage.exploring, shelfTop, shelfMotion: stage.shelf?.motion ?? "scene" }),
  );
  $effect(() => space?.setStarting(stage.starting));
  // It lights up as avalon wakes and goes out as it goes away.
  $effect(() => space?.setPower(stage.power));

  // A game's art covers the whole scene once it has faded in: the scene rests
  // behind it, and wakes the moment the art starts to leave (or a game starts,
  // or avalon goes away: then the scene shows alone).
  let behindArt = $state(false);
  $effect(() => {
    const alone = stage.starting || stage.power === "exit" || stage.power === "shutdown";
    if (!stage.game || alone) {
      behindArt = false;
      return;
    }
    const covered = setTimeout(() => (behindArt = true), duration.scene);
    return () => clearTimeout(covered);
  });
  $effect(() => space?.setAwake(!stage.covered && !behindArt));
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
