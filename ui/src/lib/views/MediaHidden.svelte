<script lang="ts">
  import { untrack } from "svelte";
  import { cue } from "../audio";
  import Hints from "../components/Hints.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { onAction, type Action } from "../input";
  import { KIND } from "../media/kinds";
  import { library, readLibrary, unhide } from "../media/library.svelte";
  import ListRow from "../media/ListRow.svelte";
  import Rows from "../media/Rows.svelte";

  // What the user hid in Media; A shows it again.
  let { run, onBack }: { run: (task: () => Promise<unknown>) => Promise<void>; onBack: () => void } = $props();

  let at = $state(0);
  const hidden = $derived(library.all?.hidden ?? []);
  untrack(() => library.all ?? run(readLibrary));
  $effect.pre(() => {
    if (at >= hidden.length) at = Math.max(hidden.length - 1, 0);
  });

  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = at + (action === "up" ? -1 : 1);
        if (!hidden[next]) return cue("bump");
        at = next;
        return;
      }
      case "confirm": {
        const one = hidden[at];
        if (!one) return cue("bump");
        cue("add");
        run(() => unhide($state.snapshot(one)));
        return;
      }
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }
</script>

<header>
  <ScreenTitle place="media" name="Hidden" />
  <Hints hints={[...(hidden.length > 0 ? [{ button: "confirm" as const, label: "Show again" }] : []), { button: "back", label: "Back" }]} />
</header>

<main>
  {#if hidden.length === 0}
    <p>Nothing is hidden. Hide a film, a series, an album or a video with its options button.</p>
  {:else}
    <Rows count={hidden.length} {at} rowVh={10.8} seen={7}>
      {#snippet row(i)}
        {@const one = hidden[i]}
        {#if one}<ListRow icon={KIND[one.kind].icon} name={one.name} line={KIND[one.kind].name} focused={i === at} />{/if}
      {/snippet}
    </Rows>
  {/if}
</main>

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
    inset: 17vh var(--edge) 0;
  }

  p {
    margin: 0;
    font-size: 2.2vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.72);
  }
</style>
