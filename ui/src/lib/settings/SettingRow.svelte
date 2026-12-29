<script lang="ts">
  import { cue } from "../audio";
  import Switch from "../components/Switch.svelte";
  import { say } from "../lang";
  import { tappable } from "../pointer.svelte";
  import { setSetting, settings } from "../settings.svelte";
  import { THEMES, themeById } from "../themes";
  import type { Row } from "./pages.svelte";

  // One setting, on one line: its name, and at the end what it is set to, a
  // switch, a volume's bar, the theme's colours or where it goes.
  interface Props {
    row: Row;
    focused: boolean;
    /** It has opened: what it is set to is seen inside. */
    open?: boolean;
    /** It stands in a card that is there already: another row's, or its own that opens. */
    bare?: boolean;
    /** It is inside another row: a setting of its own, or one of a list. */
    inner?: boolean;
    /** What there is to choose comes in the row itself: nothing opens. */
    inline?: boolean;
  }

  let { row, focused, open = false, bare = false, inner = false, inline = false }: Props = $props();
</script>

<div class="row framed pane" class:focused class:bare class:open class:inner class:inline class:pick={"pick" in row} class:picked={"pick" in row && row.picked}>
  {#if row.icon}<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={row.icon} /></svg>{/if}
  <span class="name">{row.name}</span>

  {#if "toggle" in row}
    <Switch on={settings[row.toggle]} label={row.name} />
  {:else if "flip" in row}
    <Switch on={row.on} label={row.name} />
  {:else if "level" in row}
    {#if row.level === 0}<span class="value">{say.common.off}</span>{/if}
    <div class="track" data-slide role="meter" aria-label={row.name} aria-valuenow={row.level * 100}>
      <div class="fill" style:transform="scaleX({row.level})"></div>
    </div>
  {:else if "theme" in row}
    <!-- The themes as small squares of their own light, the chosen one ringed. -->
    <span class="value">{themeById(settings.theme).name}</span>
    <div class="swatches" role="radiogroup" aria-label={row.name}>
      {#each THEMES as theme (theme.id)}
        <span
          class="swatch"
          class:picked={theme.id === settings.theme}
          {@attach tappable(() => {
            cue("move");
            setSetting("theme", theme.id);
          })}
          role="radio"
          aria-checked={theme.id === settings.theme}
          aria-label={theme.name}
          style:--light="rgb({theme.lights[0].replace(/\/.*/, '')})"
          style:--field={theme.field[0]}
        ></span>
      {/each}
    </div>
  {:else}
    {#if row.value}<span class="value">{row.value}</span>{/if}
    {#if "page" in row && !inline}
      <svg class="sign opens" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 9l7 7 7-7" /></svg>
    {:else if "open" in row}
      <svg class="sign" viewBox="0 0 24 24" aria-hidden="true"><path d="M9 5l7 7-7 7" /></svg>
    {:else if "pick" in row && row.picked}
      <svg class="sign" viewBox="0 0 24 24" role="img" aria-label={say.common.on}><path d="M4.5 12.5l5 5L19.5 7" /></svg>
    {/if}
  {/if}
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 2vh;
    height: 100%;
    padding: 0 var(--row-end, 3vh) 0 3vh;
    background: rgb(255 255 255 / 0.06);
    transition: transform var(--motion-element) var(--ease-out);
  }

  .row.bare {
    background: none;
  }

  .row.focused {
    transform: scale(1.015);
  }

  svg {
    flex: none;
    width: 3vh;
    height: 3vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.5;
    stroke-linejoin: miter;
  }

  .icon {
    width: 3.4vh;
    height: 3.4vh;
    margin-right: 0.4vh;
    stroke-width: 1.4;
  }

  /* On the line the switches end on. */
  .sign {
    margin-right: -0.8vh;
  }

  .name {
    flex: 1;
    min-width: 0;
    font-size: 2.5vh;
    font-weight: 700;
    white-space: nowrap;
  }

  /* What is inside is a step quieter than its title, and what there is to choose from one more. */
  .inner .name {
    font-size: 2.2vh;
    font-weight: 600;
    color: rgb(244 244 245 / 0.86);
  }

  .pick .name {
    font-size: 2.1vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.66);
  }

  .focused .name,
  .open .name,
  .picked .name {
    color: var(--text);
  }

  .value {
    overflow: hidden;
    max-width: 60vh;
    font-size: 2.1vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.66);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .focused .value {
    color: var(--text);
  }

  /* Opened, the sign turns over and the value makes way for what is inside. */
  .value,
  .opens {
    transition:
      opacity var(--motion-element) var(--ease-out),
      transform var(--motion-glide) var(--ease-scene);
  }

  .open .value {
    opacity: 0;
  }

  .open .opens {
    transform: scaleY(-1);
  }

  /* Volume: a thin track that fills from the left. */
  .track {
    width: 26vh;
    height: 0.6vh;
    background: rgb(255 255 255 / 0.18);
  }

  .fill {
    height: 100%;
    background: var(--accent);
    transform-origin: left;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .swatches {
    display: flex;
    gap: 1.6vh;
  }

  .swatch {
    width: 2.6vh;
    height: 2.6vh;
    background: radial-gradient(circle at 35% 30%, var(--light), var(--field) 85%);
    outline: 0.25vh solid transparent;
    outline-offset: 0.35vh;
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  .swatch.picked {
    outline-color: var(--accent);
  }
</style>
