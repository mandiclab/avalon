<script lang="ts">
  import { cue } from "../audio";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import { onAction, type Action } from "../input";
  import { listSpots, takeSpots } from "../pointer.svelte";
  import { FOLDER, KIND } from "./kinds";
  import { places, type Kind, type Place } from "./library.svelte";
  import ListRow from "./ListRow.svelte";
  import Rows from "./Rows.svelte";
  import { say } from "../lang";

  // Going through the disks for folders to add, from the couch, as pictures are
  // chosen on a phone: X marks the one the cursor is on, A goes into it, B goes
  // back out, and Menu adds all that are marked, wherever they are. Inside a
  // folder the first row marks that folder itself.
  interface Props {
    kind: Kind;
    /** The folders this part has already. */
    added: string[];
    onPick: (paths: string[]) => void;
    onClose: () => void;
  }

  let { kind, added, onPick, onClose }: Props = $props();

  /** A folder with what is in it. */
  const ALL = `${FOLDER}M7 12h10M7 15.5h10`;

  /** The folders gone into, each with the row the cursor was on. */
  let trail = $state.raw<(Place & { at: number })[]>([]);
  let list = $state.raw<Place[] | null>(null);
  let at = $state(0);
  const inside = $derived(trail.at(-1) ?? null);
  let marked = $state.raw<string[]>([]);
  /** Rows before the folders: the one that marks the folder gone into. */
  const before = $derived(inside ? 1 : 0);
  const count = $derived((list?.length ?? 0) + before);
  const place = $derived(at < before ? inside : (list?.[at - before] ?? null));

  let reading = 0;
  async function read(path: string | null, land: number | null) {
    const mine = ++reading;
    list = null;
    const found = await places(kind, path).catch(() => []);
    if (mine !== reading) return;
    // The computer's own folders come by the names the Rust side knows them by.
    list = path ? found : found.map((place) => ({ ...place, name: say.media.ownFolders[place.name] ?? place.name }));
    // On the first folder; where there is none, on the folder itself.
    at = land ?? (path && found.length > 0 ? 1 : 0);
  }
  read(null, 0);

  let shown = $state<Rows>();
  $effect(() => {
    const stops = [onAction(handle), takeSpots(listSpots(() => shown, (row) => (at = row)))];
    return () => stops.reverse().forEach((stop) => stop());
  });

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
        if (at < before) return action === "confirm" ? mark() : cue("bump");
        // Kept first: what the cursor is on follows the trail the moment that changes.
        const into = place;
        trail = [...trail, { ...into, at }];
        read(into.path, null);
        return;
      }
      case "pause":
        return list ? mark() : cue("bump");
      case "options": {
        if (marked.length === 0) return cue("bump");
        cue("add");
        return onPick(marked);
      }
      case "left":
      case "back": {
        if (!inside) {
          if (action === "left") return cue("bump");
          if (marked.length === 0) return onClose();
          // What was marked is not lost with one press.
          cue("toggleOff");
          marked = [];
          return;
        }
        const { at: from } = inside;
        trail = trail.slice(0, -1);
        read(trail.at(-1)?.path ?? null, from);
        return;
      }
      default:
        cue("bump");
    }
  }

  /** Whether `path` is one of these folders or somewhere in one. */
  const among = (path: string, folders: string[]) => folders.some((folder) => path === folder || path.startsWith(/[\\/]$/.test(folder) ? folder : folder + (folder.includes("\\") ? "\\" : "/")));

  function mark() {
    if (!place || among(place.path, added)) return cue("bump");
    const { path } = place;
    if (marked.includes(path)) {
      cue("toggleOff");
      marked = marked.filter((other) => other !== path);
      return;
    }
    // It comes with the folder it is in.
    if (among(path, marked)) return cue("bump");
    cue("toggleOn");
    marked = [...marked.filter((other) => !among(other, [path])), path];
  }

  /** Of a folder only what is right in it is counted: "14 videos · 3 folders". */
  const files = $derived(say.counted[kind === "music" ? "music" : "videos"]);
  const inIt = (place: Place) =>
    [place.files > 0 && files(place.files), place.folders > 0 && say.counted.folders(place.folders)].filter(Boolean).join(" · ") || say.media.empty;

  const hints = $derived.by((): Hint[] => [
    ...(marked.length > 0 ? [{ button: "options" as const, label: say.media.addMarked(say.counted.folders(marked.length)) }] : []),
    ...(place && at >= before ? [{ button: "confirm" as const, label: say.common.open }] : []),
    ...(place && !among(place.path, added) ? [{ button: "pause" as const, label: marked.includes(place.path) ? say.media.unmark : say.media.mark }] : []),
    { button: "back", label: inside ? say.media.up : marked.length > 0 ? say.media.unmarkAll : say.common.cancel },
  ]);
</script>

<header>
  <ScreenTitle place="media" name={KIND[kind].add} />
  <Hints {hints} />
</header>

<main>
  <p>{inside ? inside.path : KIND[kind].where}</p>
  {#if list}
    {#key inside}
      <Rows bind:this={shown} {count} {at} rowVh={10.8} seen={7}>
        {#snippet row(i)}
          {@const own = i < before}
          {@const one = own ? inside : list?.[i - before]}
          {#if one}
            {@const has = among(one.path, added)}
            <ListRow
              icon={own ? ALL : FOLDER}
              name={own ? say.media.allOf(one.name) : one.name}
              line={inIt(own ? { ...one, folders: list!.length } : one)}
              value={has ? say.media.added : undefined}
              marked={has || among(one.path, marked)}
              dim={has || (!marked.includes(one.path) && among(one.path, marked))}
              focused={i === at}
            />
          {/if}
        {/snippet}
      </Rows>
    {/key}
    {#if list.length === 0 && !inside}<p class="none">{say.media.noFolders}</p>{/if}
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
