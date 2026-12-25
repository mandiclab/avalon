<script lang="ts">
  import { fade } from "svelte/transition";
  import Globe from "../components/Globe.svelte";
  import Hints from "../components/Hints.svelte";
  import { clock as clockOf } from "../format";
  import { say } from "../lang";
  import { duration } from "../motion";
  import { settings } from "../settings.svelte";
  import { HOUSE } from "../shapes";
  import { apps } from "./apps";
  import type { PageState } from "./page";
  import { hostOf, isKept, kept } from "./sites.svelte";
  import SiteIcon from "./SiteIcon.svelte";

  // The bar over a web page: back and on, the house (out to avalon's Home), the
  // globe (out to the browser's own page), where it is (pressed: where to go),
  // the bookmarks (the apps, then the user's own sites), and the star that adds
  // the page to them, which stays where it is as they grow. The cursor comes into it as into the page (Cursor.svelte).
  interface Props {
    page: PageState;
    height: number;
    shield: boolean;
    now: number;
    /** The keyboard is open: what the buttons do is said there. */
    quiet: boolean;
    /** What the cursor is on. */
    pointed: HTMLElement | null;
    onBack: () => void;
    onForward: () => void;
    onHome: () => void;
    onBrowser: () => void;
    onAddress: () => void;
    onKeep: () => void;
    onGo: (url: string) => void;
  }

  let { page, height, shield, now, quiet, pointed, onBack, onForward, onHome, onBrowser, onAddress, onKeep, onGo }: Props = $props();

  /** The user's own that there is room for. */
  const MOST_OWN = 6;

  const mine = $derived(isKept(page.url));
  /** A sign alone says its name under the bar. */
  let named = $state.raw<{ name: string; x: number } | null>(null);
  $effect(() => {
    // The star is called otherwise once it is pressed.
    void mine;
    const name = pointed?.dataset.name;
    const box = name ? pointed!.getBoundingClientRect() : null;
    named = name && box ? { name, x: box.left + box.width / 2 } : null;
  });
</script>

