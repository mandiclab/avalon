<script lang="ts">
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import Hints from "../components/Hints.svelte";
  import PadSign from "../components/PadSign.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { duration, textRise } from "../motion";
  import { takeSpots } from "../pointer.svelte";
  import { letPhonesGo, letPhonesIn, phones, phoneState, renewCode, type PhoneState } from "../phone.svelte";

  // A phone as the remote: the code its camera reads, how to, and the phones
  // that are connected. Nothing listens until it is turned on here; from then
  // on it does whenever avalon runs, and a phone that was in once gets in again.
  let { run, onBack }: { run: (what: () => Promise<unknown>) => unknown; onBack: () => void } = $props();

  let now = $state.raw<PhoneState | null>(null);
  /** The code was made anew just now. */
  let renewed = $state(false);
  /** Asked, and not answered yet. */
  let asking = $state(false);

  // The computer may come to a network while this is open.
  const LOOK_MS = 4000;
  $effect(() => {
    const look = () => phoneState().then((state) => (now = state), () => {});
    look();
    const timer = setInterval(look, LOOK_MS);
    return () => clearInterval(timer);
  });

  const change = (what: () => Promise<PhoneState>, after?: () => void) =>
    run(async () => {
      if (asking) return;
      asking = true;
      try {
        now = await what();
        after?.();
      } finally {
        asking = false;
      }
    });

  const options = $derived<{ label: string; run: () => void }[]>(
    !now
      ? []
      : now.on
        ? [
            {
              label: say.phone.renew,
              run: () => {
                cue("confirm");
                change(renewCode, () => (renewed = true));
              },
            },
            {
              label: say.phone.turnOff,
              run: () => {
                cue("toggleOff");
                renewed = false;
                change(letPhonesGo);
              },
            },
          ]
        : [
            {
              label: say.phone.turnOn,
              run: () => {
                cue("toggleOn");
                change(letPhonesIn);
              },
            },
          ],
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
      case "left":
      case "right": {
        const next = at + (action === "left" ? -1 : 1);
        if (next < 0 || next >= options.length) return cue("bump");
        cursor = next;
        return;
      }
      case "confirm":
        return options.length > 0 ? options[at].run() : cue("bump");
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }
</script>

<header>
  <ScreenTitle place="settings" name={say.phone.title} />
  <Hints
    hints={[
      { button: "confirm", label: say.common.select },
      { button: "back", label: say.common.back },
    ]}
  />
</header>

{#if now}
  <main in:fade={{ duration: duration.element }}>
    <div class="code">
      {#if now.code}
        {#key now.code[1]}
          <!-- Dark on white, with room around it: how cameras read it best. -->
          <svg viewBox="-3 -3 {now.code[0] + 6} {now.code[0] + 6}" shape-rendering="crispEdges" role="img" aria-label={now.address} in:fade={{ duration: duration.element }}>
            <path d={now.code[1]} />
          </svg>
        {/key}
      {:else}
        <span class="sign"><PadSign kind="phone" /></span>
        {#if now.on}<p class="none">{say.phone.noNetwork}</p>{/if}
      {/if}
    </div>

    <div class="said">
      {#if now.on}
        <ol>
          {#each say.phone.how as step, i (i)}
            <li><b>{i + 1}</b>{step}</li>
          {/each}
        </ol>
        <p class="quiet">{renewed ? say.phone.renewed : say.phone.sameWifi}</p>
      {:else}
        <p class="about">{say.phone.about}</p>
        <p class="quiet">{navigator.userAgent.includes("Windows") ? say.phone.asksOnce : say.phone.sameWifi}</p>
      {/if}

      <ul class="options" bind:this={list}>
        {#each options as { label }, i (label)}
          <li data-spot={i} class:focused={i === at} in:textRise>{label}</li>
        {/each}
      </ul>

      {#if now.on}
        <div class="phones">
          <h2>{phones.all.length > 0 ? say.phone.connected : say.phone.nobody}</h2>
          {#each phones.all as { key, name } (key)}
            <p in:textRise><span class="small"><PadSign kind="phone" /></span>{name}</p>
          {/each}
        </div>
      {/if}
    </div>
  </main>
{/if}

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
    inset: 20vh var(--edge) 8vh;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 9vh;
  }

  .code {
    flex: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3vh;
    width: 54vh;
    height: 54vh;
    background: rgb(255 255 255 / 0.04);
    box-shadow: inset 0 0 0 0.15vh var(--glass-line);
  }

  svg {
    display: block;
    width: 100%;
    height: 100%;
    background: #fff;
    fill: #05070c;
  }

  .sign {
    transform: scale(4.5);
    opacity: 0.5;
  }

  .none {
    margin-top: 5vh;
    font-size: 2.2vh;
  }

  .said {
    width: 74vh;
  }

  p,
  h2 {
    margin: 0;
  }

  ol {
    display: flex;
    flex-direction: column;
    gap: 2.4vh;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  ol li {
    display: flex;
    gap: 2.4vh;
    font-size: 2.8vh;
    font-weight: 600;
    line-height: 1.3;
  }

  ol b {
    flex: none;
    width: 2.4vh;
    font-weight: 300;
    opacity: 0.6;
  }

  .about {
    font-size: 2.8vh;
    font-weight: 600;
    line-height: 1.4;
  }

  .quiet {
    margin-top: 2.8vh;
    font-size: 2vh;
    font-weight: 500;
    line-height: 1.5;
    color: var(--text-dim);
  }

  .options {
    display: flex;
    gap: 2vh;
    margin: 4.5vh 0 0;
    padding: 0;
    list-style: none;
  }

  .options li {
    position: relative;
    min-width: 26vh;
    padding: 1.6vh 3vh;
    background: var(--glass);
    box-shadow: inset 0 0 0 0.15vh var(--glass-line);
    font-size: 2.3vh;
    font-weight: 700;
    text-align: center;
    white-space: nowrap;
  }

  .options li::after {
    content: "";
    position: absolute;
    inset: 0;
    background: var(--glass-chosen);
    outline: 0.35vh solid var(--accent);
    outline-offset: -0.15vh;
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .options li.focused::after {
    opacity: 1;
  }

  /* Its room is there from the start: nothing moves as one comes. */
  .phones {
    height: 13vh;
    margin-top: 4.5vh;
  }

  h2 {
    font-size: 2vh;
    font-weight: 600;
    color: var(--text-dim);
  }

  .phones p {
    display: flex;
    align-items: center;
    gap: 1.4vh;
    margin-top: 1.4vh;
    font-size: 2.4vh;
    font-weight: 600;
  }
</style>
