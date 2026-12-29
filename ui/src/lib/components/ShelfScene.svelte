<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { duration } from "../motion";
  import { onPace, pace } from "../pace";
  import { stage } from "../stage.svelte";

  // The scenes of the shelves' themes, behind every view: each a page of the
  // addon that brought it, sandboxed like every addon. The one Home asks for
  // (`stage.scene`) comes in over the one before it, which stays whole beneath
  // until it is covered, so nothing shows between two; it goes when the shelf
  // does. A scene is told whether it is seen (`{ type: "scene", shown }`), so
  // it rests when it is not; whether it is there at all, for a menu over it
  // only stills it; and avalon's beat, so they draw in the same frames.
  //
  // A game that stands in a box of such a theme starts in its scene: that one
  // stays, or comes, and is told that a game is starting.
  //
  // Getting a page ready holds the graphics card up (a twentieth of a second),
  // which would be seen as a hitch on the step to its shelf. So the pages of
  // the pinned shelves are made once, one after another while avalon wakes,
  // and stay.
  let { scenes }: { scenes: string[] } = $props();

  /** A scene needs a moment to draw itself once its page is there. */
  const DRAWING_MS = 400;

  const frames = $state<Record<string, HTMLIFrameElement>>({});
  let loaded = $state<string[]>([]);
  /** In view, from the bottom up: the one asked for, and what it has yet to cover. */
  let stack = $state<string[]>([]);
  /** How far forward each stands: the last to come is in front, also as it goes. */
  const depth = $state<Record<string, number>>({});
  let front = 0;

  const wanted = $derived(stage.power === "on" && !stage.journey ? (stage.starting ? (stage.startScene?.scene ?? null) : stage.scene) : null);
  /** The pages there are: those already made, the next one to make, and whichever is asked for. Always in the same
      order, as a page that is moved starts anew. */
  const pages = $derived.by(() => {
    const next = scenes.find((src) => !loaded.includes(src));
    return [...new Set([...scenes.filter((src) => loaded.includes(src)), ...(next ? [next] : []), ...stack])].sort();
  });

  $effect(() => {
    const src = wanted;
    untrack(() => {
      if (!src) stack = [];
      // Back to the one beneath: what came over it goes again.
      else if (stack.includes(src)) stack = stack.slice(0, stack.indexOf(src) + 1);
      else {
        depth[src] = ++front;
        stack = [...stack, src];
      }
    });
  });

  // Once the top one has fully come, the others are covered and may go.
  const whole = $derived(stack.length > 0 && loaded.includes(stack[stack.length - 1]));
  $effect(() => {
    const top = stack[stack.length - 1];
    if (!whole) {
      stage.sceneShows = false;
      return;
    }
    stage.sceneShows = true;
    if (stack.length === 1) return;
    const arrived = setTimeout(() => (stack = [top]), duration.scene + DRAWING_MS);
    return () => clearTimeout(arrived);
  });

  // Only scenes in view run, and none while something covers them or another window is in front.
  let inFront = $state(document.hasFocus());
  // A game starting takes the focus long before it can be seen: its scene goes on until avalon steps aside.
  const awake = $derived(!stage.away && !stage.covered && !stage.settled && (stage.starting !== null || (inFront && stage.page === null)));
  const beatNow = () => ({ every: pace.beat, at: performance.timeOrigin + pace.grid });
  let beat = $state.raw(beatNow());
  $effect(() => onPace(() => (beat = beatNow())));
  $effect(() => {
    for (const src of loaded) {
      const there = stack.includes(src);
      frames[src]?.contentWindow?.postMessage({ type: "scene", shown: awake && there, there, starting: stage.starting !== null && src === wanted, beat }, "*");
    }
  });

  // A scene knows the games of its own shelf, and where the cursor is among them. On its way out it keeps them.
  $effect(() => {
    const told = stage.starting ? stage.startScene : stage.sceneGames;
    if (!told || !loaded.includes(told.scene)) return;
    const { scene, games, chosen } = told;
    frames[scene]?.contentWindow?.postMessage({ type: "games", games: $state.snapshot(games), chosen }, "*");
  });

  /** Pages that went (their shelf was unpinned, their addon switched off) are made anew if they come back. */
  $effect(() => {
    const there = pages;
    untrack(() => {
      if (loaded.some((src) => !there.includes(src))) loaded = loaded.filter((src) => there.includes(src));
    });
  });

  onMount(() => () => (stage.sceneShows = false));
</script>

<svelte:window onfocus={() => (inFront = true)} onblur={() => (inFront = false)} />

<div class="scenes" aria-hidden="true">
  {#each pages as src (src)}
    <iframe
      title=""
      sandbox="allow-scripts"
      tabindex="-1"
      {src}
      class:shown={stack.includes(src) && loaded.includes(src)}
      style:z-index={depth[src] ?? 0}
      bind:this={frames[src]}
      onload={() => (loaded = [...loaded.filter((other) => other !== src), src])}
    ></iframe>
  {/each}
  <!-- Darker at the top, so the player and the profile stay clear on any scene. -->
  <div class="top" class:shown={wanted !== null && !stage.starting}></div>
</div>

<style>
  .scenes {
    position: fixed;
    inset: 0;
    isolation: isolate;
    pointer-events: none;
  }

  iframe {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
    pointer-events: none;
  }

  .top {
    position: absolute;
    inset: 0 0 auto;
    z-index: 2147483647;
    height: 26vh;
    background: linear-gradient(to bottom, rgb(0 0 0 / 0.55), rgb(0 0 0 / 0.3) 45%, transparent);
  }

  .top,
  iframe {
    opacity: 0;
    transition: opacity var(--motion-scene) var(--ease-scene);
  }

  .shown {
    opacity: 1;
  }
</style>