{#snippet sign(path: string)}
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>
{/snippet}

<header style:height="{height}vh" transition:fade={{ duration: duration.micro }}>
  <button class="sign" class:off={!page.canGoBack} tabindex="-1" data-name={say.common.back} aria-label={say.common.back} onclick={onBack}>{@render sign("M15 4.5L7.5 12l7.5 7.5")}</button>
  <button class="sign" class:off={!page.canGoForward} tabindex="-1" data-name={say.browser.forward} aria-label={say.browser.forward} onclick={onForward}>
    {@render sign("M9 4.5l7.5 7.5L9 19.5")}
  </button>
  <button class="sign" tabindex="-1" data-name={say.places.home} aria-label={say.places.home} onclick={onHome}>{@render sign(HOUSE)}</button>
  <button class="sign globe" tabindex="-1" data-name={say.browser.home} aria-label={say.browser.home} onclick={onBrowser}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><Globe active={false} /></svg>
  </button>
  <button class="where" tabindex="-1" data-name={say.browser.address} onclick={onAddress}>
    <span class="icon"><SiteIcon site={page} /></span>
    <span class="title">{page.title || hostOf(page.url)}</span>
    {#if page.url.startsWith("http:")}
      <span class="host unsafe">{say.browser.notSecure(hostOf(page.url))}</span>
    {:else}
      <span class="host">{hostOf(page.url)}</span>
    {/if}
  </button>
  <div class="marks">
    {#each apps() as app (app.id)}
      <button class="mark" tabindex="-1" data-name={app.name} aria-label={app.name} onclick={() => onGo(app.url)}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d={app.mark} /></svg>
      </button>
    {/each}
    {#each kept.sites.slice(0, MOST_OWN) as site (site.url)}
      <button class="mark" tabindex="-1" data-name={site.title || hostOf(site.url)} aria-label={site.title || hostOf(site.url)} onclick={() => onGo(site.url)}>
        <span class="own"><SiteIcon {site} plain /></span>
      </button>
    {/each}
  </div>
  <button class="sign" class:mine tabindex="-1" data-name={mine ? say.browser.removeSite : say.browser.addSite} aria-label={mine ? say.browser.removeSite : say.browser.addSite} onclick={onKeep}>
    {@render sign("M12 3.6l2.6 5.4 5.9.8-4.3 4.1 1 5.9-5.2-2.8-5.2 2.8 1-5.9L3.5 9.8l5.9-.8z")}
  </button>
  <div class="side">
    {#if !quiet}
      <Hints
        hints={[
          { button: "continue", label: say.places.search },
          { button: "options", label: say.common.menu },
        ]}
      />
    {/if}
    <!-- uBlock Origin's shield: whole while it is in the pages, struck through if it could not be had. -->
    <svg class="shield" class:off={!shield} viewBox="0 0 24 24" aria-label={shield ? say.browser.shieldOn : say.browser.shieldOff}>
      <path d="M12 2.5c3 2 5.5 2.8 8.5 3v6c0 5-3.5 8.2-8.5 10-5-1.8-8.5-5-8.5-10v-6c3-.2 5.5-1 8.5-3z" />
      {#if !shield}<path d="M3 21L21 3" />{/if}
    </svg>
    <span class="clock">{clockOf(new Date(now), settings.clock24)}</span>
  </div>
  <div class="loading" class:on={page.loading}></div>
</header>

{#if named}
  {#key named.name}
    <p class="name" style:top="{height + 0.8}vh" style:left="{named.x}px" in:fade={{ duration: duration.micro }}>{named.name}</p>
  {/key}
{/if}

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    display: flex;
    align-items: stretch;
    padding: 0 3vh 0 1.4vh;
    background: #090c16;
  }

  button {
    position: relative;
    display: grid;
    flex: none;
    place-items: center;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
  }

  /* What the cursor is on is lit, by the light's own opacity. */
  button::before {
    content: "";
    position: absolute;
    inset: 0.8vh 0;
    background: rgb(255 255 255 / 0.13);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  button:global([data-pointed])::before {
    opacity: 1;
  }

  button > :global(*) {
    position: relative;
  }

  .sign {
    width: 5.4vh;
  }

  .sign svg {
    width: 2.8vh;
    height: 2.8vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  /* Its lines are close together: thinner, it weighs as much as the house. */
  .globe svg {
    stroke-width: 1.4;
  }

  .off svg {
    opacity: 0.28;
  }

  .mine svg {
    fill: currentColor;
  }

  .where {
    display: flex;
    flex: 0 1 auto;
    align-items: center;
    gap: 1.4vh;
    min-width: 0;
    margin: 0 0.4vh;
    padding: 0 1.4vh;
  }

  .icon {
    flex: none;
    width: 2.8vh;
    height: 2.8vh;
    font-size: 2vh;
  }

  .title {
    overflow: hidden;
    font-size: 2vh;
    font-weight: 700;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .host {
    flex: none;
    font-size: 1.7vh;
    font-weight: 500;
    color: var(--text-dim);
  }

  .unsafe {
    color: #f0a35a;
  }

  .marks {
    display: flex;
    flex: none;
    margin-left: auto;
    padding-left: 2vh;
  }

  .mark {
    width: 4.9vh;
  }

  /* White signs alone, as the others in the bar. */
  .mark svg,
  .own {
    width: 2.3vh;
    height: 2.3vh;
  }

  .mark svg {
    fill: currentColor;
  }

  .own {
    font-size: 2vh;
  }

  .name {
    position: fixed;
    margin: 0;
    padding: 0.8vh 1.4vh;
    translate: -50% 0;
    background: rgb(9 12 24 / 0.96);
    font-size: 1.7vh;
    font-weight: 600;
    white-space: nowrap;
    pointer-events: none;
  }

  .side {
    display: flex;
    flex: none;
    align-items: center;
    gap: 2.6vh;
    padding-left: 2.6vh;
  }

  .side :global(.hints) {
    font-size: 1.7vh;
  }

  .shield {
    width: 2.6vh;
    height: 2.6vh;
    fill: var(--text);
  }

  .shield.off {
    fill: none;
    stroke: var(--danger);
    stroke-width: 1.8;
  }

  .clock {
    font-size: 2vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  /* A light going along the bar's lower edge while a page comes. */
  .loading {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 0.3vh;
    overflow: hidden;
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .loading.on {
    opacity: 1;
  }

  .loading::after {
    content: "";
    display: block;
    width: 35%;
    height: 100%;
    background: linear-gradient(to right, transparent, var(--accent), transparent);
  }

  .loading.on::after {
    animation: along 1.5s var(--ease-in-out) infinite;
  }

  @keyframes along {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(290%);
    }
  }
</style>
