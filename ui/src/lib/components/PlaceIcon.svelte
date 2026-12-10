<script lang="ts" module>
  /** The places of the home row that are not games, each with its line icon. */
  export type Place = "addons" | "settings" | "library" | "home" | "add";
</script>

<script lang="ts">
  // The line icon of a place: on its tile in the home row and beside the title
  // of its screen, so both read as the same place. Thin white lines on a 24
  // grid, sharp joins; sized by whoever places it (stroke width: --stroke).
  let { place }: { place: Place } = $props();
</script>

<svg class="place" viewBox="0 0 24 24" aria-hidden="true">
  {#if place === "addons"}
    <!-- A puzzle piece: the body is the square, its knobs reach out of it. -->
    <path d="M4 6.8h3.9a2.6 2.6 0 1 1 5.2 0H17v3.9a2.6 2.6 0 1 1 0 5.2v3.9H4z" />
  {:else if place === "settings"}
    <!-- Two sliders, their square knobs set at different places. -->
    <path d="M3 7.5h10M17 7.5h4M13 5.5h4v4h-4zM3 16.5h4M11 16.5h10M7 14.5h4v4H7z" />
  {:else if place === "library"}
    <rect x="3.5" y="3.5" width="7" height="7" />
    <rect x="13.5" y="3.5" width="7" height="7" />
    <rect x="3.5" y="13.5" width="7" height="7" />
    <rect x="13.5" y="13.5" width="7" height="7" />
  {:else if place === "home"}
    <path d="M2 11.5L12 3l10 8.5M5.5 8.5v12h13v-12" />
  {:else}
    <path d="M12 4v16M4 12h16" />
  {/if}
</svg>

<style>
  .place {
    display: block;
    width: 100%;
    height: 100%;
    fill: none;
    stroke: var(--text);
    stroke-width: var(--stroke, 1);
    stroke-linejoin: miter;
  }
</style>
