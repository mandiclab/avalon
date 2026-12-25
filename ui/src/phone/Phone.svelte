<script lang="ts">
  import { fade } from "svelte/transition";
  import { explain, say } from "../lib/lang";
  import { duration } from "../lib/motion";
  import Along from "./Along.svelte";
  import Elsewhere from "./Elsewhere.svelte";
  import Game from "./Game.svelte";
  import Icon from "./Icon.svelte";
  import { startLine, tell, tv } from "./line.svelte";
  import Manual from "./Manual.svelte";
  import Player from "./Player.svelte";
  import Remote from "./Remote.svelte";
  import Touch from "./Touch.svelte";
  import Volume from "./Volume.svelte";
  import Write from "./Write.svelte";

  // The phone shows by itself what the television needs just then: a pad to
  // swipe over on the shelves, a cursor in the browser, a field while something
  // is written, what plays during a film, the game while one is played. The
  // button on top goes to the other thing it could show there, and back.

  type Screen = "remote" | "touch" | "write" | "player" | "game" | "along" | "elsewhere";

  $effect(startLine);

  const seen = $derived(tv.seen);
  const playing = $derived(seen?.page?.playing ?? null);

  const own = $derived.by((): Screen => {
    if (!seen) return "elsewhere";
    if (seen.me.plays) return "along";
    if (seen.page?.writing) return "write";
    switch (seen.place) {
      case "game":
        return "game";
      case "film":
        return "player";
      case "browser":
        return seen.page?.site?.tv ? "remote" : "touch";
      case "main":
        return "remote";
      default:
        return "elsewhere";
    }
  });
  /** The other one there is, if there is one. */
  const other = $derived.by((): Screen | null => {
    if (own === "player") return "remote";
    if (own === "game") return seen?.game?.mouse ? "touch" : "remote";
    if (own === "remote" || own === "touch") return playing ? "player" : seen?.game ? "game" : null;
    return null;
  });
  let turned = $state(false);
  // Somewhere else on the television it is again what is needed there.
  $effect(() => {
    void own;
    void seen?.place;
    turned = false;
  });
  const screen = $derived(turned && other ? other : own);

  const NAMES: Record<string, string> = { remote: say.phone.remote, touch: say.phone.remote, player: say.phone.toPlayer, game: say.phone.toGame };

  const FAILED_MS = 4000;
  $effect(() => {
    if (!tv.failed) return;
    const gone = setTimeout(() => (tv.failed = null), FAILED_MS);
    return () => clearTimeout(gone);
  });
  /** A PDF opens as the phone opens any; back from it this page is here again. */
  $effect(() => {
    if (tv.manual?.pdf) {
      const [page] = tv.manual.pages;
      tv.manual = null;
      location.assign(page);
    }
  });
</script>

<div class="phone" class:away={tv.line !== "on"}>
  <header>
    {#if other}
      {@const next = turned ? own : other}
      <button aria-label={NAMES[next]} onclick={() => (turned = !turned)}><Icon name={next === "touch" ? "remote" : (next as "remote")} /></button>
    {/if}
    <span class="name">avalon</span>
    {#if seen?.place === "main" && screen === "remote"}
      <button class="last" aria-label={say.phone.join} onclick={() => tell({ do: "play", on: true })}><Icon name="along" /></button>
    {/if}
  </header>

  {#if seen}
    {#key screen}
      <main in:fade={{ duration: duration.element }}>
        {#if screen === "remote"}
          <Remote {seen} />
        {:else if screen === "touch"}
          <Touch {seen} />
        {:else if screen === "write" && seen.page?.writing}
          <Write writing={seen.page.writing} />
        {:else if screen === "player" && playing}
          <Player {playing} film={seen.place === "film" ? seen.film : null} />
        {:else if screen === "game" && seen.game}
          <Game {seen} game={seen.game} />
        {:else if screen === "along"}
          <Along {seen} />
        {:else}
          <Elsewhere />
        {/if}
      </main>
    {/key}
    {#if seen.volume !== null && screen !== "write" && screen !== "along" && screen !== "touch"}
      <Volume level={seen.volume} />
    {/if}
  {/if}
</div>

{#if tv.manual && !tv.manual.pdf}
  <Manual pages={tv.manual.pages} onClose={() => (tv.manual = null)} />
{/if}

{#if tv.failed}
  <p class="failed" transition:fade={{ duration: duration.element }}>{explain(tv.failed)}</p>
{/if}

{#if tv.line !== "on"}
  <div class="waits" in:fade={{ duration: duration.element, delay: seen ? 600 : 0 }} out:fade={{ duration: duration.element }}>
    <span class="name">avalon</span>
    <p>{tv.line === "stranger" ? say.phone.stranger : tv.line === "lost" ? say.phone.lost : say.phone.connecting}</p>
  </div>
{/if}

<style>
  .phone {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    height: 100dvh;
    padding: env(safe-area-inset-top) var(--edge) calc(env(safe-area-inset-bottom) + 1.1rem);
  }

  .away {
    pointer-events: none;
  }

  header {
    position: relative;
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    height: 3.4rem;
  }

  .name {
    font-size: 1.35rem;
    font-weight: 250;
    letter-spacing: 0.34em;
    margin-right: -0.34em;
  }

  header button {
    position: absolute;
    left: -0.7rem;
    top: 0.3rem;
    display: grid;
    place-items: center;
    width: 2.8rem;
    height: 2.8rem;
  }

  header .last {
    left: auto;
    right: -0.7rem;
  }

  main {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 1rem;
    min-height: 0;
  }

  .failed {
    position: fixed;
    inset: auto var(--edge) calc(env(safe-area-inset-bottom) + 5rem);
    padding: 1rem;
    background: #1b2030;
    box-shadow: inset 0 0 0 1px var(--line);
    text-align: center;
  }

  .waits {
    position: fixed;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 1.6rem;
    padding: 2.5rem;
    background: rgb(7 9 16 / 0.92);
  }

  .waits .name {
    font-size: 2rem;
  }

  .waits p {
    max-width: 19rem;
    color: var(--dim);
    font-weight: 500;
    line-height: 1.5;
    text-align: center;
    text-wrap: balance;
  }
</style>
