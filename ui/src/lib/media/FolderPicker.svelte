<script lang="ts">
  import { cue } from "../audio";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { onAction, type Action } from "../input";
  import { counted, FOLDER, KIND } from "./kinds";
  import { places, type Kind, type Place } from "./library.svelte";
  import ListRow from "./ListRow.svelte";
  import Rows from "./Rows.svelte";

  // Going through the disks for a folder to add, from the couch: A goes into a
  // folder, X takes the one the cursor is on, B goes back out. Inside a folder
  // the first row takes that folder itself.
  interface Props {
    kind: Kind;
    onPick: (path: string) => void;
    onClose: () => void;
  }

  let { kind, onPick, onClose }: Props = $props();

  /** The folders gone into, each with the row the cursor was on. */
  let trail = $state.raw<(Place & { at: number })[]>([]);
  let list = $state.raw<Place[] | null>(null);
  let at = $state(0);
  const inside = $derived(trail.at(-1) ?? null);
  /** Rows before the folders: the one that takes the folder gone into. */
  const before = $derived(inside ? 1 : 0);
  const count = $derived((list?.length ?? 0) + before);
  const place = $derived(at < before ? inside : (list?.[at - before] ?? null));

  let reading = 0;
  async function read(path: string | null, land: number | null) {
    const mine = ++reading;
    list = null;
    const found = await places(kind, path).catch(() => []);
    if (mine !== reading) return;
    list = found;
    // On the first folder; where there is none, on the folder itself.
    at = land ?? (path && found.length > 0 ? 1 : 0);
  }
  read(null, 0);

  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = at + (action === "up" ? -1 : 1);
        if (next < 0 || next >= count) return cue("bump");
        at = next;
        return;
      }
      case "confirm":
      case "right": {
        if (!list || !place) return cue("bump");
        if (at < before) return action === "confirm" ? take() : cue("bump");
        // Kept first: what the cursor is on follows the trail the moment that changes.
        const into = place;
        trail = [...trail, { ...into, at }];
        read(into.path, null);
        return;
      }
      case "pause":
        return list ? take() : cue("bump");
      case "left":
      case "back": {
        if (!inside) return action === "back" ? onClose() : cue("bump");
        const { at: from } = inside;
        trail = trail.slice(0, -1);
        read(trail.at(-1)?.path ?? null, from);
        return;
      }
      default:
        cue("bump");
    }
  }

  function take() {
    if (!place) return cue("bump");
    cue("add");
    onPick(place.path);
  }

  const FOLDERS = { one: "folder", many: "folders" };
  /** Of a folder only what is right in it is counted: "14 videos · 3 folders". */
  const FILES = $derived(kind === "music" ? KIND.music : KIND.videos);
  const inIt = ({ files, folders }: Place) =>
    [files > 0 && counted(files, FILES), folders > 0 && counted(folders, FOLDERS)].filter(Boolean).join(" · ") || "Empty";

  const hints = $derived.by((): Hint[] => [
    ...(at < before ? [{ button: "confirm" as const, label: "Add" }] : place ? [{ button: "confirm" as const, label: "Open" }, { button: "pause" as const, label: "Add this folder" }] : []),
    { button: "back", label: inside ? "Up" : "Cancel" },
  ]);
</script>

<header>
  <ScreenTitle place="media" name="Add {KIND[kind].name.toLowerCase()}" />
  <Hints {hints} />
</header>

<main>
  <p>{inside ? inside.path : `Where ${kind === "music" ? "is" : "are"} your ${KIND[kind].name.toLowerCase()}?`}</p>
  {#if list}
    {#key inside}
      <Rows {count} {at} rowVh={10.8} seen={7}>
        {#snippet row(i)}
          {#if i < before && inside}
            <ListRow icon="M12 4v16M4 12h16" name="Add “{inside.name}”" line={inIt({ ...inside, folders: list!.length })} focused={i === at} />
          {:else if list?.[i - before]}
            {@const one = list[i - before]}
            <ListRow icon={FOLDER} name={one.name} line={inIt(one)} focused={i === at} />
          {/if}
        {/snippet}
      </Rows>
    {/key}
    {#if list.length === 0 && !inside}<p class="none">No folders were found on this computer.</p>{/if}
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
    inset: 15vh var(--edge) 0;
  }

  p {
    height: 3vh;
    margin: 0 0 2.4vh;
    overflow: hidden;
    font-size: 2.2vh;
    font-weight: 500;
    line-height: 3vh;
    white-space: nowrap;
    text-overflow: ellipsis;
    color: rgb(244 244 245 / 0.72);
  }
</style>
