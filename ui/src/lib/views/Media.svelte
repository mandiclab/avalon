<script lang="ts" module>
  type Tab = "films" | "series" | "music" | "videos";

  // Where it was left, so coming back from a film (or from Home) lands there.
  const remembered: { tab: Tab | null; focus: Partial<Record<Tab, string | null>>; open: string | null } = { tab: null, focus: {}, open: null };

  const TABS: { id: Tab; name: string }[] = [
    { id: "films", name: "Films" },
    { id: "series", name: "Series" },
    { id: "music", name: "Music" },
    { id: "videos", name: "Videos" },
  ];
  /** All the songs there are, as one album. */
  const ALL_SONGS = "all songs";
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import type { MenuOption } from "../components/Menu.svelte";
  import PlaceIcon from "../components/PlaceIcon.svelte";
  import type { Programme } from "../film/film";
  import { day } from "../format";
  import { onAction, type Action } from "../input";
  import AlbumPage from "../media/AlbumPage.svelte";
  import FilmPage from "../media/FilmPage.svelte";
  import {
    addFolder,
    albumLine,
    begun,
    clipProgramme,
    episodeName,
    filmLine,
    filmProgramme,
    inProgress,
    lastWatched,
    left,
    library,
    mark,
    nameOf,
    progress,
    readAgain,
    readLibrary,
    seasonName,
    seriesLine,
    seriesProgramme,
    upNext,
    type Album,
    type Clip,
    type Film,
    type Folder,
    type Series,
    type Watched,
  } from "../media/library.svelte";
  import MediaGrid, { type GridItem, type MediaSection } from "../media/MediaGrid.svelte";
  import SeriesPage from "../media/SeriesPage.svelte";
  import { playSongs, shuffle, songOn } from "../media/songs.svelte";
  import { duration } from "../motion";
  import { stage } from "../stage.svelte";

  // The films, series, music and videos on this computer. Four shelves of them,
  // the bumpers go between; A opens one (a video plays at once). A film plays
  // in a window of its own over avalon (film/Film.svelte), music in avalon's
  // player, and goes on wherever you go.
  interface Props {
    onShow: (programme: Programme) => void;
    onMenu: (title: string, options: MenuOption[]) => void;
    /** A menu is open over it. */
    covered: boolean;
    run: (task: () => Promise<unknown>) => Promise<void>;
    onBack: () => void;
  }

  let { onShow, onMenu, covered, run, onBack }: Props = $props();

  const all = $derived(library.all);
  const counts = $derived({ films: all?.films.length ?? 0, series: all?.series.length ?? 0, music: all?.albums.length ?? 0, videos: all?.clips.length ?? 0 });

  let picked = $state<Tab | null>(remembered.tab);
  /** Until one is chosen, the first there is something in. */
  const tab = $derived(picked ?? TABS.find(({ id }) => counts[id] > 0)?.id ?? "films");
  let focus = $state<Partial<Record<Tab, string | null>>>({ ...remembered.focus });
  /** The film, series or album open, by its id. */
  let open = $state<string | null>(remembered.open);
  $effect(() => {
    Object.assign(remembered, { tab: picked, focus: { ...focus }, open });
  });

  untrack(() => run(readLibrary));
  // Back from a film: how far it was watched is new.
  let wasAway = false;
  $effect(() => {
    if (wasAway && !stage.away) run(readAgain);
    wasAway = stage.away;
  });

  const filmItem = (film: Film): GridItem => ({
    key: film.id,
    title: nameOf(film),
    line: filmLine(film),
    images: film.poster,
    progress: progress(film.watched),
    seen: film.watched?.seen,
  });

  const seriesItem = (series: Series): GridItem => ({
    key: series.id,
    title: nameOf(series),
    line: seriesLine(series),
    images: series.poster,
    seen: series.seasons.every(({ episodes }) => episodes.every(({ watched }) => watched?.seen)),
  });

  function goingOn(series: Series): GridItem {
    const next = upNext(series);
    const season = series.seasons[next.season];
    const episode = season.episodes[next.episode];
    return {
      ...seriesItem(series),
      line: `${seasonName(season.number)}, episode ${episode.number}: ${episodeName(episode)}${left(episode.watched) && ` · ${left(episode.watched)}`}`,
      progress: progress(episode.watched),
    };
  }

  const on = $derived(songOn());
  const albumItem = (album: Album): GridItem => ({
    key: album.id,
    title: album.title,
    line: albumLine(album),
    file: album.cover,
    whole: true,
    on: on !== null && album.songs.some((song) => song.path === on),
  });

  const clipItem = (clip: Clip): GridItem => ({
    key: clip.path,
    title: clip.title,
    line: [day(clip.added), left(clip.watched)].filter(Boolean).join(" · "),
    file: clip.path,
    progress: progress(clip.watched),
    seen: clip.watched?.seen,
  });

  /** Every song, by name, in one album; only where there is more than one album. */
  const everySong = $derived.by((): Album | null => {
    if (!all || all.albums.length < 2) return null;
    const songs = all.albums.flatMap((album) => album.songs).sort((a, b) => a.title.localeCompare(b.title));
    return { id: ALL_SONGS, title: "All songs", artist: "Everything there is", year: null, cover: songs.find((song) => song.cover)?.cover ?? null, songs };
  });

  const sections = $derived.by((): MediaSection[] => {
    if (!all) return [];
    const two = (shape: MediaSection["shape"], now: GridItem[], rest: GridItem[]): MediaSection[] => [
      ...(now.length > 0 ? [{ key: "now", heading: "Continue watching", shape, items: now }] : []),
      ...(rest.length > 0 ? [{ key: "all", heading: now.length > 0 ? "All" : null, shape, items: rest }] : []),
    ];
    switch (tab) {
      case "films": {
        const now = all.films.filter((film) => begun(film.watched)).sort((a, b) => b.watched!.at - a.watched!.at);
        return two("poster", now.map(filmItem), all.films.map(filmItem));
      }
      case "series": {
        const now = all.series.filter(inProgress).sort((a, b) => lastWatched(b) - lastWatched(a));
        return two("poster", now.map(goingOn), all.series.map(seriesItem));
      }
      case "music":
        return two("square", [], [...(everySong ? [everySong] : []), ...all.albums].map(albumItem));
      case "videos":
        return byFolder(all.clips);
    }
  });

  /** They come folder by folder. */
  function byFolder(clips: Clip[]): MediaSection[] {
    const sections = new Map<string, MediaSection>();
    for (const clip of clips) {
      const key = clip.path.replace(/[^\\/]+$/, "");
      const section = sections.get(key) ?? { key, heading: clip.folder, shape: "wide", items: [] };
      section.items.push(clipItem(clip));
      sections.set(key, section);
    }
    return [...sections.values()];
  }

  const film = $derived(tab === "films" ? all?.films.find(({ id }) => id === open) : undefined);
  const series = $derived(tab === "series" ? all?.series.find(({ id }) => id === open) : undefined);
  const album = $derived(tab !== "music" ? undefined : open === ALL_SONGS ? (everySong ?? undefined) : all?.albums.find(({ id }) => id === open));
  const page = $derived(film ?? series ?? album);

  function choose(item: GridItem) {
    if (tab !== "videos") {
      cue("enter");
      open = item.key;
      return;
    }
    const clip = all?.clips.find(({ path }) => path === item.key);
    if (clip) show(clipProgramme(clip));
  }

  function show(programme: Programme) {
    cue("launch");
    onShow(programme);
  }

  function closePage() {
    cue("leave");
    open = null;
  }

  function turn(by: number) {
    const next = TABS[TABS.findIndex(({ id }) => id === tab) + by];
    if (!next) return cue("bump");
    cue("move");
    picked = next.id;
  }

  function act(action: Action, item?: GridItem) {
    switch (action) {
      case "previous":
      case "next":
        return turn(action === "previous" ? -1 : 1);
      case "back":
        return onBack();
      case "options":
        return options(item);
      case "pause": {
        const songs = tab === "music" && item ? (item.key === ALL_SONGS ? everySong : all?.albums.find(({ id }) => id === item.key))?.songs : null;
        if (!songs) return cue("bump");
        cue("toggleOn");
        return shuffle(songs);
      }
      default:
        cue("bump");
    }
  }

  const ICONS = {
    play: "M7 4.5l11.5 7.5L7 19.5z",
    anew: "M4 5v5h5M4.5 10a8 8 0 1 1-.5 4",
    shuffle: "M3 7h4l9 10h5M3 17h4l3-3.3M13.5 9.8L16 7h5M18.5 4.5L21 7l-2.5 2.5M18.5 14.5L21 17l-2.5 2.5",
    seen: "M4 12.5l5 5L20 6.5",
    unseen: "M5 12h14",
    folder: "M3 5.5h6l2 2.5h10v11H3z",
  };

  const seenOption = (label: string, films: string[], seen: boolean): MenuOption => ({
    label,
    icon: seen ? ICONS.seen : ICONS.unseen,
    run: () => {
      cue(seen ? "add" : "remove");
      run(() => mark(films, seen));
    },
  });

  const folderOption = (kind: Folder["kind"]): MenuOption => ({
    label: kind === "music" ? "Add a music folder" : "Add a film folder",
    icon: ICONS.folder,
    run: () => lookElsewhere(kind),
  });

  function lookElsewhere(kind: Folder["kind"]) {
    run(async () => {
      if (await addFolder(kind)) await readLibrary();
    });
  }

  const songOptions = ({ songs }: Album, at = 0): MenuOption[] => [
    { label: "Play", icon: ICONS.play, run: () => (cue("toggleOn"), playSongs(songs, at)) },
    { label: "Shuffle", icon: ICONS.shuffle, run: () => (cue("toggleOn"), shuffle(songs)) },
  ];

  const watchedOptions = (path: string, watched: Watched | null, anew: () => Programme): MenuOption[] => [
    ...(begun(watched) ? [{ label: "Start over", icon: ICONS.anew, run: () => show(anew()) }] : []),
    watched?.seen ? seenOption("Mark as not seen", [path], false) : seenOption("Mark as seen", [path], true),
  ];

  function options(item?: GridItem) {
    const title = item?.title ?? "Media";
    const add = folderOption(tab === "music" ? "music" : "videos");
    const own = ((): MenuOption[] => {
      if (!item) return [];
      switch (tab) {
        case "films": {
          const film = all!.films.find(({ id }) => id === item.key)!;
          return watchedOptions(film.path, film.watched, () => filmProgramme(film, true));
        }
        case "videos": {
          const clip = all!.clips.find(({ path }) => path === item.key)!;
          return watchedOptions(clip.path, clip.watched, () => clipProgramme(clip, true));
        }
        case "music":
          return songOptions(item.key === ALL_SONGS ? everySong! : all!.albums.find(({ id }) => id === item.key)!);
        case "series":
          return [];
      }
    })();
    onMenu(title, [...own, add]);
  }

  function seriesOptions(series: Series, path: string, season: number) {
    const { episodes, number } = series.seasons[season];
    const episode = episodes.find((episode) => episode.path === path)!;
    const paths = episodes.map((episode) => episode.path);
    const done = episodes.every(({ watched }) => watched?.seen);
    onMenu(episodeName(episode), [
      ...watchedOptions(path, episode.watched, () => seriesProgramme(series, path, true)),
      seenOption(`${seasonName(number)} ${done ? "not seen" : "seen"}`, paths, !done),
    ]);
  }

  // Nothing in this tab: A finds it some.
  const EMPTY: Record<Tab, { heading: string; text: string }> = {
    films: { heading: "No films yet", text: "Put them in your Videos folder or add the folder they are in. Best with the year in the name: The Matrix (1999).mkv" },
    series: { heading: "No series yet", text: "Put them in your Videos folder or add the folder they are in. Episodes are known by names like Dark S01E01.mkv" },
    music: { heading: "No music yet", text: "Put songs in your Music folder or add the folder they are in." },
    videos: { heading: "No videos yet", text: "What you recorded shows here, from your Videos folder and the film folders you add." },
  };
  const nothing = $derived(all !== null && sections.length === 0);
  $effect(() => {
    if ((!nothing && all) || covered || page) return;
    return onAction((action) => {
      if (action === "confirm" && nothing) lookElsewhere(tab === "music" ? "music" : "videos");
      else act(action);
    });
  });

  const hints = $derived.by((): Hint[] => {
    const back: Hint = { button: "back", label: "Back" };
    const menu: Hint = { button: "options", label: "Options" };
    if (film) return [{ button: "confirm", label: "Play" }, menu, back];
    if (series) return [{ button: "confirm", label: "Play" }, ...(series.seasons.length > 1 ? [{ button: "bumpers" as const, label: "Season" }] : []), menu, back];
    if (album) return [{ button: "confirm", label: "Play" }, { button: "pause", label: "Shuffle" }, ...(on ? [{ button: "media" as const, label: "Player" }] : []), menu, back];
    if (nothing) return [{ button: "confirm", label: "Add a folder" }, { button: "bumpers", label: "Switch" }, back];
    return [
      { button: "confirm", label: tab === "videos" ? "Play" : "Open" },
      ...(tab === "music" ? [{ button: "pause" as const, label: "Shuffle" }] : []),
      { button: "bumpers", label: "Switch" },
      menu,
      back,
    ];
  });
