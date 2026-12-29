<script lang="ts">
  import { cue } from "../audio";
  import Hints from "../components/Hints.svelte";
  import PadPicture from "../components/PadPicture.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { cursors } from "../cursors.svelte";
  import { onAction, type Action } from "../input";
  import { PAD_ROWS, PAD_ROW_STRENGTHS } from "../input/pads";
  import { say } from "../lang";
  import { takeSpots, tappable } from "../pointer.svelte";
  import { ownLamp, themeLamp, type Own } from "../padLight";
  import { setSetting, settings } from "../settings.svelte";
  import { themeById } from "../themes";

  // The light of a PlayStation controller: none, of the theme and the games, or
  // a colour of the user's own, mixed here while the controller shines in it. And
  // the white lights a DualSense has under its touchpad.
  let { onBack }: { onBack: () => void } = $props();

  const WAYS = ["off", "auto", "own"] as const;
  const way = $derived(!settings.padLight ? "off" : settings.padOwn ? "own" : "auto");
  const BARS_AT = 1;
  const own = $derived(settings.padColour);
  const css = (colour: number[]) => `rgb(${colour.join(" ")})`;
  const shines = $derived(way === "off" ? null : css(way === "own" ? ownLamp(own) : themeLamp(themeById(settings.theme))));

  /** The one it is seen on: that in hand, or else the first that has such a light. */
  const model = $derived.by(() => {
    const lit = cursors.there.filter(({ model }) => model === "ps4" || model === "ps5");
    return (lit.find(({ id }) => id === cursors.lead?.id) ?? lit[0])?.model ?? "ps5";
  });

  /** What is mixed, in the order of `Own`: how far one press goes, and what the bar runs through. */
  const BARS = $derived([
    { name: say.padLight.hue, step: 5, least: 0, most: 355, said: `${own[0]}°`, runs: [0, 60, 120, 180, 240, 300, 360].map((hue) => css(ownLamp([hue, 100, 100]))) },
    { name: say.padLight.strength, step: 5, least: 0, most: 100, said: `${own[1]}%`, runs: [0, 100].map((purity) => css(ownLamp([own[0], purity, 100]))) },
    { name: say.padLight.brightness, step: 5, least: 10, most: 100, said: `${own[2]}%`, runs: [10, 100].map((bright) => css(ownLamp([own[0], own[1], bright]))) },
  ]);

  /** The rows that are choices; between them the bars. */
  const WHITE = BARS_AT + 3;
  const STRENGTH = WHITE + 1;
  /** Dim ones are passed by. */
  const open = $derived([0, ...(way === "own" ? [1, 2, 3] : []), WHITE, ...(settings.padRow !== "nothing" ? [STRENGTH] : [])]);
  /** What the picture shows: a full battery, and the first player. */
  const white = $derived.by(() => {
    const lit = { nothing: [0, 0, 0, 0, 0], player: [0, 0, 1, 0, 0], battery: [1, 1, 1, 1, 0], all: [1, 1, 1, 1, 1] }[settings.padRow];
    return lit.map((on) => on * { low: 0.4, medium: 0.7, high: 1 }[settings.padRowStrength]);
  });

  let at = $state(0);
  let list: HTMLElement;
  $effect(() => {
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => list,
        here: () => `${at}`,
        choose: (spot) => (at = Number(spot)),
        slide: (spot, part) => {
          const which = Number(spot) - BARS_AT;
          const { step, least, most } = BARS[which];
          const next = Math.round((least + part * (most - least)) / step) * step;
          if (next !== own[which]) setSetting("padColour", own.map((one, i) => (i === which ? next : one)) as Own);
        },
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = open[open.indexOf(at) + (action === "up" ? -1 : 1)];
        if (next === undefined) return cue("bump");
        at = next;
        return;
      }
      case "left":
      case "right": {
        const step = action === "left" ? -1 : 1;
        return choices ? pick(chosen + step) : mix(at - BARS_AT, step);
      }
      case "confirm":
        return choices ? pick((chosen + 1) % choices.length) : cue("bump");
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }

  const choices = $derived(at === 0 ? WAYS : at === WHITE ? PAD_ROWS : at === STRENGTH ? PAD_ROW_STRENGTHS : null);
  const chosen = $derived(at === 0 ? WAYS.indexOf(way) : at === WHITE ? PAD_ROWS.indexOf(settings.padRow) : PAD_ROW_STRENGTHS.indexOf(settings.padRowStrength));

  function pick(index: number) {
    if (!choices?.[index]) return cue("bump");
    if (at === WHITE) return setSetting("padRow", PAD_ROWS[index]);
    if (at === STRENGTH) return setSetting("padRowStrength", PAD_ROW_STRENGTHS[index]);
    setSetting("padLight", WAYS[index] !== "off");
    setSetting("padOwn", WAYS[index] === "own");
  }

  function mix(which: number, by: number) {
    const { step, least, most } = BARS[which];
    let next = own[which] + by * step;
    // The hues are a circle.
    if (which === 0) next = (next + 360) % 360;
    if (next < least || next > most) return cue("bump");
    setSetting("padColour", own.map((part, i) => (i === which ? next : part)) as Own);
  }
