<script lang="ts">
  import { untrack } from "svelte";
  import { cue } from "../audio";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import type { MenuOption } from "../components/Menu.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { onAction, type Action } from "../input";
  import FolderPicker from "../media/FolderPicker.svelte";
  import { counted, FOLDER, KIND, KINDS } from "../media/kinds";
  import { addFolder, library, readLibrary, removeFolder, type Kind, type Source } from "../media/library.svelte";
  import ListRow from "../media/ListRow.svelte";
  import Rows from "../media/Rows.svelte";

  // The folders Media looks in: only those the user added, each for what they
  // said is in it. The last row adds another.
  interface Props {
    /** Straight to picking a folder with these, and back once it is picked. */
    adding: Kind | null;
    onMenu: (title: string, options: MenuOption[]) => void;
    /** A menu is open over it. */
    covered: boolean;
    run: (task: () => Promise<unknown>) => Promise<void>;
    onBack: () => void;
  }

  let { adding, onMenu, covered, run, onBack }: Props = $props();

  // svelte-ignore state_referenced_locally
  let picking = $state<Kind | null>(adding);
  let at = $state(0);
  const sources = $derived(library.all?.sources ?? []);

  untrack(() => library.all ?? run(readLibrary));

  $effect(() => {
    if (!covered && !picking) return onAction(handle);
  });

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
    onMenu(
      "What is in the folder?",
      KINDS.map((kind) => ({ label: KIND[kind].name, icon: KIND[kind].icon, run: () => (picking = kind) })),
    );
  }

  function options(source: Source) {
    onMenu(source.path, [
      {
        label: "Remove from Media",
        icon: "M5 5l14 14M19 5L5 19",
        run: () => {
          cue("remove");
          run(() => removeFolder(source));
        },
      },
    ]);
  }

  function pick(path: string) {
    const kind = picking!;
    // It may take a while to go through; that shows where the folder is.
    run(() => addFolder({ path, kind }));
    if (adding) return onBack();
    at = sources.length;
    picking = null;
  }

  const said = ({ kind, here, files }: Source) =>
    !here ? "Not connected" : library.looking && files === 0 ? "Looking…" : counted(files, kind === "music" ? KIND.music : KIND.videos);

  const hints = $derived.by((): Hint[] => [
    { button: "confirm", label: sources[at] ? "Options" : "Add" },
    { button: "back", label: "Back" },
  ]);
</script>

{#if picking}
  <FolderPicker kind={picking} onPick={pick} onClose={() => (adding ? onBack() : (picking = null))} />
{:else}
  <header>
    <ScreenTitle place="media" name="Folders" />
    <Hints {hints} />
  </header>
  <main>
    <Rows count={sources.length + 1} {at} rowVh={10.8} seen={7}>
      {#snippet row(i)}
        {@const source = sources[i]}
        {#if source}
          <ListRow icon={KIND[source.kind].icon} name={source.path} line={KIND[source.kind].name} value={said(source)} focused={i === at} dim={!source.here} />
        {:else}
          <ListRow icon="{FOLDER}M12 10.5v6M9 13.5h6" name="Add a folder" line="Media shows only what is in the folders you add" focused={i === at} />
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
