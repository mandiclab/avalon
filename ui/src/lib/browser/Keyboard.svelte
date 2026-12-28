<script lang="ts" module>
  /** What a keyboard writes into: it says what was pressed, the rest is up to whoever opened it. */
  export interface Typist {
    type: (text: string) => void;
    erase: () => void;
    enter: () => void;
    /** The text's own cursor, a letter to a side. */
    move: (by: 1 | -1) => void;
    /**
     * The D-pad up and down: through what is suggested, or the lines of a text.
     * Says where that led: to a suggestion (A then takes it), somewhere in the
     * text, or to nothing.
     */
    step: (by: 1 | -1) => "suggestion" | "text" | "nothing";
    /** A finger came onto that suggestion (`data-spot="suggestion …"`, counted from 0). */
    point?: (suggestion: number) => void;
    close: () => void;
  }

  /** How much of the screen's height it takes, in vh. */
  export const KEYBOARD_VH = 47;
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { cue } from "../audio";
  import Hints from "../components/Hints.svelte";
  import { input, onAction, STICK_DEAD_ZONE, takePad, type PadButton, type Stick } from "../input";
  import { say } from "../lang";
  import { duration, easing, surface } from "../motion";
  import { takeWriting } from "../phone.svelte";
  import { takeSpots } from "../pointer.svelte";
  import { HALF, keyAt, leaned, LAYOUTS, REST, ROWS, settle, type KeyCap, type Layout, type PlacedKey, type Side, type Spot } from "./keys";

  // The on-screen keyboard, for both thumbs. Each has its half and rests on the
  // middle of it: a circle that goes as far as its stick is leaned and comes
  // back when the stick is let go. The trigger on its side (or pressing the
  // stick) types the key under it, and A the one of the thumb moved last.
  // The D-pad never goes over the keys: up and down it goes through what is
  // suggested, which A then takes, and to the sides through the text. RB erases,
  // Y is the space, LB the capitals, X the symbols, the menu button is Enter
  // and B closes.
  // On a real keyboard there is nothing to draw: it types by itself.
  // Whatever opens it, a phone can write in its place (phone.svelte.ts).
  interface Props {
    typist: Typist;
    /** What Enter does. */
    enter: string;
    /** There is something to go through. */
    suggests?: boolean;
    /** What is written, for the phone: what for, and the text so far, where that is known. */
    what?: string;
    text?: string | null;
  }
  let { typist, enter, suggests = true, what = "", text = null }: Props = $props();

  $effect(() => takeWriting(untrack(() => typist), () => ({ what, text, enter })));

  const SIDES: Side[] = ["left", "right"];

  let layout = $state<Layout>("letters");
  /** For the next letter only, or until it is pressed again. */
  let shift = $state<"off" | "once" | "on">("off");

  /** The D-pad is on a suggestion: A takes it. */
  let away = $state(false);

  /** The place each thumb is over, and whether its stick is leaned. */
  const spots = $state<Record<Side, Spot>>({ left: REST.left, right: REST.right });
  const active = $state<Record<Side, boolean>>({ left: false, right: false });
  let lastSide: Side = "left";
  const under = $derived({ left: keyAt(layout, spots.left), right: keyAt(layout, spots.right) });

  // The keys, in vh. Between the two halves is a little more room.
  const KEY = 9.4;
  const TALL = 6.5;
  const SPACE = 0.7;
  const MIDDLE = 2;
  const left = (x: number) => x * (KEY + SPACE) + (x >= HALF ? MIDDLE : 0);

  /** Seconds in which a thumb goes most of the way: it answers at once, and comes home softer. */
  const GO_S = 0.03;
  const HOME_S = 0.075;
  /** How much a thumb is drawn to the middle of the key it is over. */
  const PULL = 0.6;
  /** Nearer than this, in keys, it is there. */
  const THERE = 0.002;
  const thumbs: Record<Side, HTMLElement | undefined> = $state({ left: undefined, right: undefined });
  const tips: Record<Side, HTMLElement | undefined> = $state({ left: undefined, right: undefined });
  const waves: Record<Side, HTMLElement | undefined> = $state({ left: undefined, right: undefined });
  /** Where each is drawn, in keys from its rest. */
  const drawn: Record<Side, { x: number; y: number }> = { left: { x: 0, y: 0 }, right: { x: 0, y: 0 } };

  function put(side: Side) {
    const rest = REST[side];
    const x = left(rest.x - 0.5) + KEY / 2 + drawn[side].x * (KEY + SPACE);
    const y = rest.row * (TALL + SPACE) + TALL / 2 + drawn[side].y * (TALL + SPACE);
    const thumb = thumbs[side];
    if (thumb) thumb.style.transform = `translate(${x}vh, ${y}vh)`;
  }
  $effect(() => SIDES.forEach(put));

  function follow(side: Side, stick: Stick, seconds: number) {
    const rest = REST[side];
    const to = leaned(stick.x, stick.y, STICK_DEAD_ZONE);
    const leans = to.x !== 0 || to.y !== 0;
    const before = spots[side];
    const key = leans ? { x: settle(to.x, before.x - rest.x), y: settle(to.y, before.row - rest.row) } : { x: 0, y: 0 };
    if (leans) {
      away = false;
      pointed = null;
      lastSide = side;
    }
    if (active[side] !== leans) active[side] = leans;
    if (key.x !== before.x - rest.x || key.y !== before.row - rest.row) {
      const last = under[side];
      spots[side] = { row: rest.row + key.y, x: rest.x + key.x };
      // Coming home by itself it makes no sound.
      if (leans && under[side] !== last) cue("move");
    }

    const at = drawn[side];
    const goal = { x: to.x + (key.x - to.x) * PULL, y: to.y + (key.y - to.y) * PULL };
    if (at.x === goal.x && at.y === goal.y) return;
    const part = 1 - Math.exp(-seconds / (leans ? GO_S : HOME_S));
    at.x += (goal.x - at.x) * part;
    at.y += (goal.y - at.y) * part;
    if (Math.hypot(goal.x - at.x, goal.y - at.y) < THERE) Object.assign(at, goal);
    put(side);
  }

  function go(button: "up" | "down" | "left" | "right") {
    cue("move");
    if (button === "left" || button === "right") typist.move(button === "left" ? -1 : 1);
    else away = typist.step(button === "down" ? 1 : -1) === "suggestion";
  }

  // A finger on the touchpad writes too: it goes to a key, or to what is suggested, and a tap types it.
  let pointed = $state<string | null>(null);
  const keyName = (key: PlacedKey) => `key ${key.row} ${key.x}`;
  const suggested = (spot: string) => (spot.startsWith("suggestion ") ? Number(spot.slice(11)) : null);

  const written = (key: PlacedKey) => ("text" in key.cap ? (shift === "off" ? key.cap.text : key.cap.text.toUpperCase()) : "");

  function type(key: PlacedKey) {
    away = false;
    if ("does" in key.cap) return perform(key.cap.does);
    typist.type(written(key));
    if (shift === "once") shift = "off";
    cue("move");
  }

  /** A thumb goes down on its key, and a ring goes out from it. */
  function tap(side: Side) {
    away = false;
    lastSide = side;
    tips[side]?.animate([{ transform: "scale(1)" }, { transform: "scale(0.84)", offset: 0.3 }, { transform: "scale(1)" }], { duration: 220, easing: easing.out });
    waves[side]?.animate([{ transform: "scale(0.9)", opacity: 0.55 }, { transform: "scale(1.55)", opacity: 0 }], { duration: duration.press, easing: easing.out });
    type(under[side]);
  }

  function confirm() {
    if (away) typist.enter();
    else tap(lastSide);
  }

  function perform(does: (KeyCap & { does: string })["does"]) {
    away = false;
    switch (does) {
      case "shift":
        shift = shift === "off" ? "once" : shift === "once" ? "on" : "off";
        return cue(shift === "off" ? "toggleOff" : "toggleOn");
      case "symbols":
        layout = layout === "letters" ? "symbols" : "letters";
        return cue("toggleOn");
      case "left":
      case "right":
        typist.move(does === "left" ? -1 : 1);
        return cue("move");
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
    if (again && !["rb", "y", "up", "down", "left", "right"].includes(button)) return;
    switch (button) {
      case "leftStick":
      case "lt":
        return tap("left");
      case "rightStick":
      case "rt":
        return tap("right");
      case "a":
        return confirm();
      case "x":
        return perform("symbols");
      case "y":
        return perform("space");
      case "lb":
        return perform("shift");
      case "rb":
        return perform("erase");
      case "menu":
        return perform("enter");
      case "up":
      case "down":
      case "left":
      case "right":
        return go(button);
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
      takeSpots({
        root: () => document.body,
        choose: (spot) => {
          const suggestion = suggested(spot);
          pointed = suggestion === null ? spot : null;
          if (suggestion === null) return;
          typist.point?.(suggestion);
          away = true;
        },
        press: (spot) => {
          const key = LAYOUTS[layout].find((key) => keyName(key) === spot);
          if (key) type(key);
          else if (suggested(spot) !== null) {
            cue("confirm");
            typist.enter();
          }
          return true;
        },
      }),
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

  const NAMES = { shift: say.keyboard.shift, left: say.keyboard.left, space: say.keyboard.space, right: say.keyboard.right, erase: say.keyboard.erase, enter: say.keyboard.enter };
  const ICONS = {
    shift: "M12 4.5L4.5 12H8.5v7h7v-7h4z",
    erase: "M8.5 5.5H21v13H8.5L3 12zM11.5 9l6 6M17.5 9l-6 6",
    left: "M14.5 5.5L8 12l6.5 6.5",
    space: "M5 10v4.5h14V10",
    right: "M9.5 5.5L16 12l-6.5 6.5",
    enter: "M19 5.5V13H5.5M10 8.5L5.5 13l4.5 4.5",
  };

</script>

{#snippet cap(key: PlacedKey, thumb: boolean)}
  {#if "text" in key.cap}
    {written(key)}
  {:else if key.cap.does === "symbols"}
    <span class="word">{layout === "letters" ? "#+=" : "abc"}</span>
  {:else if key.cap.does === "enter" && !thumb}
    <span class="word">{enter}</span>
  {:else}
    <svg viewBox="0 0 24 24" aria-label={NAMES[key.cap.does]}>
      <path d={ICONS[key.cap.does]} />
      {#if key.cap.does === "shift" && shift === "on"}<path d="M8.5 22h7" />{/if}
    </svg>
  {/if}
{/snippet}

{#if input.device !== "keyboard"}
  <!-- Global: in a block of its own its fade would not play when all of the search goes, and the keys would stay solid until the rest had faded. -->
  <div class="keyboard" style:height="{KEYBOARD_VH}vh" transition:surface|global={{ by: "24%" }} role="group" aria-label={say.keyboard.name}>
    <div class="keys" style:--key="{KEY}vh" style:--tall="{TALL}vh" style:--space="{SPACE}vh" style:width="{left(2 * HALF) - SPACE}vh" style:height="{ROWS * (TALL + SPACE) - SPACE}vh">
      {#each LAYOUTS[layout] as key (`${key.row} ${key.x}`)}
        <span
          class="key"
          data-spot={keyName(key)}
          class:quiet={!("text" in key.cap)}
          class:lit={("does" in key.cap && key.cap.does === "shift" && shift !== "off") || ("does" in key.cap && key.cap.does === "symbols" && layout === "symbols")}
          class:under={pointed === keyName(key) || SIDES.some((side) => active[side] && under[side] === key)}
          style:top="{key.row * (TALL + SPACE)}vh"
          style:left="{left(key.x)}vh"
          style:width="{left(key.x + key.width - 1) - left(key.x) + KEY}vh"
        >
          {@render cap(key, false)}
        </span>
      {/each}
      <!-- The thumbs. At rest dark glass with a white rim; leaned, all white. Each says what it is over, which it covers. -->
      {#each SIDES as side (side)}
        <div class="thumb" class:active={active[side]} class:aside={away} bind:this={thumbs[side]}>
          <div class="wave" bind:this={waves[side]}></div>
          <div class="tip" bind:this={tips[side]}>
            <span class="glass">{@render cap(under[side], true)}</span>
            <span class="white">{@render cap(under[side], true)}</span>
          </div>
        </div>
      {/each}
    </div>
    <Hints
      hints={[
        { button: "sticks", label: say.common.move },
        { button: "zoom", label: say.keyboard.type },
        ...(suggests ? [{ button: "volume", label: say.keyboard.suggestions } as const] : []),
        { button: "next", label: say.keyboard.erase },
        { button: "continue", label: say.keyboard.space },
        { button: "previous", label: say.keyboard.shift },
        { button: "pause", label: say.keyboard.symbols },
        { button: "options", label: enter },
        { button: "back", label: say.common.close },
      ]}
    />
  </div>
{/if}

<style>
  .keyboard {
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
  }

  .key {
    position: absolute;
    display: grid;
    height: var(--tall);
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

  .under {
    background: rgb(255 255 255 / 0.2);
  }


  .word {
    font-size: 1.9vh;
    font-weight: 700;
  }

  svg {
    width: 3vh;
    height: 3vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linejoin: miter;
  }

  /* Moved by its own place only, on the graphics card; its middle is at 0, 0. */
  .thumb {
    --size: 7.6vh;
    position: absolute;
    top: calc(var(--size) / -2);
    left: calc(var(--size) / -2);
    width: var(--size);
    height: var(--size);
    will-change: transform;
  }

  .tip {
    width: 100%;
    height: 100%;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  /* The D-pad is on a suggestion: A is for that. */
  .aside .tip {
    opacity: 0;
  }

  .glass,
  .white,
  .wave {
    position: absolute;
    inset: 0;
    border-radius: 50%;
  }

  .glass,
  .white {
    display: grid;
    place-items: center;
    font-size: 3.1vh;
    font-weight: 700;
  }

  .glass {
    background: radial-gradient(circle at 38% 28%, #39415c, #1b2034 75%);
    box-shadow:
      inset 0 0 0 0.25vh rgb(255 255 255 / 0.85),
      0 0.8vh 2vh rgb(0 0 0 / 0.4);
  }

  .white {
    background: radial-gradient(circle at 38% 28%, #fff 40%, #e3e7f1);
    color: #0a0d18;
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .active .white {
    opacity: 1;
  }

  .wave {
    background: #fff;
    opacity: 0;
  }
</style>