</script>

<header>
  <ScreenTitle place="settings" name={say.settings.light.name} />
  <Hints
    hints={[
      { button: "move", label: choices ? say.common.choose : say.padLight.mix },
      { button: "back", label: say.common.back },
    ]}
  />
</header>

<main>
  <div class="pad">
    <PadPicture kind={model} light={shines ? "on" : "out"} colour={shines ?? "transparent"} row={white} />
  </div>

  {#snippet choice(row: number, name: string, ways: readonly string[], chosen: number, dim = false)}
    <li class="framed pane" data-spot={dim ? undefined : row} class:focused={at === row} class:dim>
      <span class="name">{name}</span>
      <div class="choices">
        {#each ways as one, i (one)}
          <span
            {@attach tappable(() => {
              if (dim) return;
              at = row;
              cue("move");
              pick(i);
            })}
            class:chosen={i === chosen}>{one}</span
          >
        {/each}
      </div>
    </li>
  {/snippet}

  <ul bind:this={list}>
    {@render choice(0, say.padLight.colour, WAYS.map((one) => say.padLight.ways[one]), WAYS.indexOf(way))}
    {#each BARS as { name, said, runs, least, most }, i (i)}
      <li class="framed pane" data-spot={way === "own" ? i + BARS_AT : undefined} class:focused={at === i + BARS_AT} class:dim={way !== "own"}>
        <span class="name">{name}</span>
        <div class="bar" data-slide style:background="linear-gradient(90deg, {runs.join(', ')})">
          <div class="ride" style:transform="translateX({((own[i] - least) / (most - least)) * 100}%)"><b></b></div>
        </div>
        <span class="said">{said}</span>
      </li>
    {/each}
    {@render choice(WHITE, say.padLight.white, PAD_ROWS.map((one) => say.padLight.rows[one]), PAD_ROWS.indexOf(settings.padRow))}
    {@render choice(STRENGTH, say.padLight.whiteStrength, PAD_ROW_STRENGTHS.map((one) => say.padLight.strengths[one]), PAD_ROW_STRENGTHS.indexOf(settings.padRowStrength), settings.padRow === "nothing")}
  </ul>
  <p>{say.padLight.players}</p>
</main>

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 5vh var(--edge) 0;
  }

  main {
    position: fixed;
    inset: 14vh 0 0;
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .pad {
    width: 42vh;
    margin-bottom: 2.6vh;
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: 1.2vh;
    width: 96vh;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    position: relative;
    display: flex;
    align-items: center;
    gap: 3vh;
    height: 6.8vh;
    padding: 0 3vh;
    background: rgb(255 255 255 / 0.06);
    transition: opacity var(--motion-element) var(--ease-out);
  }

  li.dim {
    opacity: 0.35;
  }

  .name {
    flex: none;
    width: 20vh;
    font-size: 2.4vh;
    font-weight: 700;
  }

  .choices {
    display: flex;
    flex: 1;
    justify-content: space-between;
    font-size: 2.2vh;
    font-weight: 600;
  }

  .choices span {
    opacity: 0.45;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .choices .chosen {
    opacity: 1;
  }

  .bar {
    flex: 1;
    height: 1.4vh;
  }

  .ride {
    transition: transform var(--motion-micro) var(--ease-out);
  }

  .bar b {
    display: block;
    width: 1vh;
    height: 3.2vh;
    margin: -0.9vh 0 0 -0.5vh;
    background: var(--text);
    outline: 0.3vh solid rgb(10 11 18 / 0.8);
  }

  .said {
    flex: none;
    width: 7vh;
    font-size: 2vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  p {
    margin: 2vh 0 0;
    font-size: 1.9vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.72);
  }
</style>
