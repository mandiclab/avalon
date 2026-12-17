<script lang="ts" module>
  /** What a keyboard writes into: it says what was pressed, the rest is up to whoever opened it. */
  export interface Typist {
    type: (text: string) => void;
    erase: () => void;
    enter: () => void;
    /** The text's own cursor, a letter to a side. */
    move: (by: 1 | -1) => void;
    /** Up and down: through what is suggested, or the lines of a text. */
    step: (by: 1 | -1) => void;
    close: () => void;
  }

  /** How much of the screen's height it takes, in vh. */
  export const KEYBOARD_VH = 47;
</script>

<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { cue } from "../audio";
  import Hints from "../components/Hints.svelte";
  import { input, onAction, takePad, type PadButton, type Stick } from "../input";
  import { duration } from "../motion";
  import { COLUMNS, HOME, keyAt, LAYOUTS, ROWS, step, type Layout, type PlacedKey, type Spot } from "./keys";

  // The on-screen keyboard, for both thumbs: each stick moves a cursor of its
  // own from key to key, and pressing that stick (or pulling the trigger on
  // its side) types the key under it. A types with the stick moved last, so
  // one hand is enough too. X erases, Y is the space, LB the capitals, RB the
  // symbols, the D-pad moves in the text, the menu button is Enter and B closes.
  // On a real keyboard there is nothing to draw: it types by itself.
  let { typist, enter }: { typist: Typist; enter: string } = $props();

  type Side = "left" | "right";
  const SIDES: Side[] = ["left", "right"];

  let layout = $state<Layout>("letters");
  /** For the next letter only, or until it is pressed again. */
  let shift = $state<"off" | "once" | "on">("off");
  const spots = $state<Record<Side, Spot>>({ left: HOME.left, right: HOME.right });
  let lastSide: Side = "left";
  const chosen = $derived({ left: keyAt(layout, spots.left), right: keyAt(layout, spots.right) });
  const same = $derived(chosen.left === chosen.right);
  const blocks: Record<Side, HTMLElement | undefined> = $state({ left: undefined, right: undefined });

  // A stick pushed steps at once, then, held, goes on by itself, faster the
  // further it is pushed. It counts as let go well before its middle.
  const PUSH = 0.5;
  const LET_GO = 0.35;
  const FIRST_PAUSE_S = 0.24;
  const SLOW_S = 0.15;
  const FAST_S = 0.075;
  /** Across and down at once only when pushed well into the corner. */
  const CORNER = 0.55;
  const pushed: Record<Side, { direction: string; wait: number }> = { left: { direction: "", wait: 0 }, right: { direction: "", wait: 0 } };

  function follow(side: Side, { x, y }: Stick, seconds: number) {
    const state = pushed[side];
    const tilt = Math.hypot(x, y);
    if (tilt < (state.direction ? LET_GO : PUSH)) {
      state.direction = "";
      return;
    }
    const most = Math.max(Math.abs(x), Math.abs(y));
    const across = Math.abs(x) > most * CORNER ? Math.sign(x) : 0;
    const down = Math.abs(y) > most * CORNER ? Math.sign(y) : 0;
    const direction = `${across} ${down}`;
    if (direction === state.direction) {
      state.wait -= seconds;
      if (state.wait > 0) return;
      state.wait = SLOW_S + (FAST_S - SLOW_S) * Math.min(Math.max((tilt - PUSH) / (1 - PUSH), 0), 1);
    } else {
      // Turned on the way: it only goes on, without a new first step's pause.
      state.wait = state.direction ? SLOW_S : FIRST_PAUSE_S;
      state.direction = direction;
    }
    let next = spots[side];
    if (across) next = step(layout, next, across, 0);
    if (down) next = step(layout, next, 0, down);
    lastSide = side;
    if (next.row === spots[side].row && next.x === spots[side].x) return;
    const before = keyAt(layout, spots[side]);
    spots[side] = next;
    if (keyAt(layout, next) !== before) cue("move");
  }

  const written = (key: PlacedKey) => ("text" in key.cap ? (shift === "off" ? key.cap.text : key.cap.text.toUpperCase()) : "");

  function pressKey(side: Side) {
    const { cap } = chosen[side];
    lastSide = side;
    blocks[same ? "left" : side]?.animate([{ scale: 1 }, { scale: 0.86, offset: 0.3 }, { scale: 1 }], { duration: 170, easing: "ease-out" });
    if ("text" in cap) {
      typist.type(written(chosen[side]));
      if (shift === "once") shift = "off";
      cue("move");
    } else perform(cap.does);
  }

  function perform(does: "shift" | "symbols" | "space" | "erase" | "enter") {
    switch (does) {
      case "shift":
        shift = shift === "off" ? "once" : shift === "once" ? "on" : "off";
        return cue(shift === "off" ? "toggleOff" : "toggleOn");
      case "symbols":
        layout = layout === "letters" ? "symbols" : "letters";
        return cue("toggleOn");
      case "space":
        typist.type(" ");
        return cue("move");
      case "erase":
        typist.erase();
        return cue("move");
      case "enter":
        cue("confirm");
        return typist.enter();
    }
  }

  function press(button: PadButton, again: boolean) {
    // Held, only what one does many times over goes on.
    if (again && !["x", "y", "up", "down", "left", "right"].includes(button)) return;
    switch (button) {
      case "leftStick":
      case "lt":
        return pressKey("left");
      case "rightStick":
      case "rt":
        return pressKey("right");
      case "a":
        return pressKey(lastSide);
      case "x":
        return perform("erase");
      case "y":
        return perform("space");
      case "lb":
        return perform("shift");
      case "rb":
        return perform("symbols");
      case "menu":
        return perform("enter");
      case "left":
      case "right":
        cue("move");
        return typist.move(button === "left" ? -1 : 1);
      case "up":
      case "down":
        cue("move");
        return typist.step(button === "up" ? -1 : 1);
      case "b":
        cue("menuClose");
        return typist.close();
    }
  }

  function key(event: KeyboardEvent, down: boolean): boolean {
    if (!down) return false;
    const steps: Record<string, () => void> = {
      Enter: typist.enter,
      Escape: typist.close,
      Backspace: typist.erase,
      ArrowLeft: () => typist.move(-1),
      ArrowRight: () => typist.move(1),
      ArrowUp: () => typist.step(-1),
      ArrowDown: () => typist.step(1),
    };
    const written = event.key.length === 1 && (!event.ctrlKey || event.altKey);
    if (event.ctrlKey && event.key.toLowerCase() === "v") navigator.clipboard.readText().then(typist.type, () => {});
    else if (written) typist.type(event.key);
    else steps[event.key]?.();
    return true;
  }

  $effect(() => {
    const stops = [
      // Every action is this keyboard's while it is open, and the controller with them.
      onAction(() => {}),
      takePad({
        press,
        sticks: (left, right, seconds) => {
          follow("left", left, seconds);
          follow("right", right, seconds);
        },
        key,
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  const NAMES = { shift: "Shift", symbols: "Symbols", space: "Space", erase: "Erase", enter: "Enter" };
  const ICONS = {
    shift: "M12 4.5L4.5 12H8.5v7h7v-7h4z",
    erase: "M8.5 5.5H21v13H8.5L3 12zM11.5 9l6 6M17.5 9l-6 6",
    space: "M5 10v4.5h14V10",
  };

  // It rises from under the screen, and goes back there.
  const rise = (_node: Element) => ({
    duration: duration.element,
    easing: cubicOut,
    css: (_t: number, u: number) => `transform: translateY(${u * 100}%)`,
  });
</script>

{#if input.device !== "keyboard"}
  <div class="keyboard" style:height="{KEYBOARD_VH}vh" transition:rise role="group" aria-label="Keyboard">
    <div class="keys" style:--columns={COLUMNS} style:--rows={ROWS}>
      {#each LAYOUTS[layout] as key (`${key.row} ${key.x}`)}
        <span
          class="key"
          class:quiet={!("text" in key.cap)}
          class:lit={("does" in key.cap && key.cap.does === "shift" && shift !== "off") || ("does" in key.cap && key.cap.does === "symbols" && layout === "symbols")}
          style:grid-area="{key.row + 1} / {key.x + 1} / auto / span {key.width}"
        >
          {#if "text" in key.cap}
            {written(key)}
          {:else if key.cap.does === "symbols"}
            <span class="word">{layout === "letters" ? "#+=" : "abc"}</span>
          {:else if key.cap.does === "enter"}
            <span class="word">{enter}</span>
          {:else}
            <svg viewBox="0 0 24 24" aria-label={NAMES[key.cap.does]}>
              <path d={ICONS[key.cap.does]} />
              {#if key.cap.does === "shift" && shift === "on"}<path d="M8.5 22h7" />{/if}
            </svg>
          {/if}
        </span>
      {/each}
      <!-- The two cursors: white, and what they are over is seen through them in black. -->
      {#each SIDES as side (side)}
        {@const key = chosen[side]}
        <div
          class="cursor"
          class:gone={side === "right" && same}
          style:width="calc({key.width} * var(--key) + {key.width - 1} * var(--space))"
          style:transform="translate(calc({key.x} * (var(--key) + var(--space))), calc({key.row} * (var(--tall) + var(--space))))"
        >
          <div class="block" bind:this={blocks[side]}><span class={side}>{same ? "" : side === "left" ? "L" : "R"}</span></div>
        </div>
      {/each}
    </div>
    <Hints
      hints={[
        { button: "sticks", label: "Move, press to type" },
        { button: "pause", label: "Erase" },
        { button: "continue", label: "Space" },
        { button: "previous", label: "Shift" },
        { button: "next", label: "Symbols" },
        { button: "options", label: enter },
        { button: "back", label: "Close" },
      ]}
    />
  </div>
{/if}

<style>
  .keyboard {
    --key: 9.4vh;
    --tall: 6.5vh;
    --space: 0.7vh;
    position: fixed;
    z-index: 3;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2.2vh;
    background: linear-gradient(to top, rgb(5 7 14 / 0.98), rgb(9 12 24 / 0.96));
    box-shadow: 0 -0.15vh 0 rgb(255 255 255 / 0.1);
    will-change: transform;
  }

  .keys {
    position: relative;
    display: grid;
    grid-template: repeat(var(--rows), var(--tall)) / repeat(var(--columns), var(--key));
    gap: var(--space);
    /* The cursors are drawn against the keys, not the page behind. */
    isolation: isolate;
  }

  .key {
    display: grid;
    place-items: center;
    background: rgb(255 255 255 / 0.07);
    font-size: 2.7vh;
    font-weight: 600;
  }

  .quiet {
    background: rgb(255 255 255 / 0.035);
  }

  .lit {
    background: rgb(255 255 255 / 0.24);
  }

  .word {
    font-size: 1.9vh;
    font-weight: 700;
  }

  svg {
    width: 3vh;
    height: 3vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.6;
    stroke-linejoin: miter;
  }

  .cursor {
    position: absolute;
    top: 0;
    left: 0;
    height: var(--tall);
    mix-blend-mode: difference;
    will-change: transform;
    transition: transform 90ms var(--ease-out);
  }

  .cursor.gone {
    opacity: 0;
  }

  .block {
    width: 100%;
    height: 100%;
    background: #fff;
  }

  /* Whose cursor it is, small in its corner. */
  .block span {
    position: absolute;
    top: 0.6vh;
    font-size: 1.1vh;
    font-weight: 800;
    color: #000;
  }

  .block .left {
    left: 0.8vh;
  }

  .block .right {
    right: 0.8vh;
  }
</style>