</script>

<!-- What is open stands over the shelf it was chosen from, which waits as it was. -->
<div class="shelves" class:behind={page}>
  {#key tab}
    <div in:fade={{ duration: duration.element, easing: cubicOut }}>
      {#if nothing}
        <div class="empty">
          <h2>{EMPTY[tab].heading}</h2>
          <p>{library.looking ? "Looking through your folders…" : EMPTY[tab].text}</p>
        </div>
      {:else if all}
        <MediaGrid {sections} bind:focusKey={() => focus[tab] ?? null, (key) => (focus[tab] = key)} covered={covered || !!page} onConfirm={choose} onAct={act} />
      {/if}
    </div>
  {/key}
</div>

{#if page}
  <div class="page" in:fade={{ duration: duration.screen, easing: cubicOut }} out:fade={{ duration: duration.screen / 2 }}>
    {#if film}
      <FilmPage {film} {covered} onPlay={(anew) => show(filmProgramme(film, anew))} onOptions={() => options(filmItem(film))} onBack={closePage} />
    {:else if series}
      <SeriesPage
        {series}
        {covered}
        onPlay={(episode) => show(seriesProgramme(series, episode.path))}
        onOptions={(episode, season) => seriesOptions(series, episode.path, season)}
        onBack={closePage}
      />
    {:else if album}
      <AlbumPage {album} {covered} onOptions={(song) => onMenu(album.songs[song].title, songOptions(album, song))} onBack={closePage} />
    {/if}
  </div>
{/if}

<header>
  <h1><span class="symbol"><PlaceIcon place="media" /></span>Media</h1>
  {#if !page}
    <nav transition:fade={{ duration: duration.micro }}>
      {#each TABS as { id, name } (id)}
        <span class:chosen={id === tab}>{name}</span>
      {/each}
    </nav>
  {/if}
  <div class="hints"><Hints {hints} /></div>
</header>

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    padding: 6vh var(--edge) 0;
  }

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

  nav {
    display: flex;
    gap: 3.4vh;
    margin-left: 6vh;
    font-size: 2.3vh;
    font-weight: 600;
  }

  nav span {
    position: relative;
    opacity: 0.5;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  nav .chosen {
    opacity: 1;
  }

  nav span::after {
    content: "";
    position: absolute;
    right: 0;
    bottom: -0.9vh;
    left: 0;
    height: 0.3vh;
    background: var(--accent);
    transform: scaleX(0);
    transition: transform var(--motion-element) var(--ease-out);
  }

  nav .chosen::after {
    transform: none;
  }

  .hints {
    margin-left: auto;
  }

  .shelves {
    transition: opacity var(--motion-screen) var(--ease-out);
  }

  .shelves.behind {
    opacity: 0;
  }

  .page {
    position: fixed;
    inset: 0;
    z-index: 1;
  }

  .empty {
    position: fixed;
    inset: 0;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 1.8vh;
    text-align: center;
  }

  .empty h2 {
    margin: 0;
    font-size: 3.6vh;
    font-weight: 600;
  }

  .empty p {
    max-width: 90vh;
    margin: 0;
    font-size: 2.1vh;
    font-weight: 500;
    line-height: 1.5;
    color: var(--text-dim);
  }
</style>
