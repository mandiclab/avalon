<script lang="ts">
  import { onMount } from "svelte";
  import { onPace, pace } from "../../lib/pace";
  import { THEMES } from "../../lib/themes";
  import { course, type Turn, type Way } from "./course";
  import Mark from "./Mark.svelte";

  // avalon's name in the dark, going from edge to edge, slowly and straight on.
  // Its light falls a little around it. Where it touches an edge that edge
  // glows for a moment, and it goes on in the colour of another of avalon's
  // themes. Now and then it meets a corner exactly: then a ring of light goes
  // out from there over the whole screen, and the stars it passes light up.
  //
  // A whole course, minutes long, is one animation on the graphics card; here
  // only its turns are waited for.

  /** How fast it goes along each edge (screen heights a second). */
  const SPEED = 0.09;
  /** How long the light of a corner lasts (ms). */
  const CORNER_MS = 9000;
  const STARS = 260;
  /** The ring is soft: it is drawn this small, and spread over the screen. */
  const RING_PX = 768;

  /** White in a little, so each of them shines in the dark. */
  const COLOURS = THEMES.map(({ tile: [light] }) => `color-mix(in oklab, ${light} 74%, white)`);

  let box: HTMLElement;
  let mover: HTMLElement;

  // Two of it, one in the colour that is and one in that to come, by turns.
  let colours = $state([Math.floor(Math.random() * COLOURS.length), 0]);
  let front = $state(0);
  /** The colours in the order they come, each before any comes again. */
  let left: number[] = [];
  function nextColour() {
    const now = colours[front];
    if (left.length === 0) left = COLOURS.map((_, i) => i).sort(() => Math.random() - 0.5);
    if (left[0] === now) left.push(left.shift()!);
    const next = left.shift()!;
    colours[1 - front] = next;
    front = 1 - front;
  }

  interface Touch {
    key: number;
    edge: Turn["edges"][number];
    /** The middle of it along that edge (px). */
    at: number;
    colour: string;
  }
  let touches = $state<Touch[]>([]);
  let corner = $state<{ key: number; x: number; y: number; colour: string } | null>(null);
  let count = 0;

  onMount(() => {
    let going: Animation | null = null;
    let timer = 0;

    function go(from: { x: number; y: number }, way: Way) {
      const [w, h] = [mover.offsetWidth, mover.offsetHeight];
      const [width, height] = [box.clientWidth - w, box.clientHeight - h];
      const turns = course(from, way, width, height, SPEED * box.clientHeight);
      const last = turns[turns.length - 1];
      const at = ({ x, y }: { x: number; y: number }) => `translate(${x}px, ${y}px)`;
      const steps = () => `steps(${Math.round((last.at * 1000) / pace.beat)})`;
      const mine = (going = mover.animate(
        [{ transform: at(from), offset: 0 }, ...turns.map((turn) => ({ transform: at(turn), offset: turn.at / last.at }))],
        { duration: last.at * 1000, easing: steps(), fill: "forwards" },
      ));
      const unpaced = onPace(() => mine.effect?.updateTiming({ easing: steps() }));

      const wait = (i: number) => {
        const turn = turns[i];
        timer = window.setTimeout(() => {
          touch(turn, w, h);
          if (i < turns.length - 1) return wait(i + 1);
          // Out of the corner again.
          unpaced();
          go(turn, [turn.x === 0 ? 1 : -1, turn.y === 0 ? 1 : -1]);
          mine.cancel();
        }, turn.at * 1000 - Number(mine.currentTime ?? 0));
      };
      wait(0);
    }

    function touch({ x, y, edges }: Turn, w: number, h: number) {
      nextColour();
      const colour = COLOURS[colours[front]];
      touches = [
        ...touches.slice(-3),
        ...edges.map((edge) => ({ key: ++count, edge, at: edge === "left" || edge === "right" ? y + h / 2 : x + w / 2, colour })),
      ];
      if (edges.length === 2) corner = { key: ++count, x: x === 0 ? 0 : box.clientWidth, y: y === 0 ? 0 : box.clientHeight, colour };
    }

    const begin = () => {
      clearTimeout(timer);
      going?.cancel();
      const some = () => 0.2 + Math.random() * 0.6;
      const way = (): 1 | -1 => (Math.random() < 0.5 ? 1 : -1);
      go({ x: (box.clientWidth - mover.offsetWidth) * some(), y: (box.clientHeight - mover.offsetHeight) * some() }, [way(), way()]);
    };
    begin();
    window.addEventListener("resize", begin);
    return () => {
      window.removeEventListener("resize", begin);
      clearTimeout(timer);
      going?.cancel();
    };
  });

  /** The stars a corner lights: drawn once, each a soft point. */
  function stars(canvas: HTMLCanvasElement) {
    const dpr = window.devicePixelRatio || 1;
    const [w, h] = [(canvas.width = Math.round(box.clientWidth * dpr)), (canvas.height = Math.round(box.clientHeight * dpr))];
    const context = canvas.getContext("2d")!;
    for (let i = 0; i < STARS; i++) {
      const [x, y] = [Math.random() * w, Math.random() * h];
      const near = Math.random() ** 4;
      const r = h * (0.0011 + near * 0.0034);
      const light = context.createRadialGradient(x, y, 0, x, y, r);
      light.addColorStop(0, `rgb(255 255 255 / ${0.45 + near * 0.55})`);
      light.addColorStop(0.35, `rgb(214 226 255 / ${0.22 + near * 0.3})`);
      light.addColorStop(1, "rgb(200 215 255 / 0)");
      context.fillStyle = light;
      context.fillRect(x - r, y - r, 2 * r, 2 * r);
    }
  }

  /** A ring goes out to the far corner, and the stars come up behind it and go again. */
  function ring(node: HTMLCanvasElement) {
    const context = node.getContext("2d")!;
    const half = RING_PX / 2;
    const light = context.createRadialGradient(half, half, 0, half, half, half);
    for (const [at, alpha] of [[0.5, 0], [0.7, 0.05], [0.82, 0.14], [0.92, 0.42], [0.96, 0.22], [1, 0]]) light.addColorStop(at, `rgb(255 255 255 / ${alpha})`);
    context.fillStyle = light;
    context.fillRect(0, 0, RING_PX, RING_PX);
    context.globalCompositeOperation = "source-in";
    context.fillStyle = getComputedStyle(node).color;
    context.fillRect(0, 0, RING_PX, RING_PX);
    node.animate([{ transform: "scale(0)" }, { transform: "scale(1)" }], { duration: CORNER_MS * 0.6, easing: "cubic-bezier(0.25, 0.6, 0.45, 1)", fill: "forwards" });
    node.animate([{ opacity: 0 }, { opacity: 1, offset: 0.12 }, { opacity: 0 }], { duration: CORNER_MS * 0.6, easing: "linear", fill: "forwards" });
  }
  function rise(node: HTMLElement) {
    node.animate([{ opacity: 0 }, { opacity: 1, offset: 0.3 }, { opacity: 0.9, offset: 0.6 }, { opacity: 0 }], { duration: CORNER_MS, easing: "ease-in-out", fill: "forwards" }).finished.then(
      () => (corner = null),
      () => {}, // The screen was touched.
    );
  }
