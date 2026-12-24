<script lang="ts" module>
  import type { Part } from "./view";

  // Where it was left, so coming back lands there.
  const remembered: { part: Part; open: string | null; at: number; under: number; zone: "rail" | "body" } = { part: "albums", open: null, at: 0, under: 0, zone: "rail" };

  /** It opens on this album the next time it comes. */
  export function openAlbum(id: string): void {
    Object.assign(remembered, { part: "albums", open: id, at: 0, under: 0, zone: "body" });
  }
</script>

<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import type { Hint } from "../components/Hints.svelte";
  import type { MenuOption } from "../components/Menu.svelte";
  import SongCover from "../components/SongCover.svelte";
  import { lasting } from "../format";
  import { onAction, onContinue, type Action } from "../input";
  import { say } from "../lang";
  import { FOLDER } from "../media/kinds";
  import { hide, library, type Song } from "../media/library.svelte";
  import { looks, setSongLook, SONG_SHOWS, SONG_SORTS } from "../media/looks.svelte";
  import Picture from "../media/Picture.svelte";
  import Rows from "../media/Rows.svelte";
  import { playNext, playSongs, shuffle, songOn, songs as playing, songSource } from "../media/songs.svelte";
  import ViewPanel, { several, type Choice } from "../media/ViewPanel.svelte";
  import { heard, media, tagsOf, type Tags } from "../media.svelte";
  import { duration } from "../motion";
  import { addTo, freeName, HOME, keyOf, lists, makePlaylist, readLists, removePlaylist, renamePlaylist, setList, songsOf, takeOff } from "./lists.svelte";
  import { watchCliffs } from "./cliffs.svelte";
  import NameList from "./NameList.svelte";
  import SongRow from "./SongRow.svelte";
  import { albumGroup, arrangeGroups, arrangeSongs, byArtist, folderGroup, inFolder, PARTS, placeOf, within, type Group } from "./view";

  // The user's music: on the left its parts, on the right what is in the one
  // that is chosen. Playlists, albums and artists are covers, and open; folders
  // are gone through as they are on the disk. Y puts what the cursor is on at
  // the end of the Home list, wherever that is. Under the parts is the song on now.
  interface Props {
    /** A menu is open over it. */
    covered: boolean;
    /** What the buttons do, for the top of the screen. */
    hints: Hint[];
    /** How it looks is being changed, or a playlist named: over everything. */
    over: boolean;
    onMenu: (title: string, options: MenuOption[]) => void;
    /** The full player. */
    onPlayer: () => void;
    onFolders: () => void;
    /** The bumpers, from part to part of Media. */
    onTurn: (by: 1 | -1) => void;
    onBack: () => void;
    run: (task: () => Promise<unknown>) => Promise<void>;
  }

  let { covered, hints = $bindable(), over = $bindable(), onMenu, onPlayer, onFolders, onTurn, onBack, run }: Props = $props();

  untrack(() => run(readLists));

  let part = $state(remembered.part);
  /** What is open in it: a playlist, an album, an artist, or a folder. */
  let open = $state(remembered.open);
  let zone = $state<"rail" | "chips" | "body">(remembered.zone);
  let at = $state(remembered.at);
  /** Where the cursor was before it was opened. */
  let under = $state(remembered.under);
  let chip = $state(0);
  /** On the rail: the song on now, under the parts. */
  let onNow = $state(false);
  $effect(() => void Object.assign(remembered, { part, open, at, under, zone: zone === "body" ? "body" : "rail" }));

  const albums = $derived(library.all?.albums ?? []);
  const everything = $derived(albums.flatMap(({ songs }) => songs));
  watchCliffs(() => everything);
  const roots = $derived((library.all?.sources ?? []).filter(({ kind }) => kind === "music").map(({ path }) => path));
  const artists = $derived(byArtist(albums));
  const counts = $derived<Record<Part, number>>({
    home: songsOf(lists.home).length,
    playlists: lists.playlists.length,
    albums: albums.length,
    artists: artists.length,
    folders: roots.length === 1 ? inFolder(roots[0], everything).folders.length : roots.length,
    songs: everything.length,
  });

  // What is on the right.

  type Entry = { song: Song } | { folder: Group } | { tile: Group } | { fresh: true };
  interface View {
    title: string;
    line: string;
    entries: Entry[];
    songs: Song[];
    /** The user's own list this is: null is the Home list. */
    list?: string | null;
  }

  const place = $derived(placeOf(part, open));
  const look = $derived(looks.songs[place]);
  const total = (songs: Song[]) => lasting(songs.reduce((sum, song) => sum + (song.duration ?? 0), 0));
  const said = (songs: Song[], by?: string) => [by, say.counted.music(songs.length), songs.length > 0 && total(songs)].filter(Boolean).join(" · ");

  const view = $derived.by((): View => {
    const them = (title: string, all: Song[], by?: string, list?: string | null): View => {
      const songs = arrangeSongs(all, look);
      return { title, line: said(songs, by), songs, list, entries: songs.map((song) => ({ song })) };
    };
    const tiles = (all: Group[], more: Entry[] = []): View => {
      const groups = arrangeGroups(all, look, part === "playlists");
      return { title: say.player.parts[part], line: say.number(groups.length), songs: [], entries: [...groups.map((tile) => ({ tile })), ...more] };
    };
    switch (part) {
      case "home":
        return them(say.player.parts.home, songsOf(lists.home), undefined, null);
      case "songs":
        return them(say.player.parts.songs, everything);
      case "playlists": {
        const list = lists.playlists.find(({ name }) => name === open);
        if (list) return them(list.name, songsOf(list.songs), undefined, list.name);
        const groups = lists.playlists.map(({ name, songs }) => ({ key: name, name, songs: songsOf(songs), line: say.counted.music(songsOf(songs).length) }));
        return tiles(groups, [{ fresh: true }]);
      }
      case "albums": {
        const album = albums.find(({ id }) => id === open);
        return album ? them(album.title, album.songs, [album.artist, album.year].filter(Boolean).join(" · ")) : tiles(albums.map(albumGroup));
      }
      case "artists": {
        const artist = open === null ? null : artists.find(({ key }) => key === open);
        return artist ? them(artist.name, artist.songs) : tiles(artists);
      }
      case "folders": {
        const here = open ?? (roots.length === 1 ? roots[0] : null);
        const inside = here ? inFolder(here, everything) : { folders: roots.map((root) => folderGroup(root, everything.filter(({ path }) => within(root, path)))), songs: [] };
        const folders = arrangeGroups(inside.folders, { ...look, sort: "title" });
        const songs = arrangeSongs(inside.songs, look);
        const line = [folders.length > 0 && say.counted.folders(folders.length), songs.length > 0 && said(songs)].filter(Boolean).join(" · ");
        const title = here && open ? folderGroup(here, []).name : say.player.parts.folders;
        return { title, line, songs, entries: [...folders.map((folder) => ({ folder })), ...songs.map((song) => ({ song }))] };
      }
    }
  });
  const tiled = $derived(!!view.entries[0] && ("tile" in view.entries[0] || "fresh" in view.entries[0]));
  const shownLine = $derived([view.line, look.show !== "all" && say.player.shows[look.show]].filter(Boolean).join(" · "));
  /** What was open is no more: its playlist was deleted, its album hidden. */
  $effect(() => {
    if (open === null || !library.all || part === "folders") return;
    const there = { playlists: () => lists.playlists.some(({ name }) => name === open), albums: () => albums.some(({ id }) => id === open), artists: () => artists.some(({ key }) => key === open) };
    if (part in there && !there[part as keyof typeof there]() && lists.playlists) close(false);
  });

  const index = $derived(Math.min(at, Math.max(view.entries.length - 1, 0)));
  const entry = $derived<Entry | undefined>(view.entries[index]);
  $effect(() => {
    if (zone === "body" && !entry) zone = "rail";
  });

  /** It plays as it is in the user's list, and follows it. */
  const asItIs = $derived(look.sort === "own" && !look.turned && look.show === "all");
  const from = $derived(view.list === undefined || !asItIs ? null : view.list === null ? HOME : keyOf(view.list));

  type Chip = { label: string; run: () => void };
  const chips = $derived<Chip[]>(
    view.songs.length === 0
      ? []
      : [
          { label: say.media.play, run: () => (cue("toggleOn"), playSongs(view.songs, 0, view.title, from)) },
          { label: say.media.shuffle, run: () => (cue("toggleOn"), shuffle(view.songs, view.title, from)) },
          ...(view.list === null
            ? [
                { label: say.player.saveAs, run: () => ask({ songs: view.songs }) },
                { label: say.player.clear, run: () => sure(say.player.clearHome, say.player.clear, () => run(() => setList(null, []))) },
              ]
            : []),
        ],
  );

  // Covers in lines, songs one under another: only those near the cursor are there.

  let width = $state(window.innerWidth);
  let height = $state(window.innerHeight);
  const EDGE = 0.05;
  const RAIL_VH = 39.1;
  const GAP_VH = 2.4;
  const TILE_VH = 22.2;
  const NAMES_VH = 6.6;
  const BODY_VH = 71.8;
  const roomVh = $derived((width * (1 - 2 * EDGE) * 100) / height - RAIL_VH);
  const columns = $derived(Math.max(Math.round((roomVh + GAP_VH) / (TILE_VH + GAP_VH)), 2));
  const tileVh = $derived((roomVh - GAP_VH * (columns - 1)) / columns);
  const lineVh = $derived(tiled ? tileVh + NAMES_VH + 2.6 : 7.22);
  const inLine = $derived(tiled ? columns : 1);

  // Going about.

  $effect(() => {
    if (covered || changing || naming) return;
    const stops = [onAction(handle), onContinue(toHome)];
    return () => stops.forEach((stop) => stop());
  });

  function handle(action: Action) {
    if (carried && action !== "up" && action !== "down") return ["confirm", "drop", "back"].includes(action) ? drop() : cue("bump");
    switch (action) {
      case "up":
      case "down":
        return carried ? carry(action === "up" ? -1 : 1) : step(action === "up" ? -1 : 1);
      case "left":
      case "right":
        return across(action === "left" ? -1 : 1);
      case "confirm":
        return confirm();
      case "previous":
      case "next":
        return onTurn(action === "previous" ? -1 : 1);
      case "pause":
        cue("menuOpen");
        changing = true;
        return;
      case "options":
        return options();
      case "grab":
        return pickUp();
      case "back":
        if (zone !== "rail" && open !== null) return close();
        if (zone !== "rail") return void (zone = "rail");
        return onBack();
      default:
        cue("bump");
    }
  }

  function step(by: 1 | -1) {
    if (zone === "rail") {
      if (onNow) return by < 0 ? void (onNow = false) : cue("bump");
      const next = PARTS[PARTS.indexOf(part) + by];
      if (!next) return by > 0 && playing.now ? void (onNow = true) : cue("bump");
      [part, open, at] = [next, null, 0];
      return;
    }
    if (zone === "chips") return by > 0 ? void ([zone, at] = ["body", 0]) : cue("bump");
    const next = index + by * inLine;
    // Down from above a last line that is not full: to its end.
    if (next >= view.entries.length && Math.floor(index / inLine) < Math.floor((view.entries.length - 1) / inLine)) at = view.entries.length - 1;
    else if (next < 0 && chips.length > 0) [zone, chip] = ["chips", 0];
    else if (next < 0 || next >= view.entries.length) cue("bump");
    else at = next;
  }

  function across(by: 1 | -1) {
    if (zone === "rail") {
      if (by < 0 || onNow || !entry) return cue("bump");
      zone = "body";
    } else if (zone === "chips") {
      if (chips[chip + by]) chip += by;
      else if (by < 0) zone = "rail";
      else cue("bump");
    } else if (by < 0 && index % inLine === 0) zone = "rail";
    else if (index % inLine === inLine - 1 && by > 0) cue("bump");
    else if (view.entries[index + by]) at = index + by;
    else cue("bump");
  }

  function confirm() {
    if (zone === "rail") {
      if (!onNow) return across(1);
      cue("enter");
      return onPlayer();
    }
    if (zone === "chips") return chips[chip]?.run();
    if (!entry) return cue("bump");
    if ("fresh" in entry) return ask({ songs: [] });
    if ("song" in entry) {
      if (entry.song.path === songOn()) {
        cue("enter");
        return onPlayer();
      }
      cue("toggleOn");
      return playSongs(view.songs, view.songs.indexOf(entry.song), view.title, from);
    }
    cue("enter");
    [under, open, at] = [index, ("tile" in entry ? entry.tile : entry.folder).key, 0];
  }

  /** What is open closes, onto it; a folder into the one it is in. */
  function close(byHand = true) {
    if (byHand) cue("leave");
    const was = open;
    if (part === "folders" && was) {
      const root = roots.find((root) => root === was || within(root, was));
      const above = was.replace(/[\\/][^\\/]*$/, "");
      open = root === was || (roots.length === 1 && above === root) ? null : above;
    } else open = null;
    at = untrack(() => view.entries).findIndex((entry) => ("tile" in entry && entry.tile.key === was) || ("folder" in entry && entry.folder.key === was));
    if (at < 0) at = under;
    zone = "body";
  }

  // What is done with a song, or with all there is behind a cover or in a folder.

  /** What the cursor is on. */
  const chosen = $derived.by((): { name: string; songs: Song[] } | null => {
    if (zone === "chips") return { name: view.title, songs: view.songs };
    if (zone === "rail" || !entry || "fresh" in entry) return null;
    return "song" in entry ? { name: entry.song.title, songs: [entry.song] } : "tile" in entry ? entry.tile : entry.folder;
  });

  let told = $state<string | null>(null);
  let hush: ReturnType<typeof setTimeout> | undefined;
  onMount(() => () => clearTimeout(hush));
  const TOLD_MS = 2400;
  function tell(what: string) {
    told = what;
    clearTimeout(hush);
    hush = setTimeout(() => (told = null), TOLD_MS);
  }

  const put = ({ name, songs }: { name: string; songs: Song[] }, playlist: string | null) =>
    run(async () => {
      const fresh = await addTo(playlist, songs);
      const list = playlist ?? say.player.parts.home;
      cue(fresh > 0 ? "add" : "bump");
      tell(fresh === 0 ? say.player.alreadyOn(list) : say.player.addedTo(songs.length === 1 ? name : say.counted.music(fresh), list));
    });

  function toHome() {
    if (!chosen || chosen.songs.length === 0 || view.list === null) return cue("bump");
    put(chosen, null);
  }

  const ICONS = {
    play: "M7 4.5l11.5 7.5L7 19.5z",
    shuffle: "M3 7h4l9 10h5M3 17h4l3-3.3M13.5 9.8L16 7h5M18.5 4.5L21 7l-2.5 2.5M18.5 14.5L21 17l-2.5 2.5",
    next: "M4 6h16M4 12h9M4 18h9M16 11.5l5 3.5-5 3.5z",
    home: "M4 11l8-7 8 7v9h-5.5v-6h-5v6H4z",
    list: "M4 6h16M4 12h10M4 18h10M19 14v7M15.5 17.5h7",
    fresh: "M12 5v14M5 12h14",
    off: "M5 12h14",
    rename: "M4 20h4L20 8l-4-4L4 16zM13.5 6.5l4 4",
    away: "M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13",
    hide: "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M4 20L20 4",
    keep: "M5 12.5l5 5L20 6.5",
  };

  const sure = (title: string, label: string, task: () => void) =>
    onMenu(title, [
      { label: say.common.cancel, icon: ICONS.keep, run: () => cue("menuClose") },
      { label, icon: ICONS.away, run: () => (cue("remove"), task()) },
    ]);

  function options() {
    const what = chosen;
    const folders: MenuOption = { label: say.media.kinds.music.folders, icon: FOLDER, run: onFolders };
    if (!what) return onMenu(say.media.kinds.music.name, [folders]);
    const { name, songs } = what;
    const tile = zone === "body" && entry && "tile" in entry ? entry.tile : null;
    const some = songs.length > 0;
    onMenu(name, [
      ...(some && songs.length > 1
        ? [
            { label: say.media.play, icon: ICONS.play, run: () => (cue("toggleOn"), playSongs(songs, 0, name, tile && part === "playlists" ? keyOf(tile.key) : null)) },
            { label: say.media.shuffle, icon: ICONS.shuffle, run: () => (cue("toggleOn"), shuffle(songs, name, tile && part === "playlists" ? keyOf(tile.key) : null)) },
          ]
        : []),
      ...(some
        ? [
            { label: say.player.playNext, icon: ICONS.next, run: () => (cue("add"), playNext(songs, name), tell(say.player.playsNext(name))) },
            ...(view.list === null ? [] : [{ label: say.player.addHome, icon: ICONS.home, run: () => put(what, null) }]),
            { label: say.player.addPlaylist, icon: ICONS.list, run: () => choosePlaylist(what) },
          ]
        : []),
      ...(view.list !== undefined && zone === "body" ? [{ label: say.player.takeOff, icon: ICONS.off, run: () => (cue("remove"), run(() => takeOff(view.list!, songs))) }] : []),
      ...(part === "playlists" && tile
        ? [
            { label: say.player.rename, icon: ICONS.rename, run: () => ask({ rename: tile.key }) },
            { label: say.player.remove, icon: ICONS.away, run: () => sure(say.player.removeIt(tile.name), say.player.remove, () => run(() => removePlaylist(tile.key))) },
          ]
        : []),
      ...(part === "albums" && tile ? [{ label: say.common.hide, icon: ICONS.hide, run: () => (cue("remove"), run(() => hide({ kind: "music", key: tile.key, name: tile.name }))) }] : []),
      folders,
    ]);
  }

  const choosePlaylist = (what: { name: string; songs: Song[] }) => {
    cue("enter");
    onMenu(say.player.addPlaylist, [
      { label: say.player.newPlaylist, icon: ICONS.fresh, run: () => ask({ songs: what.songs }) },
      ...lists.playlists.filter(({ name }) => name !== view.list).map(({ name }) => ({ label: name, icon: ICONS.list, run: () => put(what, name) })),
    ]);
  };

  /** A new playlist with these songs, or another name for one there is. */
  let naming = $state.raw<{ songs: Song[] } | { rename: string } | null>(null);
  function ask(what: { songs: Song[] } | { rename: string }) {
    cue("menuOpen");
    naming = what;
  }

  function named(name: string) {
    const what = naming!;
    naming = null;
    cue("add");
    run(async () => {
      if ("rename" in what) {
        const called = await renamePlaylist(what.rename, name);
        at = view.entries.findIndex((entry) => "tile" in entry && entry.tile.key === called);
        return;
      }
      const called = await makePlaylist(name, what.songs);
      if (part === "playlists" && open === null) at = view.entries.findIndex((entry) => "tile" in entry && entry.tile.key === called);
      tell(say.player.made(called));
    });
  }

  // A song of the user's own list is carried to another place in it.

  /** The list as it will be; kept once it is put down. */
  let carried = $state(false);
  function pickUp() {
    if (zone !== "body" || view.list === undefined || !asItIs || !entry) return cue("bump");
    cue("pickup");
    carried = true;
  }

  function carry(by: 1 | -1) {
    const [one, other] = [view.songs[index], view.songs[index + by]];
    if (!other) return cue("bump");
    const list = view.list!;
    const paths = [...(list === null ? lists.home : lists.playlists.find(({ name }) => name === list)!.songs)];
    const [a, b] = [paths.indexOf(one.path), paths.indexOf(other.path)];
    [paths[a], paths[b]] = [paths[b], paths[a]];
    at = index + by;
    run(() => setList(list, paths));
  }

  function drop() {
    cue("drop");
    carried = false;
  }

  // How it looks (X).

  let changing = $state(false);
  $effect(() => {
    over = changing || naming !== null;
    return () => (over = false);
  });
  const choices = $derived<Choice[]>([
    several(say.common.sortBy, SONG_SORTS[place], look.sort, say.player.sorts, (sort) => setSongLook(place, { sort })),
    { name: say.player.turned, on: look.turned, flip: () => setSongLook(place, { turned: !look.turned }) },
    several(say.common.show, SONG_SHOWS, look.show, say.player.shows, (show) => setSongLook(place, { show })),
  ]);

  $effect(() => {
    const back: Hint = { button: "back", label: say.common.back };
    if (carried) return void (hints = [{ button: "volume", label: say.common.move }, { button: "confirm", label: say.common.place }]);
    if (zone === "rail" && onNow) return void (hints = [{ button: "confirm", label: say.media.player }, back]);
    const plays = zone === "chips" || (zone === "body" && entry && "song" in entry);
    hints = [
      { button: "confirm", label: plays ? (zone === "chips" ? say.common.select : say.media.play) : say.common.open },
      ...(chosen && chosen.songs.length > 0 && view.list !== null ? [{ button: "continue" as const, label: say.player.toHome }] : []),
      { button: "pause", label: say.common.view },
      { button: "options", label: say.common.options },
      back,
    ];
  });

  // The song on now, under the parts.
  const now = $derived(playing.now);
  let tags = $state<Tags | undefined>();
  $effect(() => {
    const file = now?.file;
    tags = undefined;
    if (!file) return;
    let current = true;
    tagsOf(file, songSource).then((read) => current && (tags = read));
    return () => (current = false);
  });
  $effect(() => {
    if (!now) onNow = false;
  });

  const SIGNS: Record<Part, string> = {
    home: "M4 11l8-7 8 7v9h-5.5v-6h-5v6H4z",
    playlists: "M4 6h16M4 12h10M4 18h10M18 11v8M18 11l3 1.5M18 19a2 2 0 1 1-4 0 2 2 0 0 1 4 0z",
    albums: "M4 4h16v16H4zM12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 11.5v1",
    artists: "M12 4a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM4 20.5c0-4 3.5-5.5 8-5.5s8 1.5 8 5.5",
    folders: FOLDER,
    songs: "M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
  };
  const coversOf = (songs: Song[]) => [...new Set(songs.flatMap(({ cover }) => cover ?? []))];
  const lines = $derived(Math.ceil(view.entries.length / inLine));
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} />

