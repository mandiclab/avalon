<script lang="ts">
  import { cue } from "../audio";
  import Hints from "../components/Hints.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { ownLamp, themeLamp, type Own } from "../padLight";
  import { setSetting, settings } from "../settings.svelte";
  import { themeById } from "../themes";

  // The light of a PlayStation controller: none, of the theme and the games, or
  // a colour of the user's own, mixed here while the controller shines in it.
  let { onBack }: { onBack: () => void } = $props();

  const WAYS = ["off", "auto", "own"] as const;
  const way = $derived(!settings.padLight ? "off" : settings.padOwn ? "own" : "auto");
  const own = $derived(settings.padColour);
  const css = (colour: number[]) => `rgb(${colour.join(" ")})`;
  const shines = $derived(way === "off" ? null : css(way === "own" ? ownLamp(own) : themeLamp(themeById(settings.theme))));

  /** What is mixed, in the order of `Own`: how far one press goes, and what the bar runs through. */
  const BARS = $derived([
    { name: say.padLight.hue, step: 5, least: 0, most: 355, said: `${own[0]}°`, runs: [0, 60, 120, 180, 240, 300, 360].map((hue) => css(ownLamp([hue, 100, 100]))) },
    { name: say.padLight.strength, step: 5, least: 0, most: 100, said: `${own[1]}%`, runs: [0, 100].map((purity) => css(ownLamp([own[0], purity, 100]))) },
    { name: say.padLight.brightness, step: 5, least: 10, most: 100, said: `${own[2]}%`, runs: [10, 100].map((bright) => css(ownLamp([own[0], own[1], bright]))) },
  ]);

  let at = $state(0);
  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = at + (action === "up" ? -1 : 1);
        if (next < 0 || next > (way === "own" ? BARS.length : 0)) return cue("bump");
        at = next;
        return;
      }
      case "left":
      case "right": {
        const step = action === "left" ? -1 : 1;
        return at === 0 ? choose(WAYS.indexOf(way) + step) : mix(at - 1, step);
      }
      case "confirm":
        return at === 0 ? choose((WAYS.indexOf(way) + 1) % WAYS.length) : cue("bump");
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }

  function choose(index: number) {
    const next = WAYS[index];
    if (!next) return cue("bump");
    setSetting("padLight", next !== "off");
    setSetting("padOwn", next === "own");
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
      { button: "move", label: at === 0 ? say.common.choose : say.padLight.mix },
      { button: "back", label: say.common.back },
    ]}
  />
</header>

<main style:--light={shines ?? "transparent"}>
  <!-- A DualSense from above, its light on both sides of the touchpad. -->
  <div class="pad" class:lit={shines}>
    <i></i>
    <svg viewBox="0 0 160 104" aria-hidden="true">
      <path class="body" d="M36 9c8-2 15-3 20-3l3 3h42l3-3c5 0 12 1 20 3 7 2 11 6 14 14l12 46c3 14 2 27-8 29-7 1-12-4-16-12l-8-16c-2-4-5-6-9-6H51c-4 0-7 2-9 6l-8 16c-4 8-9 13-16 12-10-2-11-15-8-29l12-46c3-8 7-12 14-14z" />
      <path class="part" d="M55 11h50l-3 25c-.4 2.5-1.5 3.5-4 3.5H62c-2.5 0-3.600-1-4-3.5z" />
      <circle class="part" cx="59" cy="54" r="8.5" /><circle class="part" cx="101" cy="54" r="8.5" />
      <path class="part" d="M34 22h5v6h6v5h-6v6h-5v-6h-6v-5h6z" />
      <circle class="part" cx="123" cy="21.5" r="3.200" /><circle class="part" cx="123" cy="39.5" r="3.200" /><circle class="part" cx="114" cy="30.5" r="3.200" /><circle class="part" cx="132" cy="30.5" r="3.200" />
      <path class="light" d="M51.5 11.5l3.200 26.5M108.5 11.5l-3.200 26.5" />
    </svg>
  </div>

  <ul>
    <li class="ways" class:focused={at === 0}>
      <span class="name">{say.padLight.colour}</span>
      <div class="choices">
        {#each WAYS as one (one)}
          <span class:chosen={one === way}>{say.padLight.ways[one]}</span>
        {/each}
      </div>
    </li>
    {#each BARS as { name, said, runs, least, most }, i (i)}
      <li class:focused={at === i + 1} class:dim={way !== "own"}>
        <span class="name">{name}</span>
        <div class="bar" style:background="linear-gradient(90deg, {runs.join(', ')})">
          <div class="ride" style:transform="translateX({((own[i] - least) / (most - least)) * 100}%)"><b></b></div>
        </div>
        <span class="said">{said}</span>
      </li>
    {/each}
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
    position: relative;
    width: 50vh;
    height: 32.5vh;
    margin-bottom: 3.4vh;
  }

  /* What the light throws around it. */
  .pad i {
    position: absolute;
    inset: -30% -20% -5%;
    background: radial-gradient(closest-side, var(--light), transparent);
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .lit i {
    opacity: 0.3;
  }

  svg {
    position: relative;
    width: 100%;
    height: 100%;
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .body {
    fill: rgb(10 11 18 / 0.72);
    stroke: rgb(244 244 245 / 0.75);
    stroke-width: 0.9;
  }

  .part {
    stroke: rgb(244 244 245 / 0.4);
    stroke-width: 0.8;
  }

  .light {
    stroke: var(--light);
    stroke-width: 2.4;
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
    height: 8vh;
    padding: 0 3vh;
    background: rgb(255 255 255 / 0.06);
    transition: opacity var(--motion-element) var(--ease-out);
  }

  li::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  li.focused::after {
    opacity: 1;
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
    margin: 2.4vh 0 0;
    font-size: 1.9vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.72);
  }
</style>
