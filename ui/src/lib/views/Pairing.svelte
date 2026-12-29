<script lang="ts">
  import { cue } from "../audio";
  import Hints from "../components/Hints.svelte";
  import PadPicture from "../components/PadPicture.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { onAction, type Action } from "../input";
  import type { PadModel } from "../input/pads";
  import { say } from "../lang";
  import { textRise } from "../motion";
  import { ownLamp, themeLamp } from "../padLight";
  import { pairAgain, pairControllers, pairing, pairingLine, turnBluetoothOn } from "../pairing.svelte";
  import { takeSpots } from "../pointer.svelte";
  import { settings } from "../settings.svelte";
  import { themeById } from "../themes";

  // Pairing a controller. Whatever asks to be paired is, for as long as this is
  // open: the one being paired cannot press anything yet. Until one is found
  // both kinds show which buttons to hold; then that one comes to the middle,
  // its light blinking as the real one's does, and shines when it is done. A
  // light goes along the line for as long as something is being waited for.
  let { run, onBack }: { run: (what: () => Promise<unknown>) => unknown; onBack: () => void } = $props();

  $effect(() => pairControllers(() => cue("add")));

  type Kind = "playstation" | "xbox";
  const KINDS: { kind: Kind; how: string }[] = $derived([
    { kind: "playstation", how: say.controllers.playstation },
    { kind: "xbox", how: say.controllers.xbox },
  ]);
  const last = $derived(pairing.bluetooth === "on" ? pairing.found.at(-1) : undefined);
  const lastKind = $derived<Kind | null>(!last ? null : /dualsense|dualshock|^wireless controller/i.test(last.name) ? "playstation" : "xbox");
  /** A DualShock 4 says only that it is a wireless controller. Those of an Xbox all have one name. */
  const lastModel = $derived<PadModel | Kind | null>(lastKind === "playstation" && !/dualsense/i.test(last!.name) ? "ps4" : lastKind);
  const done = $derived(last?.stage === "paired");
  const waits = $derived(pairing.bluetooth === "on" && !done);

  /** What a PlayStation one will shine in; the X of the others is white. */
  const colour = $derived.by(() => {
    if (lastKind !== "playstation" || !settings.padLight) return "var(--accent)";
    return `rgb(${(settings.padOwn ? ownLamp(settings.padColour) : themeLamp(themeById(settings.theme))).join(" ")})`;
  });

  const options = $derived<{ label: string; run: () => void }[]>(
    pairing.bluetooth === "off"
      ? [{ label: say.controllers.bluetoothOn, run: () => run(turnBluetoothOn) }]
      : pairing.found
          .filter(({ stage }) => stage === "known")
          .map(({ id, name }) => ({ label: say.controllers.again(name), run: () => run(() => pairAgain(id)) })),
  );
  let cursor = $state(0);
  const at = $derived(Math.min(cursor, options.length - 1));

  let list = $state<HTMLElement>();
  $effect(() => {
    const stops = [onAction(handle), takeSpots({ root: () => list, here: () => `${at}`, choose: (spot) => (cursor = Number(spot)) })];
    return () => stops.reverse().forEach((stop) => stop());
  });

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = at + (action === "up" ? -1 : 1);
        if (next < 0 || next >= options.length) return cue("bump");
        cursor = next;
        return;
      }
      case "confirm":
        if (options.length > 0) {
          cue("confirm");
          return options[at].run();
        }
        return done ? onBack() : cue("bump");
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }
</script>

<header>
  <ScreenTitle place="settings" name={say.settings.pairing.name} />
  <Hints
    hints={[
      ...(options.length > 0 ? [{ button: "confirm" as const, label: say.common.select }] : done ? [{ button: "confirm" as const, label: say.common.done }] : []),
      { button: "back", label: say.common.back },
    ]}
  />
</header>

<main>
  <div class="pads" class:dim={pairing.bluetooth !== "on"}>
    {#each KINDS as { kind, how } (kind)}
      {@const found = kind === lastKind}
      {@const asks = pairing.bluetooth === "on" && (!last || (found && (last.stage === "failed" || last.stage === "known")))}
      <figure class={kind} class:found class:gone={last && !found}>
        <PadPicture
          kind={found ? (lastModel ?? kind) : kind}
          colour={found ? colour : "var(--accent)"}
          light={found && last?.stage === "pairing" ? "blinks" : found && done ? "on" : "out"}
          {asks}
        />
        <figcaption class:asks>{how}</figcaption>
      </figure>
    {/each}
  </div>

  <div class="said" aria-live="polite">
    {#key pairingLine()}
      <p in:textRise>{pairingLine()}</p>
    {/key}
  </div>
  <div class="line" class:waits class:busy={last?.stage === "pairing"} class:done><i></i><b></b></div>

  <ul bind:this={list}>
    {#each options as { label }, i (label)}
      <li class="framed pane" data-spot={i} class:focused={i === at} in:textRise>{label}</li>
    {/each}
  </ul>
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
    inset: 22vh 0 0;
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .pads {
    position: relative;
    width: 100%;
    height: 42vh;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .dim {
    opacity: 0.35;
  }

  figure {
    position: absolute;
    left: 50%;
    width: 46vh;
    margin: 0 0 0 -23vh;
    transition:
      transform var(--motion-scene) var(--ease-out),
      opacity var(--motion-element) var(--ease-out);
  }

  .playstation {
    transform: translateX(-32vh);
  }

  .xbox {
    transform: translateX(32vh);
  }

  .found {
    transform: none;
  }

  .gone {
    opacity: 0;
  }

  figcaption {
    margin-top: 3.4vh;
    font-size: 2vh;
    font-weight: 500;
    line-height: 1.5;
    text-align: center;
    text-wrap: balance;
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  /* Not once its buttons are held already. */
  figcaption.asks {
    opacity: 1;
  }

  .said {
    display: grid;
    align-items: end;
    justify-items: center;
    height: 8vh;
  }

  p {
    margin: 0;
    max-width: 110vh;
    font-size: 2.8vh;
    font-weight: 600;
    line-height: 1.35;
    text-align: center;
    text-wrap: balance;
  }

  .line {
    position: relative;
    width: 64vh;
    height: 0.4vh;
    margin-top: 2.6vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.14);
  }

  .line i,
  .line b {
    position: absolute;
    inset: 0;
    opacity: 0;
  }

  .line i {
    width: 35%;
    background: linear-gradient(to right, transparent, var(--accent), transparent);
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .waits i {
    opacity: 0.7;
    animation: along 1500ms var(--ease-in-out) infinite;
  }

  .busy i {
    opacity: 1;
  }

  /* Paired: the line is full. */
  .line b {
    background: var(--accent);
    transform: scaleX(0);
    transform-origin: left;
  }

  .done b {
    opacity: 1;
    transform: none;
    transition: transform var(--motion-scene) var(--ease-out);
  }

  @keyframes along {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(290%);
    }
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: 2vh;
    margin: 5vh 0 0;
    padding: 0;
    list-style: none;
  }

  /* As the options of a menu. */
  li {
    position: relative;
    min-width: 48vh;
    padding: 1.6vh 3vh;
    background: var(--glass);
    box-shadow: inset 0 0 0 0.15vh var(--glass-line);
    font-size: 2.4vh;
    font-weight: 700;
    text-align: center;
    white-space: nowrap;
  }
</style>
