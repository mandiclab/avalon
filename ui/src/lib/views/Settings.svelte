<script lang="ts">
  import { cue } from "../audio";
  import Hints from "../components/Hints.svelte";
  import PlaceIcon from "../components/PlaceIcon.svelte";
  import Switch from "../components/Switch.svelte";
  import { onAction, type Action } from "../input";
  import { setSetting, settings, type Settings } from "../settings.svelte";
  import { play } from "../audio";

  // Settings: one long row per setting, one under the other, like the addon
  // manager: its icon, name and what it does, and on the right a pill switch
  // (A flips it) or a volume bar (left/right). Up/down choose, B goes back.
  interface Props {
    /** Opens the hidden games, where they can be shown again. */
    onHiddenGames: () => void;
    onBack: () => void;
  }

  let { onHiddenGames, onBack }: Props = $props();

  type KeysOf<T> = { [K in keyof Settings]: Settings[K] extends T ? K : never }[keyof Settings];
  // A row flips a setting with its switch, sets a volume, or opens a screen of its own.
  type Row = { name: string; description: string } & (
    | { key: KeysOf<boolean> }
    | { volume: KeysOf<number> }
    | { open: () => void }
  );

  const rows: Row[] = [
    { volume: "sounds", name: "Sounds", description: "Soft sounds when moving, choosing and opening menus" },
    { volume: "ambient", name: "Ambient music", description: "The theme's quiet music, while no game is chosen" },
    { key: "vibration", name: "Vibration", description: "Light controller vibration as you move and choose" },
    { key: "clock24", name: "24-hour clock", description: "Off: 12-hour clock with AM and PM" },
    { key: "invertRotation", name: "Invert rotation", description: "Exploring the theme, the right stick turns and tilts the other way" },
    { open: () => onHiddenGames(), name: "Hidden games", description: "Games you hid. Show them again from here" },
  ];

  // Each row's line icon on a 24 grid, by its name.
  const ICONS: Record<string, string> = {
    Sounds: "M4 9h4l5-4v14l-5-4H4zM16.5 9a4 4 0 0 1 0 6M19 6.5a7.5 7.5 0 0 1 0 11",
    "Ambient music": "M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
    // A controller as it is (two grips, a pad and two buttons), shaking: an arc each side.
    Vibration:
      "M9 8h6c1.8 0 3 1.2 3.3 3l.8 4.6c.2 1.3-.7 2.4-2 2.4-.8 0-1.5-.5-1.8-1.2l-.7-.8H9.4l-.7.8c-.3.7-1 1.2-1.8 1.2-1.3 0-2.2-1.1-2-2.4l.8-4.6C6 9.2 7.2 8 9 8zM8.6 10.9v2.6M7.3 12.2h2.6M15.3 11.3h1v1h-1zM16.8 12.8h1v1h-1zM3.1 10.8q-.8 1.6 0 3.2M20.9 10.8q.8 1.6 0 3.2M1.6 9.6q-1.4 2.8 0 5.6M22.4 9.6q1.4 2.8 0 5.6",
    "24-hour clock": "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3.5 2",
    "Invert rotation": "M20 12a8 8 0 1 1-2.6-5.9M20 3.5v4h-4",
    "Hidden games": "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M4 20L20 4",
  };

  const VOLUME_STEP = 0.1;

  let index = $state(0);
  const focusedRow = $derived(rows[index]);

  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = Math.min(Math.max(index + (action === "up" ? -1 : 1), 0), rows.length - 1);
        if (next === index) cue("bump");
        index = next;
        break;
      }
      case "left":
      case "right": {
        const row = rows[index];
        if (!("volume" in row)) return cue("bump");
        const step = action === "left" ? -VOLUME_STEP : VOLUME_STEP;
        const next = Math.round(Math.min(Math.max(settings[row.volume] + step, 0), 1) * 10) / 10;
        if (next === settings[row.volume]) return cue("bump");
        setSetting(row.volume, next);
        // A sound at the new level answers the step (the ambient is heard as it changes).
        cue(null);
        // After the new volume has reached the audio engine.
        if (row.volume === "sounds") setTimeout(() => play("move"));
        break;
      }
      case "confirm": {
        const row = rows[index];
        if ("open" in row) return row.open();
        if ("volume" in row) return cue("bump");
        setSetting(row.key, !settings[row.key]);
        cue(settings[row.key] ? "toggleOn" : "toggleOff");
        break;
      }
      case "back":
        onBack();
        break;
    }
  }
