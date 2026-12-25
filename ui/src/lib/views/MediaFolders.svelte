<script lang="ts">
  import { untrack } from "svelte";
  import { cue } from "../audio";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import type { MenuOption } from "../components/Menu.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import FolderPicker from "../media/FolderPicker.svelte";
  import { FOLDER, KIND } from "../media/kinds";
  import { addFolders, library, readLibrary, removeFolder, type Kind, type Source } from "../media/library.svelte";
  import ListRow from "../media/ListRow.svelte";
  import { listSpots, takeSpots } from "../pointer.svelte";
  import Rows from "../media/Rows.svelte";

  // The folders of one part of Media: only those the user added to it. The last
  // row adds others.
  interface Props {
    kind: Kind;
    /** Straight to picking a folder, and back once it is picked. */
    adding: boolean;
    onMenu: (title: string, options: MenuOption[]) => void;
    /** A menu is open over it. */
    covered: boolean;
    run: (task: () => Promise<unknown>) => Promise<void>;
    onBack: () => void;
  }

  let { kind, adding, onMenu, covered, run, onBack }: Props = $props();

  // svelte-ignore state_referenced_locally
  let picking = $state(adding);
  let at = $state(0);
  const sources = $derived(library.all?.sources.filter((source) => source.kind === kind) ?? []);

  untrack(() => library.all ?? run(readLibrary));

  $effect(() => {
    if (covered || picking) return;
    const stops = [onAction(handle), takeSpots(listSpots(() => list, (row) => (at = row)))];
    return () => stops.reverse().forEach((stop) => stop());
  });
  let list = $state<Rows>();

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = at + (action === "up" ? -1 : 1);
        if (next < 0 || next > sources.length) return cue("bump");
        at = next;
        return;
      }
      case "confirm":
      case "options":
        return sources[at] ? options(sources[at]) : action === "confirm" ? add() : cue("bump");
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }

  function add() {
    cue("enter");
    picking = true;
  }

  function options(source: Source) {
    onMenu(source.path, [
      {
        label: KIND[kind].remove,
        icon: "M5 5l14 14M19 5L5 19",
        run: () => {
          cue("remove");
          run(() => removeFolder(source));
        },
      },
    ]);
  }

  function pick(paths: string[]) {
    // They may take a while to go through; that shows where the folders are.
    run(() => addFolders(kind, paths));
    if (adding) return onBack();
    at = sources.length;
    picking = false;
  }

  const said = ({ here, files }: Source) => (!here ? say.media.notConnected : library.looking && files === 0 ? say.media.looking : say.counted[kind === "series" ? "episodes" : kind](files));

  /** What is in it that this part does not show. */
  function leftOut({ others }: Source): string | undefined {
    if (others === 0) return undefined;
    if (kind === "films") return say.media.alsoEpisodes(say.counted.episodes(others));
    return say.media.notShown(say.counted.videos(others));
  }

  const hints = $derived.by((): Hint[] => [
    { button: "confirm", label: sources[at] ? say.common.options : say.common.add },
    { button: "back", label: say.common.back },
  ]);
</script>

{#if picking}
  <FolderPicker {kind} added={sources.map((source) => source.path)} onPick={pick} onClose={() => (adding ? onBack() : (picking = false))} />
{:else}
  <header>
    <ScreenTitle place="media" name={KIND[kind].folders} />
    <Hints {hints} />
  </header>
  <main>
    <Rows bind:this={list} count={sources.length + 1} {at} rowVh={10.8} seen={7}>
      {#snippet row(i)}
        {@const source = sources[i]}
        {#if source}
          <ListRow icon={KIND[kind].icon} name={source.path} line={leftOut(source)} value={said(source)} focused={i === at} dim={!source.here} />
        {:else}
          <ListRow icon="{FOLDER}M12 10.5v6M9 13.5h6" name={say.media.addFolder} line={KIND[kind].only} focused={i === at} />
        {/if}
      {/snippet}
    </Rows>
  </main>
{/if}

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
</style>