</script>

<div class="dark" bind:this={box} aria-hidden="true">
  {#if corner}
    {#key corner.key}
      <canvas class="stars" use:stars use:rise></canvas>
      <canvas class="ring" width={RING_PX} height={RING_PX} style:left="{corner.x}px" style:top="{corner.y}px" style:color={corner.colour} use:ring></canvas>
    {/key}
  {/if}
  {#each touches as { key, edge, at, colour } (key)}
    <div class="touch {edge}" style:--at="{at}px" style:color={colour} onanimationend={() => (touches = touches.filter((touch) => touch.key !== key))}></div>
  {/each}
  <div class="mover" bind:this={mover}>
    {#each colours as colour, i (i)}
      <div class="one" class:shown={i === front} style:color={COLOURS[colour]}>
        <div class="glow"></div>
        <Mark />
      </div>
    {/each}
  </div>
</div>

<style>
  .dark {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: #010205;
  }

  .mover {
    position: absolute;
    top: 0;
    left: 0;
    display: grid;
    will-change: transform;
  }

  /* The one to come fades in over the one that goes. */
  .one {
    grid-area: 1 / 1;
    position: relative;
    opacity: 0;
    transition: opacity var(--motion-scene) var(--ease-scene);
  }

  .one.shown {
    opacity: 1;
  }

  .glow,
  .touch {
    /* It thins out evenly, so it is nowhere seen to end. */
    background: radial-gradient(
      closest-side,
      currentColor,
      color-mix(in srgb, currentColor 58%, transparent) 25%,
      color-mix(in srgb, currentColor 24%, transparent) 50%,
      color-mix(in srgb, currentColor 6%, transparent) 75%,
      transparent
    );
  }

  /* What light it gives the dark round it. */
  .glow {
    position: absolute;
    inset: -38vh -40vh;
    opacity: 0.17;
  }

  /* Where it touched: a glow lying along that edge. */
  .touch {
    --long: 84vh;
    --deep: 15vh;
    position: absolute;
    opacity: 0;
    animation: touch 2200ms var(--ease-out);
  }

  .left,
  .right {
    top: calc(var(--at) - var(--long) / 2);
    width: var(--deep);
    height: var(--long);
  }

  .top,
  .bottom {
    left: calc(var(--at) - var(--long) / 2);
    width: var(--long);
    height: var(--deep);
  }

  .left {
    left: calc(var(--deep) / -2);
  }

  .right {
    right: calc(var(--deep) / -2);
  }

  .top {
    top: calc(var(--deep) / -2);
  }

  .bottom {
    bottom: calc(var(--deep) / -2);
  }

  @keyframes touch {
    8% {
      opacity: 0.85;
    }
  }

  .stars {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    opacity: 0;
  }

  /* Round the corner, as wide as to reach the farthest one. */
  .ring {
    --size: 440vh;
    position: absolute;
    width: var(--size);
    height: var(--size);
    margin: calc(var(--size) / -2) 0 0 calc(var(--size) / -2);
    opacity: 0;
  }
</style>