<nav class="rail">
  {#each PARTS as one, i (one)}
    <div class="part" class:on={one === part} class:focused={zone === "rail" && !onNow && one === part}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d={SIGNS[one]} /></svg>{say.player.parts[one]}<small>{say.number(counts[one])}</small>
    </div>
    {#if i === 0}<div class="between"></div>{/if}
  {/each}
</nav>

{#if now}
  <div class="now" class:focused={zone === "rail" && onNow} transition:fade={{ duration: duration.element }}>
    <div class="small"><SongCover {now} game={undefined} {tags} source={songSource} /></div>
    <p><b>{now.title ?? tags?.title ?? ""}</b><span>{tags?.artist ?? ""}</span></p>
  </div>
{/if}

<!-- Another part, or what is opened, comes in over what was there. -->
{#key `${part} ${open}`}
  <div in:fade={{ duration: duration.element }}>
    <div class="lead">
      <h2>{view.title}</h2>
      <p>{shownLine}</p>
      {#each chips as { label }, i (label)}<span class="chip" class:focused={zone === "chips" && i === chip}>{label}</span>{/each}
    </div>

    <div class="body" style:--tile="{tileVh}vh">
      {#if view.entries.length === 0}
        <p class="nothing">{part === "home" && look.show === "all" ? say.player.emptyHome : say.player.nothing}</p>
      {:else}
        <Rows count={lines} at={Math.floor(index / inLine)} rowVh={lineVh} seen={BODY_VH / lineVh}>
          {#snippet row(line)}
            {#if tiled}
              <div class="tiles">
                {#each view.entries.slice(line * inLine, (line + 1) * inLine) as one, i ("tile" in one ? one.tile.key : "fresh")}
                  <div class="tile" class:focused={zone === "body" && line * inLine + i === index}>
                    {#if "tile" in one}
                      {@const covers = coversOf(one.tile.songs)}
                      <div class="square">
                        {#if part === "playlists" && covers.length > 2}
                          <div class="mosaic">{#each [0, 1, 2, 3] as k (k)}<Picture file={covers[k % covers.length]} whole title="" />{/each}</div>
                        {:else}<Picture file={covers[0]} whole title={one.tile.name} icon={covers.length === 0 ? SIGNS[part] : undefined} />{/if}
                      </div>
                      <b>{one.tile.name}</b><span>{one.tile.line}</span>
                    {:else}
                      <div class="square fresh"><svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS.fresh} /></svg></div>
                      <b>{say.player.newPlaylist}</b>
                    {/if}
                  </div>
                {/each}
              </div>
            {:else}
              {@const one = view.entries[line]}
              {@const focused = zone === "body" && line === index}
              {#if one && "folder" in one}
                <div class="folder" class:focused>
                  <svg viewBox="0 0 24 24" aria-hidden="true"><path d={FOLDER} /></svg><b>{one.folder.name}</b><span>{one.folder.line}</span>
                </div>
              {:else if one && "song" in one}
                <div class="row" class:carried={carried && focused}>
                  <SongRow
                    song={{ ...one.song, file: one.song.path }}
                    number={line + 1 - (view.entries.length - view.songs.length)}
                    source={songSource}
                    on={one.song.path !== songOn() ? null : heard(media.now) && media.own ? "heard" : "paused"}
                    {focused}
                  />
                </div>
              {/if}
            {/if}
          {/snippet}
        </Rows>
      {/if}
    </div>
  </div>
{/key}

{#if told}<p class="told" transition:fade={{ duration: duration.element }} aria-live="polite">{told}</p>{/if}

{#if changing}
  <ViewPanel title={say.common.view} about={say.player.eachItsOwn} {choices} onClose={() => (changing = false)} />
{/if}

{#if naming}
  <NameList
    name={"rename" in naming ? naming.rename : freeName(say.player.playlistN)}
    onName={named}
    onClose={() => {
      cue("menuClose");
      naming = null;
    }}
  />
{/if}

<style>
  p,
  h2 {
    margin: 0;
  }

  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
  }

  .rail {
    position: fixed;
    left: var(--edge);
    top: 15.5vh;
    display: grid;
    gap: 0.8vh;
    width: 33vh;
  }

  .part {
    display: flex;
    align-items: center;
    gap: 1.6vh;
    height: 6.6vh;
    padding: 0 1.8vh;
    font-size: 2.2vh;
    font-weight: 600;
    color: rgb(244 244 245 / 0.66);
  }

  .part svg {
    width: 2.7vh;
    height: 2.7vh;
  }

  .part small {
    margin-left: auto;
    font-size: 1.8vh;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }

  .on {
    background: rgb(255 255 255 / 0.08);
    color: var(--text);
  }

  .between {
    height: 0.1vh;
    margin: 0.7vh 0;
    background: rgb(255 255 255 / 0.14);
  }

  .part,
  .now,
  .chip,
  .folder,
  .tile {
    position: relative;
  }

  .part::after,
  .now::after,
  .chip::after,
  .folder::after,
  .tile::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused::after {
    opacity: 1;
  }

  .now {
    position: fixed;
    left: var(--edge);
    bottom: 4.3vh;
    display: flex;
    align-items: center;
    gap: 1.6vh;
    width: 33vh;
    height: 9.6vh;
    padding: 0 1.2vh;
    background: rgb(255 255 255 / 0.06);
  }

  .small {
    --size: 7.2vh;
    flex: none;
  }

  .now p {
    display: grid;
    gap: 0.4vh;
    min-width: 0;
    font-size: 1.9vh;
  }

  .now b,
  .now span {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  b {
    font-weight: 600;
  }

  .now span {
    font-size: 1.75vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.66);
  }

  .lead {
    position: fixed;
    left: calc(var(--edge) + 39.1vh);
    right: var(--edge);
    top: 15.5vh;
    display: flex;
    align-items: center;
    gap: 1.4vh;
    height: 6.6vh;
  }

  h2 {
    overflow: hidden;
    font-size: 3vh;
    font-weight: 600;
    line-height: 1.3;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .lead p {
    flex: none;
    margin-right: auto;
    font-size: 1.9vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.66);
  }

  .chip {
    display: grid;
    flex: none;
    place-items: center;
    height: 4.6vh;
    padding: 0 1.5vh;
    background: rgb(255 255 255 / 0.08);
    font-size: 1.75vh;
    font-weight: 600;
  }

  .body {
    position: fixed;
    left: calc(var(--edge) + 39.1vh);
    right: var(--edge);
    top: 24vh;
  }

  .nothing {
    padding: 2vh 0;
    font-size: 2.2vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.66);
  }

  .tiles {
    display: flex;
    gap: 2.4vh;
  }

  .tile {
    width: calc(var(--tile) - 0.01vh);
  }

  .square {
    height: var(--tile);
    overflow: hidden;
    background: #070a14;
  }

  .mosaic {
    display: grid;
    grid-template: 1fr 1fr / 1fr 1fr;
    height: 100%;
  }

  .fresh {
    display: grid;
    place-items: center;
    background: linear-gradient(180deg, rgb(255 255 255 / 0.09), rgb(255 255 255 / 0.03));
    box-shadow: inset 0 0 0 0.12vh rgb(255 255 255 / 0.25);
  }

  .fresh svg {
    width: 6vh;
    height: 6vh;
    stroke-width: 1;
  }

  .tile::after {
    bottom: auto;
    height: var(--tile);
  }

  .tile b,
  .tile > span {
    display: block;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .tile b {
    margin-top: 1.2vh;
    font-size: 2vh;
  }

  .tile > span {
    margin-top: 0.3vh;
    font-size: 1.75vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.66);
  }

  .folder {
    display: flex;
    align-items: center;
    gap: 2vh;
    height: 6.4vh;
    padding: 0 2.2vh;
    background: rgb(255 255 255 / 0.055);
    font-size: 2.2vh;
  }

  .folder svg {
    width: 3vh;
    height: 3vh;
  }

  .folder span {
    margin-left: auto;
    font-size: 2vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.66);
  }

  .row {
    transition: transform var(--motion-element) var(--ease-out);
  }

  .carried {
    transform: scale(1.015);
  }

  .told {
    position: fixed;
    z-index: 3;
    left: 50%;
    bottom: 6vh;
    transform: translateX(-50%);
    padding: 1.6vh 2.8vh;
    background: #10131d;
    box-shadow: inset 0 0 0 0.12vh rgb(255 255 255 / 0.14);
    font-size: 2.1vh;
    font-weight: 600;
  }
</style>
