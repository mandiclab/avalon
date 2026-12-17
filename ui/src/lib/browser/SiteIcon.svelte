<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import FallbackImage from "../components/FallbackImage.svelte";
  import { APPS } from "./apps";
  import { hostOf, type Site } from "./sites.svelte";

  // The sign of a site: an app's own mark, the icon the site gives itself, or
  // the first letter of its name. Fills whoever places it.
  let { site }: { site: Site } = $props();

  const host = $derived(hostOf(site.url));
  const app = $derived(APPS.find((app) => hostOf(app.url) === host));
</script>

{#if app}
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d={app.mark} /></svg>
{:else}
  <FallbackImage sources={site.icon.startsWith("https://") ? [convertFileSrc(site.icon, "remote")] : []} alt="">
    {#snippet fallback()}<span>{host.charAt(0).toUpperCase()}</span>{/snippet}
  </FallbackImage>
{/if}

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
</style>