</script>

<header>
  <h1><span class="symbol"><PlaceIcon place="settings" /></span>Settings</h1>
  <Hints
    hints={[
      "volume" in focusedRow
        ? { button: "move", label: "Volume" }
        : { button: "confirm", label: "open" in focusedRow ? "Open" : "Toggle" },
      { button: "back", label: "Back" },
    ]}
  />
</header>

<main class="settings">
  <ul class="rows" style:--index={index}>
    {#each rows as row, i (row.name)}
      <li class="row" class:focused={index === i}>
        <div class="plate"></div>
        <svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS[row.name] ?? ""} /></svg>
        <div class="text">
          <span class="name">{row.name}</span>
          <span class="description">{row.description}</span>
        </div>
        {#if "key" in row}
          <Switch on={settings[row.key]} label={row.name} />
        {:else if "volume" in row}
          <div class="volume" role="meter" aria-label={row.name} aria-valuenow={settings[row.volume] * 100}>
            <span class="value">{settings[row.volume] === 0 ? "Off" : `${Math.round(settings[row.volume] * 100)}%`}</span>
            <div class="track"><div class="fill" style:transform="scaleX({settings[row.volume]})"></div></div>
          </div>
        {:else}
          <svg class="open" viewBox="0 0 24 24" aria-hidden="true"><path d="M9 5l7 7-7 7" /></svg>
        {/if}
      </li>
    {/each}
  </ul>
</main>

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6vh var(--edge) 0;
  }

  /* The place's own icon beside its name, as on its tile in the home row. */
  h1 {
    display: flex;
    align-items: center;
    gap: 1.4vh;
    margin: 0;
    font-size: 3.4vh;
    font-weight: 600;
  }

  .symbol {
    --stroke: 1.5;
    width: 3.6vh;
    height: 3.6vh;
  }

  .settings {
    position: fixed;
    inset: 0;
    padding: 17vh var(--edge) 0;
    overflow: hidden;
    mask-image: linear-gradient(transparent 14vh, #000 18vh);
  }

  /* The list slides so the focused row stays in view past the fifth row. */
  .rows {
    display: flex;
    flex-direction: column;
    gap: 2.2vh;
    margin: 0;
    padding: 1vh 0;
    list-style: none;
    transform: translateY(calc(max(var(--index) - 4, 0) * -12.2vh));
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* A focused row grows a little on every side, like a focused game. */
  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2.6vh;
    height: 10vh;
    padding: 0 3vh;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .row.focused {
    z-index: 1;
    transform: scale(1.025);
  }

  /* The row's surface and outline. */
  .plate {
    position: absolute;
    inset: 0;
    background: rgb(255 255 255 / 0.06);
    outline: 0.35vh solid transparent;
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  .focused .plate {
    outline-color: var(--accent);
  }

  /* The setting's line icon, as thin as the tiles' icons. */
  .icon {
    position: relative;
    flex: none;
    width: 3.6vh;
    height: 3.6vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.4;
    stroke-linejoin: miter;
  }

  .text {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 0.6vh;
    flex: 1;
    min-width: 0;
  }

  .name {
    font-size: 2.4vh;
    font-weight: 700;
  }

  /* A row that opens a screen of its own: a thin arrow instead of a switch. */
  .open {
    position: relative;
    width: 3vh;
    height: 3vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.5;
    stroke-linejoin: miter;
  }

  /* Volume: a thin track that fills from the left, its level written beside it. */
  .volume {
    position: relative;
    display: flex;
    align-items: center;
    gap: 1.6vh;
  }

  .value {
    min-width: 5vh;
    text-align: right;
    font-size: 1.8vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .track {
    width: 22vh;
    height: 0.6vh;
    background: rgb(255 255 255 / 0.18);
  }

  .fill {
    height: 100%;
    background: var(--accent);
    transform-origin: left;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .description {
    font-size: 1.6vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.75);
  }
</style>
