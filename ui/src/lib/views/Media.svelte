<script lang="ts" module>
  import type { StartFocus } from "../media/Start.svelte";

  /** The start page, or everything of a kind. */
  type Tab = "start" | Kind;
  /** The film, series or album whose page is open. */
  type Open = { kind: Kind; key: string } | null;

  // Where it was left, so coming back from a film (or from Home) lands there.
  const remembered: { tab: Tab; start: StartFocus; focus: Partial<Record<Kind, string | null>>; open: Open } = {
    tab: "start",
    start: { row: null, cards: {} },
    focus: {},
    open: null,
  };

  /** Media opens on this film, series or album the next time it comes. */
  export function openOn(kind: Kind, key: string): void {
    remembered.tab = kind;
    remembered.focus[kind] = key;
    remembered.open = { kind, key };
  }

  /** All the songs there are, as one album. */
  const ALL_SONGS = "all songs";
  /** The start page's rows of what is new are this long. */
  const NEWEST = 20;
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade, type TransitionConfig } from "svelte/transition";
  import { cue } from "../audio";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import type { MenuOption } from "../components/Menu.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import type { Programme } from "../film/film";
  import { day } from "../format";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import AlbumPage from "../media/AlbumPage.svelte";
  import { arrange, arrangeAlbums, byFolder, choices, folderOf, isSeen, shown } from "../media/arrange";
  import Backdrop from "../media/Backdrop.svelte";
  import FilmPage from "../media/FilmPage.svelte";
  import type { Item, Section } from "../media/item";
  import { FOLDER, KIND, KINDS } from "../media/kinds";
  import {
    albumLine,
    begun,
    clipProgramme,
    episodeName,
    filmLine,
    filmProgramme,
    hide,
    inProgress,
    lastWatched,
    left,
    library,
    mark,
    nameOf,
    progress,
    readAgain,
    readLibrary,
    readTickets,
    seasonName,
    seriesLine,
    seriesProgramme,
    upNext,
    type Album,
    type Clip,
    type Film,
    type Kind,
    type Series,
    type Watched,
  } from "../media/library.svelte";
  import { pinOption } from "../pins.svelte";
  import { ALL, isPinned, looks, OWN_ROWS, pin, setBackground, setLook, setRows, SHAPES, SIZES, SORTS, UNSEEN, type Shape, type Size, type Sort } from "../media/looks.svelte";
  import MediaGrid from "../media/MediaGrid.svelte";
  import SeriesPage from "../media/SeriesPage.svelte";
  import { playSongs, shuffle, songOn } from "../media/songs.svelte";
  import Start from "../media/Start.svelte";
  import Tabs from "../media/Tabs.svelte";
  import Tickets from "../media/Tickets.svelte";
  import ViewPanel, { type Choice } from "../media/ViewPanel.svelte";
  import { duration } from "../motion";
  import { stage } from "../stage.svelte";

  // The user's films, series, music and videos: four parts, each with folders of
  // its own that the user added, and nothing from anywhere else. First its start
  // page, with the parts to go into and the rows they like under them; the
  // bumpers go from part to part, X changes how the one that is open looks. A film plays in a window of its own over avalon
  // (film/Film.svelte), music in avalon's player, wherever you go.
  interface Props {
    onShow: (programme: Programme) => void;
    onMenu: (title: string, options: MenuOption[]) => void;
    /** The folders of a part, or straight to adding one. */
    onFolders: (kind: Kind, adding?: boolean) => void;
    /** A menu is open over it. */
    covered: boolean;
    run: (task: () => Promise<unknown>) => Promise<void>;
    onBack: () => void;
  }

  let { onShow, onMenu, onFolders, covered, run, onBack }: Props = $props();

  const all = $derived(library.all);
  const albums = $derived(all?.albums ?? []);
  const count = $derived<Record<Kind, number>>({
    films: all?.films.length ?? 0,
    series: all?.series.length ?? 0,
    music: albums.length,
    videos: all?.clips.length ?? 0,
  });
  const foldersOf = (kind: Kind) => all?.sources.filter((source) => source.kind === kind).length ?? 0;
  /** The kinds there is a folder for. */
  const kinds = $derived(KINDS.filter((kind) => foldersOf(kind) > 0));
  // All of them, so what Media can also hold is there to be found: one without a folder asks for it.
  const tabs = [{ id: "start", name: say.media.start }, ...KINDS.map((kind) => ({ id: kind, name: KIND[kind].name }))];

  let picked = $state<Tab>(remembered.tab);
  const tab = $derived(picked);
  let start = $state.raw<StartFocus>(remembered.start);
  let focus = $state<Partial<Record<Kind, string | null>>>({ ...remembered.focus });
  let open = $state.raw<Open>(remembered.open);
  $effect(() => {
    Object.assign(remembered, { tab, start, focus: { ...focus }, open });
  });

  /** How this part looks is being changed. */
  let changing = $state(false);
  let chosen = $state.raw<Item | null>(null);
  /** The picture behind it all, once it stands there whole (Backdrop). */
  let art = $state<string | null>();

  // The theme rests while a film's picture, or a page, hides all of it.
  $effect(() => {
    stage.filmShows = !!art || !!film || !!series;
    return () => (stage.filmShows = false);
  });

  untrack(() => run(readLibrary));
  /** The box with the tickets is open; "fresh": with that of the film that has just been seen. */
  let tickets = $state<"open" | "fresh" | null>(null);
  let ticketCount = $state(0);
  /** The last ticket there was when a film began. */
  let lastTicket = 0;
  const newestTicket = async () => (await readTickets())[0]?.number ?? 0;

  // Back from a film: how far it was watched is new, and there may be a ticket.
  let wasAway = false;
  $effect(() => {
    if (wasAway && !stage.away) {
      run(readAgain);
      if (showed === "films") run(async () => (await newestTicket()) > lastTicket && (tickets = "fresh"));
      showed = null;
    }
    wasAway = stage.away;
  });
  /** What was put on last. */
  let showed: Kind | null = null;

  // Each kind as a card.

  const filmItem = (film: Film): Item => ({
    kind: "films",
    key: film.id,
    title: nameOf(film),
    line: filmLine(film),
    text: film.about?.description,
    images: film.poster,
    background: film.background,
    progress: progress(film.watched),
    seen: film.watched?.seen,
  });

  const seriesItem = (series: Series): Item => ({
    kind: "series",
    key: series.id,
    title: nameOf(series),
    line: seriesLine(series),
    text: series.about?.description,
    images: series.poster,
    background: series.background,
    seen: isSeen(series),
  });

  const on = $derived(songOn());
  const albumItem = (album: Album): Item => ({
    kind: "music",
    key: album.id,
    title: album.title,
    line: albumLine(album),
    file: album.cover,
    whole: true,
    on: on !== null && album.songs.some((song) => song.path === on),
  });

  const clipItem = (clip: Clip): Item => ({
    kind: "videos",
    key: clip.path,
    title: clip.title,
    line: [clip.folder, day(clip.added), left(clip.watched)].filter(Boolean).join(" · "),
    file: clip.path,
    progress: progress(clip.watched),
    seen: clip.watched?.seen,
  });

  /** As a wide picture: the film's own before its poster. */
  const wide = (item: Item): Item => ({ ...item, images: [...(item.background ?? []), ...(item.images ?? [])] });

  /** What was left in the middle, the last one first, whatever it is. */
  const goingOn = $derived.by((): Item[] => {
    if (!all) return [];
    const films = all.films.filter((film) => begun(film.watched)).map((film) => ({ at: film.watched!.at, item: wide(filmItem(film)) }));
    const clips = all.clips.filter((clip) => begun(clip.watched)).map((clip) => ({ at: clip.watched!.at, item: clipItem(clip) }));
    const series = all.series.filter(inProgress).map((series) => ({ at: lastWatched(series), item: nextEpisode(series) }));
    return [...films, ...clips, ...series].sort((a, b) => b.at - a.at).map(({ item }) => item);
  });

  function nextEpisode(series: Series): Item {
    const next = upNext(series);
    const season = series.seasons[next.season];
    const episode = season.episodes[next.episode];
    const item = wide(seriesItem(series));
    return {
      ...item,
      line: [say.media.seasonEpisode(seasonName(season.number), episode.number), episodeName(episode), left(episode.watched)].filter(Boolean).join(" · "),
      text: episode.description ?? item.text,
      images: [...episode.picture, ...item.images!],
      progress: progress(episode.watched),
    };
  }

  /** Every song, by name, in one album; only where there is more than one album. */
  const everySong = $derived.by((): Album | null => {
    if (albums.length < 2) return null;
    const songs = albums.flatMap((album) => album.songs).sort((a, b) => a.title.localeCompare(b.title));
    return { id: ALL_SONGS, title: say.media.allSongs, artist: say.media.everything, year: null, cover: songs.find((song) => song.cover)?.cover ?? null, songs };
  });

  // The start page: the parts, then its rows as the user arranged them, without those that are empty.

  const PARTS = "parts";
  /** What is counted in a part. */
  const COUNTED = { ...say.counted, music: say.counted.albums };
  const partItem = (kind: Kind): Item => {
    const folders = foldersOf(kind);
    return {
      kind,
      part: true,
      key: kind,
      title: KIND[kind].name,
      line: folders > 0 ? `${COUNTED[kind](count[kind])} · ${say.counted.folders(folders)}` : say.media.noFolder,
      text: KIND[kind].about,
    };
  };

  const ROW_NAMES: Record<string, string> = say.media.rows;
  const newest = <T extends { added: number }>(them: T[]) => [...them].sort((a, b) => b.added - a.added).slice(0, NEWEST);
  const folders = $derived(byFolder(all?.clips ?? [], "added"));

  function startRow(id: string): Section | null {
    const row = (shape: Section["shape"], items: Item[]): Section => ({ key: id, heading: ROW_NAMES[id], shape, items });
    switch (id) {
      case "continue":
        return row("wide", goingOn);
      case "films":
        return row("poster", newest(all?.films ?? []).map(filmItem));
      case "series":
        return row("poster", newest(all?.series ?? []).map(seriesItem));
      case "music":
        return row("square", albums.slice(0, NEWEST).map(albumItem));
      case "videos":
        return row("wide", newest(all?.clips ?? []).map(clipItem));
      default: {
        const folder = folders.find(({ path }) => path === id);
        return folder ? { key: id, heading: folder.name, shape: "wide", items: folder.clips.map(clipItem) } : null;
      }
    }
  }
  const rows = $derived<Section[]>([
    { key: PARTS, heading: null, shape: "part", items: KINDS.map(partItem) },
    ...looks.rows.flatMap(({ id, on }) => (on ? (startRow(id) ?? []) : [])).filter(({ items }) => items.length > 0),
  ]);

  // Everything of a kind.

  const look = $derived(tab === "start" ? null : looks.tabs[tab]);
  const sections = $derived.by((): Section[] => {
    if (!all || tab === "start" || !look) return [];
    const one = (shape: Section["shape"], items: Item[]): Section[] => (items.length > 0 ? [{ key: "all", heading: null, shape, items }] : []);
    const pictures = look.shape === "pictures";
    switch (tab) {
      case "films": {
        const items = arrange(all.films, look).map(filmItem);
        return one(pictures ? "wide" : "poster", pictures ? items.map(wide) : items);
      }
      case "series": {
        const items = arrange(all.series, look).map(seriesItem);
        return one(pictures ? "wide" : "poster", pictures ? items.map(wide) : items);
      }
      case "music":
        return one("square", [...(everySong ? [everySong] : []), ...arrangeAlbums(albums, look.sort)].map(albumItem));
      case "videos":
        return byFolder(all.clips, look.sort).map(({ path, name, clips }) => ({ key: path, heading: name, shape: "wide", items: clips.map(clipItem) }));
    }
  });

  const SHOWN: Record<string, string> = { [ALL]: say.media.all, [UNSEEN]: say.media.notSeen };
  const showing = $derived(tab === "films" ? shown(all?.films ?? [], look!.show) : tab === "series" ? shown(all?.series ?? [], look!.show) : ALL);
  const summary = $derived.by(() => {
    if (tab === "start") return "";
    const cards = sections.reduce((sum, { items }) => sum + items.length, 0) - (tab === "music" && everySong ? 1 : 0);
    return [showing !== ALL && (SHOWN[showing] ?? showing), COUNTED[tab](cards)].filter(Boolean).join(" · ");
  });

  // What is chosen, and what is done with it.

  const filmOf = (key: string) => all?.films.find(({ id }) => id === key);
  const seriesOf = (key: string) => all?.series.find(({ id }) => id === key);
  const albumOf = (key: string) => (key === ALL_SONGS ? everySong : albums.find(({ id }) => id === key));
  const clipOf = (key: string) => all?.clips.find(({ path }) => path === key);

  const film = $derived(open?.kind === "films" ? filmOf(open.key) : undefined);
  const series = $derived(open?.kind === "series" ? seriesOf(open.key) : undefined);
  const album = $derived(open?.kind === "music" ? albumOf(open.key) : undefined);
  const page = $derived(film ?? series ?? album);

  function choose(item: Item) {
    if (item.part) return enter(item.kind);
    const clip = item.kind === "videos" && clipOf(item.key);
    if (clip) return show(clipProgramme(clip));
    cue("enter");
    open = { kind: item.kind, key: item.key };
  }

  /** On the row of what was left in the middle, A goes on with it. */
  function goOn(item: Item) {
    const film = item.kind === "films" && filmOf(item.key);
    if (film) return showFilm(film);
    const series = item.kind === "series" && seriesOf(item.key);
    if (!series) return choose(item);
    const next = upNext(series);
    show(seriesProgramme(series, series.seasons[next.season].episodes[next.episode].path));
  }

  function show(programme: Programme) {
    cue("launch");
    onShow(programme);
  }

  function showFilm(film: Film, anew = false) {
    run(async () => {
      lastTicket = await newestTicket();
      showed = "films";
    });
    show(filmProgramme(film, anew));
  }

  function closePage() {
    cue("leave");
    open = null;
  }

  /** Which way the tabs last went: what comes arrives from there. */
  let way = $state(1);
  function turn(by: 1 | -1) {
    const next = tabs[tabs.findIndex(({ id }) => id === tab) + by];
    if (!next) return cue("bump");
    cue("move");
    way = by;
    picked = next.id as Tab;
  }

  function toTab(to: Tab) {
    if (to === tab) return;
    const at = (id: Tab) => tabs.findIndex((one) => one.id === id);
    cue("move");
    way = at(to) > at(tab) ? 1 : -1;
    picked = to;
  }

  function enter(kind: Kind) {
    cue("enter");
    way = 1;
    picked = kind;
  }

  /** Back to the parts, onto the one that was open. */
  function leave(kind: Kind) {
    cue("leave");
    way = -1;
    start = { row: PARTS, cards: { ...start.cards, [PARTS]: kind } };
    picked = "start";
  }

  function act(action: Action, item?: Item, row?: Section) {
    switch (action) {
      case "previous":
      case "next":
        return turn(action === "previous" ? -1 : 1);
      case "back":
        return tab === "start" ? onBack() : leave(tab);
      case "options":
        return options(item, row?.key === "continue" && item?.kind !== "videos");
      case "pause":
        cue("menuOpen");
        changing = true;
        return;
      default:
        cue("bump");
    }
  }

  const ICONS = {
    play: "M7 4.5l11.5 7.5L7 19.5z",
    anew: "M4 5v5h5M4.5 10a8 8 0 1 1-.5 4",
    about: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 11v5.5M12 7.5h.01",
    shuffle: "M3 7h4l9 10h5M3 17h4l3-3.3M13.5 9.8L16 7h5M18.5 4.5L21 7l-2.5 2.5M18.5 14.5L21 17l-2.5 2.5",
    seen: "M4 12.5l5 5L20 6.5",
    unseen: "M5 12h14",
    hide: "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M4 20L20 4",
    row: "M3 5h18M3 9h5v10H3zM10 9h5v10h-5zM17 9h4v10h-4z",
    // A ticket, and where it tears.
    ticket: "M3 6h18v12H3zM15.5 6v2M15.5 10.5v3M15.5 16v2M6.5 10.5h5.5M6.5 13.5h3.5",
  };

  const seenOption = (label: string, films: string[], seen: boolean): MenuOption => ({
    label,
    icon: seen ? ICONS.seen : ICONS.unseen,
    run: () => {
      cue(seen ? "add" : "remove");
      run(() => mark(films, seen));
    },
  });

  const hideOption = (kind: Kind, key: string, name: string, label = say.common.hide): MenuOption => ({
    label,
    icon: ICONS.hide,
    run: () => {
      cue("remove");
      open = null;
      run(() => hide({ kind, key, name }));
    },
  });

  const songOptions = ({ songs }: Album, at = 0): MenuOption[] => [
    { label: say.media.play, icon: ICONS.play, run: () => (cue("toggleOn"), playSongs(songs, at)) },
    { label: say.media.shuffle, icon: ICONS.shuffle, run: () => (cue("toggleOn"), shuffle(songs)) },
  ];

  const watchedOptions = (path: string, watched: Watched | null, anew: () => void): MenuOption[] => [
    ...(begun(watched) ? [{ label: say.media.startOver, icon: ICONS.anew, run: anew }] : []),
    watched?.seen ? seenOption(say.media.markNotSeen, [path], false) : seenOption(say.media.markSeen, [path], true),
  ];

  function ownOptions({ kind, key, title }: Item): MenuOption[] {
    switch (kind) {
      case "films": {
        const film = filmOf(key)!;
        return [...watchedOptions(film.path, film.watched, () => showFilm(film, true)), hideOption(kind, key, title)];
      }
      case "series": {
        const paths = seriesOf(key)!.seasons.flatMap(({ episodes }) => episodes.map(({ path }) => path));
        const seen = isSeen(seriesOf(key)!);
        return [pinOption({ kind: "series", id: key, name: title }, onMenu), seenOption(seen ? say.media.markNotSeen : say.media.markSeen, paths, !seen), hideOption(kind, key, title)];
      }
      case "music":
        return [...songOptions(albumOf(key)!), ...(key === ALL_SONGS ? [] : [hideOption(kind, key, title)])];
      case "videos": {
        const clip = clipOf(key)!;
        const folder = folderOf(clip.path);
        const pinned = isPinned(folder);
        return [
          ...watchedOptions(clip.path, clip.watched, () => show(clipProgramme(clip, true))),
          hideOption(kind, key, title),
          hideOption(kind, folder, clip.folder, say.media.hideAllOf(clip.folder)),
          {
            label: pinned ? say.media.offStart(clip.folder) : say.media.onStart(clip.folder),
            icon: ICONS.row,
            run: () => {
              cue(pinned ? "remove" : "add");
              pin(folder, !pinned);
            },
          },
        ];
      }
    }
  }

  /** `about`: its page is not a press away, for A plays it. */
  function options(item?: Item, about = false) {
    const kind = item?.kind ?? (tab as Kind);
    onMenu(item?.title ?? KIND[kind].name, [
      ...(item && about ? [{ label: item.kind === "series" ? say.media.allEpisodes : say.media.aboutIt, icon: ICONS.about, run: () => (cue("enter"), (open = { kind: item.kind, key: item.key })) }] : []),
      ...(item && !item.part ? ownOptions(item) : []),
      ...(kind === "films" ? [{ label: say.tickets.title, icon: ICONS.ticket, run: () => (cue("enter"), (tickets = "open")) }] : []),
      ...(page ? [] : [{ label: KIND[kind].folders, icon: FOLDER, run: () => onFolders(kind) }]),
    ]);
  }

  function seriesOptions(series: Series, path: string, season: number) {
    const { episodes, number } = series.seasons[season];
    const episode = episodes.find((episode) => episode.path === path)!;
    const paths = episodes.map((episode) => episode.path);
    const done = episodes.every(({ watched }) => watched?.seen);
    onMenu(episodeName(episode), [
      ...watchedOptions(path, episode.watched, () => show(seriesProgramme(series, path, true))),
      seenOption((done ? say.media.seasonNotSeen : say.media.seasonSeen)(seasonName(number)), paths, !done),
      hideOption("series", series.id, nameOf(series), say.media.hideThis(nameOf(series))),
    ]);
  }

  // How it looks (X).

  const SORT_NAMES: Record<Sort, string> = say.media.sorts;
  const SIZE_NAMES: Record<Size, string> = { small: say.media.small, medium: say.media.medium, large: say.media.large };
  const SHAPE_NAMES: Record<Shape, string> = { posters: say.media.posters, pictures: say.media.pictures };

  /** One of several, gone through with left and right; it does not go round. */
  function several<T extends string>(name: string, values: T[], now: T, names: Record<string, string>, set: (value: T) => void): Choice {
    return {
      name,
      value: names[now] ?? now,
      turn: (by) => {
        const next = values[values.indexOf(now) + by];
        if (next === undefined) return false;
        set(next);
        return true;
      },
    };
  }

  const background = $derived<Choice>({ name: say.media.backgroundPicture, on: looks.background, flip: () => setBackground(!looks.background) });

  const viewChoices = $derived.by((): Choice[] => {
    if (tab === "start") return [...startChoices, background];
    const { sort, size, shape } = look!;
    const films = tab === "films" ? all?.films : tab === "series" ? all?.series : null;
    return [
      ...(films ? [several(say.common.show, choices(films), showing, SHOWN, (show) => setLook(tab, { show }))] : []),
      several(say.common.sortBy, SORTS[tab], sort, SORT_NAMES, (sort) => setLook(tab, { sort })),
      several(say.media.size, SIZES, size, SIZE_NAMES, (size) => setLook(tab, { size })),
      ...(films ? [several(say.media.shape, SHAPES, shape, SHAPE_NAMES, (shape) => setLook(tab, { shape })), background] : []),
    ];
  });

  /** Of a kind the user has, or a folder they pinned that is still there. */
  const canBeRow = (id: string) => (id === "continue" ? true : (OWN_ROWS as readonly string[]).includes(id) ? kinds.includes(id as Kind) : folders.some(({ path }) => path === id));
  const startChoices = $derived(
    looks.rows
      .filter(({ id }) => canBeRow(id))
      .map(({ id, on }, i, there): Choice => ({
        name: ROW_NAMES[id] ?? folders.find(({ path }) => path === id)!.name,
        on,
        flip: () => setRows(looks.rows.map((row) => (row.id === id ? { id, on: !on } : row))),
        carry: (by) => {
          const other = there[i + by]?.id;
          if (!other) return false;
          const order = looks.rows.map((row) => ({ ...row }));
          const [from, to] = [id, other].map((one) => order.findIndex((row) => row.id === one));
          [order[from], order[to]] = [order[to], order[from]];
          setRows(order);
          return true;
        },
      })),
  );

  // Nothing in a part: no folder yet, or nothing in those there are.
  const nothing = $derived(all !== null && tab !== "start" && sections.length === 0);
  /** Why there is nothing: no folder of its own yet, still looking, or none were found. */
  const empty = $derived.by(() => {
    if (tab === "start") return { heading: "", text: "" };
    const { noneYet, choose, none, notFound } = KIND[tab];
    if (!kinds.includes(tab)) return { heading: noneYet, text: choose };
    return library.looking ? { heading: say.media.lookingThrough, text: "" } : { heading: none, text: notFound };
  });
  $effect(() => {
    if (!nothing || resting) return;
    return onAction((action) => (action === "confirm" ? onFolders(tab as Kind, true) : act(action)));
  });
  $effect(() => {
    if (nothing) chosen = null;
  });

  const resting = $derived(covered || changing || !!page || tickets !== null);

  const hints = $derived.by((): Hint[] => {
    const back: Hint = { button: "back", label: say.common.back };
    const menu: Hint = { button: "options", label: say.common.options };
    const view: Hint = { button: "pause", label: say.common.view };
    if (tickets) return ticketCount > 0 ? [{ button: "move", label: say.tickets.tickets }, menu, back] : [back];
    if (film) return [{ button: "confirm", label: say.media.play }, menu, back];
    if (series) return [{ button: "confirm", label: say.media.play }, ...(series.seasons.length > 1 ? [{ button: "bumpers" as const, label: say.media.aSeason }] : []), menu, back];
    if (album) return [{ button: "confirm", label: say.media.play }, { button: "pause", label: say.media.shuffle }, ...(on ? [{ button: "media" as const, label: say.media.player }] : []), menu, back];
    if (nothing) return [{ button: "confirm", label: say.media.addFolder }, view, ...(kinds.includes(tab as Kind) ? [menu] : []), back];
    const plays = (chosen?.kind === "videos" && !chosen.part) || (tab === "start" && start.row === "continue");
    return [{ button: "confirm", label: plays ? say.media.play : say.common.open }, view, menu, back];
  });

  // What comes slides in a little from the side it is on; what goes only fades, quickly.
  function arrive(_node: Element): TransitionConfig {
    return { duration: duration.glide, easing: cubicOut, css: (t, u) => `opacity: ${t}; transform: translateX(${way * u * 5}vh)` };
  }
