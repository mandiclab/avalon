<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import FallbackImage from "../components/FallbackImage.svelte";
  import { APPS } from "./apps";
  import PlainIcon from "./PlainIcon.svelte";
  import { hostOf, type Site } from "./sites.svelte";

  // The sign of a site: an app's own mark, the icon the site gives itself, or
  // the first letter of its name. `plain`: a white mark whichever it is, as
  // avalon's own signs are. Fills whoever places it.
  let { site, plain = false }: { site: Site; plain?: boolean } = $props();

  const host = $derived(hostOf(site.url));
  const app = $derived(APPS.find((app) => hostOf(app.url) === host));
</script>

{#if app}
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d={app.mark} /></svg>
{:else if plain}
  <PlainIcon icon={site.icon} fallback={letter} />
{:else}
  <FallbackImage sources={site.icon.startsWith("https://") ? [convertFileSrc(site.icon, "remote")] : []} alt="" fallback={letter} />
{/if}

{#snippet letter()}<span class:plain>{host.charAt(0).toUpperCase()}</span>{/snippet}

<style>
  svg {
    display: block;
    width: 100%;
    height: 100%;
    fill: currentColor;
  }

  span {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    background: rgb(128 132 150 / 0.35);
    font-size: 0.8em;
    font-weight: 700;
  }

  .plain {
    background: none;
    font-size: 1em;
  }
</style>
