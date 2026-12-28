<script lang="ts" module>
  // Where the cursor was, so coming back from a page (or from Home) lands there.
  const remembered = { key: "search" };
</script>

<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { cue } from "../audio";
  import Address from "../browser/Address.svelte";
  import { apps, type WebApp } from "../browser/apps";
  import { artistOf, isVideo, sawPicture, web, type Tab } from "../browser/playing.svelte";
  import SiteIcon from "../browser/SiteIcon.svelte";
  import { hostOf, kept, type Site } from "../browser/sites.svelte";
  import FallbackImage from "../components/FallbackImage.svelte";
  import Hints from "../components/Hints.svelte";
  import Progress from "../components/Progress.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { onAction, type Action, type Direction } from "../input";
  import { say } from "../lang";
  import { nextInDirection, placeIn } from "../navigation";
  import { Led, takeSpots } from "../pointer.svelte";

  // The browser's own page: where to go. The search on top, under it the tabs that
  // stayed as it was left, the apps, then the sites the user put here. A page opens over avalon, in a window of
  // its own (browser/Web.svelte), and B there comes back here.
  interface Props {
    /** An address anew, or a tab again. */
    onOpen: (url: string, tab?: number) => void;
    /** The options button: on a tab, an app or a site of the user's, or on the browser itself (none of them). */
    onOptions: (on: { tab?: Tab; app?: WebApp; site?: Site }) => void;
    onBack: () => void;
  }

  let { onOpen, onOptions, onBack }: Props = $props();

  /** The search, a tab (keyOf), an app (its id) or a site (its address). */
  const keyOf = (tab: Tab) => `tab:${tab.id}`;
  let chosen = $state(remembered.key);
  let writing = $state(false);
  let root = $state<HTMLElement>();

  const shown = $derived(apps());
  const app = $derived(shown.find((app) => app.id === chosen));
  const own = $derived(kept.sites.find((site) => site.url === chosen));
  /** Where the cursor was among the tabs: one closed leaves it on the next. */
  let tabAt = $state(0);
  const tab = $derived(web.tabs.find((tab) => keyOf(tab) === chosen) ?? (chosen.startsWith("tab:") ? web.tabs[Math.min(tabAt, web.tabs.length - 1)] : undefined));
  // A chosen site that was taken off leaves the cursor on the search, as does the last tab, closed.
  const focus = $derived(tab ? keyOf(tab) : app || own ? chosen : "search");
  $effect(() => {
    remembered.key = focus;
    if (tab) [chosen, tabAt] = [focus, web.tabs.indexOf(tab)];
  });

  $effect(() => {
    // The keyboard answers while an address is written.
    if (writing) return;
    const stops = [
      onAction(handle),
      takeSpots({ root: () => root, here: () => focus, choose: (key) => (chosen = key), scroll: (_, y) => led.by((y / innerHeight) * 100), led }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  /** Pressed with the cursor. */
  function press(key: string) {
    chosen = key;
    const again = web.tabs.find((tab) => keyOf(tab) === key);
    if (key === "search") write();
    else if (again) open(again.url, again.id);
    else open(shown.find((app) => app.id === key)?.url ?? key);
  }

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down":
      case "left":
      case "right":
        return go(action);
      case "confirm":
        return press(focus);
      case "options":
        cue("menuOpen");
        return onOptions({ tab, app, site: own });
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
      chosen = web.tabs.length ? keyOf(web.tabs[0]) : shown[0].id;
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

  function open(url: string, tab?: number) {
    cue("enter");
    writing = false;
    onOpen(url, tab);
  }

  // The page slides up as the cursor goes down among the sites, and by the rows of
  // tabs there is no room for: beside the apps two fit, beside the sites one.
  const ROW_VH = 13;
  const SITES_PER_ROW = 4;
  const TAB_ROW_VH = 12;
  const TABS_PER_ROW = 3;
  const tabRows = $derived(Math.ceil(web.tabs.length / TABS_PER_ROW));
  const lowerBy = (siteRows: number) => siteRows * ROW_VH + Math.max(0, tabRows - (siteRows ? 1 : 2)) * TAB_ROW_VH;
  const lowered = $derived(own ? lowerBy(1 + Math.floor(kept.sites.indexOf(own) / SITES_PER_ROW)) : app ? lowerBy(0) : 0);
  /** Two fingers on a touchpad take it (vh). */
  const led = new Led(() => lowered, () => lowerBy(Math.ceil(kept.sites.length / SITES_PER_ROW)));
</script>

<header>
  <ScreenTitle place="browser" name={say.places.browser} />
  <Hints
    hints={[
      { button: "confirm", label: focus === "search" ? say.browser.write : tab ? say.browser.goBack : say.common.open },
      { button: "options", label: say.common.options },
      { button: "back", label: say.common.back },
    ]}
  />
</header>

<main>
  <div class="slide" class:led={led.at !== null} bind:this={root} style:transform="translateY({-led.now}vh)">
    <button class="search framed pane" class:focused={focus === "search"} tabindex="-1" data-key="search" data-spot="search" onclick={() => press("search")}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.3 15.3L21 21" /></svg>
      {say.browser.hint}
    </button>

    {#if web.tabs.length > 0}
      <div class="tabs" style:--across={Math.min(web.tabs.length, TABS_PER_ROW)}>
        {#each web.tabs as tab (tab.id)}
          {@const { url, page: title, icon, picture } = tab}
          {@const key = keyOf(tab)}
          <button class="site tab framed pane" class:focused={focus === key} tabindex="-1" data-key={key} data-spot={key} onclick={() => press(key)}>
            <span class="picture" class:wide={isVideo(tab)}>
              {#key picture}
                <FallbackImage sources={picture ? [convertFileSrc(picture, "remote")] : []} alt="" onSeen={(image) => sawPicture(picture, image)}>
                  {#snippet fallback()}<span class="icon"><SiteIcon site={{ url, title, icon }} /></span>{/snippet}
                </FallbackImage>
              {/key}
            </span>
            <span class="text">
              <span class="name">{tab.title || title || hostOf(url)}</span>
              <span class="host">
                {#if tab.media}{artistOf(tab) ? `${artistOf(tab)} · ` : ""}{tab.playing ? say.browser.playing(tab.site) : say.browser.paused(tab.site)}{:else}{hostOf(url)}{/if}
              </span>
            </span>
            {#if tab.media && tab.duration}<span class="line"><Progress now={tab} plain /></span>{/if}
          </button>
        {/each}
      </div>
    {/if}

    <div class="apps" class:nine={shown.length > 8}>
      {#each shown as app (app.id)}
        <button class="app framed" class:focused={focus === app.id} tabindex="-1" data-key={app.id} data-spot={app.id} style:--light={app.light} style:--depth={app.depth} onclick={() => press(app.id)}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d={app.mark} /></svg>
          <span>{app.name}</span>
        </button>
      {/each}
    </div>

    {#if kept.sites.length > 0}
      <h2>{say.browser.mySites}</h2>
      <div class="sites">
        {#each kept.sites as site (site.url)}
          <button class="site framed pane" class:focused={focus === site.url} tabindex="-1" data-key={site.url} data-spot={site.url} onclick={() => press(site.url)}>
            <span class="icon"><SiteIcon {site} /></span>
            <span class="text">
              <span class="name">{site.title}</span>
              <span class="host">{hostOf(site.url)}</span>
            </span>
          </button>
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

  /* Two fingers take it along: close behind them, and softly to its end. */
  .slide.led {
    transition-duration: var(--motion-micro);
  }

  button {
    border: 0;
    color: inherit;
    font: inherit;
    text-align: left;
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

  .focused {
    z-index: 1;
    transform: scale(1.06);
  }

  .search.focused,
  .tab.focused {
    transform: scale(1.015);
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

  /* As wide as the search together, up to three in a row. */
  .tabs {
    display: grid;
    grid-template-columns: repeat(var(--across), 1fr);
    gap: 2vh;
    margin-top: 2vh;
  }

  .tab {
    height: 10vh;
    padding-left: 1.2vh;
  }

  .line {
    --dot: 0.36vh;
    --line: 0.36vh;
    position: absolute;
    right: 0;
    bottom: 0;
    left: 0;
  }

  .picture {
    display: grid;
    flex: none;
    place-items: center;
    width: 7.6vh;
    height: 7.6vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.06);
  }

  .wide {
    width: 13.5vh;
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
