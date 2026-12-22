<script lang="ts">
  import { untrack } from "svelte";
  import { cue } from "../audio";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import type { MenuOption } from "../components/Menu.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { onAction, type Action } from "../input";
  import FolderPicker from "../media/FolderPicker.svelte";
  import { counted, FOLDER, KIND } from "../media/kinds";
  import { addFolder, library, readLibrary, removeFolder, type Kind, type Source } from "../media/library.svelte";
  import ListRow from "../media/ListRow.svelte";
  import Rows from "../media/Rows.svelte";

  // The folders of one part of Media: only those the user added to it. The last
  // row adds another.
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
    cue("enter");
    picking = true;
  }

  function options(source: Source) {
    onMenu(source.path, [
      {
        label: `Remove from ${KIND[kind].name}`,
        icon: "M5 5l14 14M19 5L5 19",
        run: () => {
          cue("remove");
          run(() => removeFolder(source));
        },
      },
    ]);
  }

  function pick(path: string) {
    // It may take a while to go through; that shows where the folder is.
    run(() => addFolder({ path, kind }));
    if (adding) return onBack();
    at = sources.length;
    picking = false;
  }

  const FILE = $derived(kind === "series" ? { one: "episode", many: "episodes" } : KIND[kind]);
  const said = ({ here, files }: Source) => (!here ? "Not connected" : library.looking && files === 0 ? "Looking…" : counted(files, FILE));

  /** What is in it that this part does not show. */
  function leftOut({ others }: Source): string | undefined {
    if (others === 0) return undefined;
    if (kind === "films") return `Also ${counted(others, { one: "episode", many: "episodes" })}: add this folder to Series to see them`;
    return `${counted(others, KIND.videos)} not shown: not known as episodes by name`;
  }

  const hints = $derived.by((): Hint[] => [
    { button: "confirm", label: sources[at] ? "Options" : "Add" },
    { button: "back", label: "Back" },
  ]);
</script>

{#if picking}
  <FolderPicker {kind} onPick={pick} onClose={() => (adding ? onBack() : (picking = false))} />
{:else}
  <header>
    <ScreenTitle place="media" name={KIND[kind].folders} />
    <Hints {hints} />
  </header>
  <main>
    <Rows count={sources.length + 1} {at} rowVh={10.8} seen={7}>
      {#snippet row(i)}
        {@const source = sources[i]}
        {#if source}
          <ListRow icon={KIND[kind].icon} name={source.path} line={leftOut(source)} value={said(source)} focused={i === at} dim={!source.here} />
        {:else}
          <ListRow icon="{FOLDER}M12 10.5v6M9 13.5h6" name="Add a folder" line="{KIND[kind].name} shows only what is in these folders" focused={i === at} />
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