</script>

<Backdrop images={chosen?.background ?? []} on={looks.background} behind={tab === "start" ? "shelves" : "wall"} bind:whole={art} />

<!-- What is open stands over the shelf it was chosen from, which waits as it was. -->
<div class="shelves" class:behind={page}>
  {#if all}
    {#key tab}
      <div class="part" in:arrive out:fade={{ duration: duration.micro }}>
        {#if nothing}
          <div class="empty">
            <h2>{empty.heading}</h2>
            {#if empty.text}<p>{empty.text}</p>{/if}
          </div>
        {:else if tab === "start"}
          <Start {rows} bind:focus={start} covered={resting} onConfirm={(item, row) => (row.key === "continue" ? goOn(item) : choose(item))} onAct={act} onChosen={(item) => (chosen = item)} />
        {:else}
          <MediaGrid
            {sections}
            {summary}
            {art}
            size={look!.size}
            bind:focusKey={() => focus[tab] ?? null, (key) => (focus[tab] = key)}
            covered={resting}
            onConfirm={choose}
            onAct={act}
            onChosen={(item) => (chosen = item)}
          />
        {/if}
      </div>
    {/key}
  {/if}
</div>

{#if page}
  <div class="page" in:fade={{ duration: duration.screen, easing: cubicOut }} out:fade={{ duration: duration.screen / 2 }}>
    {#if film}
      <FilmPage {film} covered={covered || tickets !== null} onPlay={(anew) => showFilm(film, anew)} onOptions={() => options(filmItem(film))} onBack={closePage} />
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

{#if tickets}
  <Tickets
    fresh={tickets === "fresh"}
    bind:count={ticketCount}
    {covered}
    {onMenu}
    {run}
    onBack={() => {
      cue("leave");
      tickets = null;
    }}
  />
{/if}

<header>
  <ScreenTitle place="media" name={tickets ? say.tickets.title : say.places.media} />
  {#if !page && !tickets && all}
    <div class="tabs" transition:fade={{ duration: duration.micro }}><Tabs {tabs} chosen={tab} onChoose={(id) => !resting && toTab(id as Tab)} /></div>
  {/if}
  <div class="hints"><Hints {hints} /></div>
</header>

{#if changing}
  <ViewPanel title={tab === "start" ? say.media.rowsOnStart : KIND[tab].name} choices={viewChoices} onClose={() => (changing = false)} />
{/if}

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    padding: 5vh var(--edge) 0;
  }

  .tabs {
    margin-left: 6vh;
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

  .part,
  .page {
    position: fixed;
    inset: 0;
  }

  .page {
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
    font-size: 4vh;
    font-weight: 600;
  }

  .empty p {
    max-width: 90vh;
    margin: 0;
    font-size: 2.2vh;
    font-weight: 500;
    line-height: 1.5;
    color: rgb(244 244 245 / 0.72);
  }
</style>
