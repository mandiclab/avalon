<script lang="ts" module>
  // Where the cursor was, so coming back from a page (or from Home) lands there.
  const remembered = { key: "search" };
</script>

<script lang="ts">
  import { cue } from "../audio";
  import Address from "../browser/Address.svelte";
  import { apps, type WebApp } from "../browser/apps";
  import SiteIcon from "../browser/SiteIcon.svelte";
  import { hostOf, kept, type Site } from "../browser/sites.svelte";
  import Hints from "../components/Hints.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { onAction, type Action, type Direction } from "../input";
  import { say } from "../lang";
  import { nextInDirection, placeIn } from "../navigation";

  // The browser's own page: where to go. The search on top, under it the apps,
  // then the sites the user put here. A page opens over avalon, in a window of
  // its own (browser/Web.svelte), and B there comes back here.
  interface Props {
    onOpen: (url: string) => void;
    /** The options button: on a site of the user's, or on the browser itself (null). */
    onOptions: (site: Site | null, app: WebApp | null) => void;
    onBack: () => void;
  }

  let { onOpen, onOptions, onBack }: Props = $props();

  /** The search, an app (its id) or a site (its address). */
  let chosen = $state(remembered.key);
  let writing = $state(false);
  let root = $state<HTMLElement>();

  const shown = $derived(apps());
  const app = $derived(shown.find((app) => app.id === chosen));
  const own = $derived(kept.sites.find((site) => site.url === chosen));
  // A chosen site that was taken off leaves the cursor on the search.
  const focus = $derived(app || own ? chosen : "search");
  $effect(() => {
    remembered.key = focus;
  });

  $effect(() => {
    // The keyboard answers while an address is written.
    if (!writing) return onAction(handle);
  });

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down":
      case "left":
      case "right":
        return go(action);
      case "confirm":
        if (focus === "search") return write();
        return open(app?.url ?? focus);
      case "options":
        cue("menuOpen");
        return onOptions(own ?? null, app ?? null);
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }

  function go(direction: Direction) {
    // From the search, which is over all of them, to the first.
    if (focus === "search" && direction === "down") {
      cue("move");
      chosen = shown[0].id;
      return;
    }
    const within = root;
    if (!within) return;
    const places = [...within.querySelectorAll<HTMLElement>("[data-key]")].map((element) => ({
      ...placeIn(within, element),
      key: element.dataset.key!,
    }));
    const from = places.find((place) => place.key === focus);
    const next = from && nextInDirection(from, places, direction);
    if (!next) return cue("bump");
    chosen = next.key;
  }

  function write() {
    cue("menuOpen");
    writing = true;
  }

  function open(url: string) {
    cue("enter");
    writing = false;
    onOpen(url);
  }

  // The page slides up as the cursor goes down among the sites.
  const ROW_VH = 13;
  const SITES_PER_ROW = 4;
  const lowered = $derived(own ? 1 + Math.floor(kept.sites.indexOf(own) / SITES_PER_ROW) : 0);
</script>

<header>
  <ScreenTitle place="browser" name={say.places.browser} />
  <Hints
    hints={[
      { button: "confirm", label: focus === "search" ? say.browser.write : say.common.open },
      { button: "options", label: say.common.options },
      { button: "back", label: say.common.back },
    ]}
  />
</header>

<main>
  <div class="slide" bind:this={root} style:transform="translateY({-lowered * ROW_VH}vh)">
    <div class="search" class:focused={focus === "search"} data-key="search">
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.3 15.3L21 21" /></svg>
      {say.browser.hint}
    </div>

    <div class="apps" class:nine={shown.length > 8}>
      {#each shown as app (app.id)}
        <div class="app" class:focused={focus === app.id} data-key={app.id} style:--light={app.light} style:--depth={app.depth}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d={app.mark} /></svg>
          <span>{app.name}</span>
        </div>
      {/each}
    </div>

    {#if kept.sites.length > 0}
      <h2>{say.browser.mySites}</h2>
      <div class="sites">
        {#each kept.sites as site (site.url)}
          <div class="site" class:focused={focus === site.url} data-key={site.url}>
            <span class="icon"><SiteIcon {site} /></span>
            <span class="text">
              <span class="name">{site.title}</span>
              <span class="host">{hostOf(site.url)}</span>
            </span>
          </div>
        {/each}
      </div>
    {/if}
  </div>
</main>

{#if writing}
  <Address onGo={open} onClose={() => (writing = false)} />
{/if}

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 1;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 5vh var(--edge) 0;
  }

  main {
    position: fixed;
    inset: 0;
    padding: 17vh var(--edge) 0;
    overflow: hidden;
    mask-image: linear-gradient(transparent 13vh, #000 16.5vh);
  }

  .slide {
    position: relative;
    display: flex;
    flex-direction: column;
    width: 138vh;
    max-width: 100%;
    margin: 0 auto;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* What can be chosen grows a little, like a game in its row, and its white
     edge comes by its opacity. */
  .search,
  .app,
  .site {
    position: relative;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .search::after,
  .app::after,
  .site::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused {
    z-index: 1;
    transform: scale(1.06);
  }

  .search.focused {
    transform: scale(1.015);
  }

  .focused::after {
    opacity: 1;
  }

  .search {
    display: flex;
    align-items: center;
    gap: 2vh;
    height: 8.4vh;
    padding: 0 2.8vh;
    background: rgb(255 255 255 / 0.08);
    font-size: 2.4vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.75);
  }

  .search svg {
    width: 3.2vh;
    height: 3.2vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.6;
  }

  /* Four over four, or five over four; each row as wide as the search. */
  .apps {
    display: grid;
    grid-template-columns: repeat(20, 1fr);
    gap: 2vh;
    margin-top: 3.4vh;
  }

  .app {
    display: grid;
    grid-column: span 5;
    place-items: center;
    height: 18.5vh;
    background: radial-gradient(130% 150% at 22% 0%, var(--light), var(--depth) 85%);
  }

  .nine .app:nth-child(-n + 5) {
    grid-column: span 4;
  }

  .app svg {
    width: 7.4vh;
    height: 7.4vh;
    margin-bottom: 1.8vh;
    fill: #fff;
  }

  .app span {
    position: absolute;
    bottom: 1.5vh;
    left: 1.8vh;
    font-size: 1.8vh;
    font-weight: 700;
  }

  h2 {
    margin: 4vh 0 1.8vh;
    font-size: 2.2vh;
    font-weight: 600;
  }

  .sites {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 2vh;
    padding-bottom: 6vh;
  }

  .site {
    display: flex;
    align-items: center;
    gap: 1.6vh;
    min-width: 0;
    height: 11vh;
    padding: 0 2vh;
    background: rgb(255 255 255 / 0.07);
  }

  .icon {
    flex: none;
    width: 4.4vh;
    height: 4.4vh;
    font-size: 3vh;
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 0.5vh;
    min-width: 0;
  }

  .name,
  .host {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .name {
    font-size: 1.9vh;
    font-weight: 700;
  }

  .host {
    font-size: 1.5vh;
    font-weight: 500;
    opacity: 0.65;
  }
</style>
