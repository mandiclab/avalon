<script lang="ts">
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount, tick, untrack } from "svelte";
  import { cubicInOut, cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { api, imageSources } from "./lib/api";
  import { backdropSources } from "./lib/images";
  import { cue, powerUp, setAmbient, setAside, setMasterVolume, setVolumes } from "./lib/audio";
  import { watchDownloads } from "./lib/downloads.svelte";
  import { onErrand } from "./lib/errand";
  import { feed, feedIsOld, feedItems, keepFeed, readFeed, readSeries } from "./lib/feed.svelte";
  import type { FeedLevel } from "./lib/components/Feed.svelte";
  import { hoursOf } from "./lib/format";
  import { explain, language, LANGUAGES, say, type Language } from "./lib/lang";
  import { onSale, readWishlist, wishLine, wishlist, wishlistSections, wishTag } from "./lib/wishlist.svelte";
  import { WISH_SORTS, WISH_SORT_NAMES, type WishSort } from "./lib/wishSort";
  import { addCube, inMenu, removeCube, type MenuCube } from "./lib/menuCubes.svelte";
  import { noteFailure } from "./lib/failures";
  import { fresh } from "./lib/fresh";
  import { cursorOf, cursors, ownLights } from "./lib/cursors.svelte";
  import { dressPads, input, newPlace, onContinue, onMedia, onMenu, onSearch, startInput, TOUCH_PLACES } from "./lib/input";
  import { command, heard, media, tagsOf, type Tags } from "./lib/media.svelte";
  import type { ArtworkKind, Game, GameBoxes, GameId, Manage, Manual, Playing, Profile, Screen, Shelf } from "./lib/types";
  import { duration, viewSwap } from "./lib/motion";
  import { readScreens, screenName, screens } from "./lib/screens.svelte";
  import Ambient from "./lib/components/Ambient.svelte";
  import Boot from "./lib/components/Boot.svelte";
  import Pointer from "./lib/components/Pointer.svelte";
  import PowerOff from "./lib/components/PowerOff.svelte";
  import Starting from "./lib/components/Starting.svelte";
  import Menu, { type MenuOption } from "./lib/components/Menu.svelte";
  import ArtworkPicker from "./lib/components/ArtworkPicker.svelte";
  import GalleryKey from "./lib/components/GalleryKey.svelte";
  import Rename from "./lib/components/Rename.svelte";
  import { KEY_PAGE } from "./lib/gallery.svelte";
  import MiniPlayer from "./lib/components/MiniPlayer.svelte";
  import ShelfScene from "./lib/components/ShelfScene.svelte";
  import Warmup from "./lib/components/Warmup.svelte";
  import ViewMenu, { type Destination } from "./lib/components/ViewMenu.svelte";
  import { openBackup, restoreBackup } from "./lib/backup";
  import { APPS, type WebApp } from "./lib/browser/apps";
  import { closeTab, closeWeb, hushWeb, pauseWeb, toggleWeb, watchWeb, web, type Tab } from "./lib/browser/playing.svelte";
  import { forgetVisited, toggleSite, type Site } from "./lib/browser/sites.svelte";
  import { AWAY_ICONS, STAY, sureOptions, type Away } from "./lib/away";
  import { HIDE, OFF_HOME, RESTART, SHOW, TO_HOME } from "./lib/shapes";
  import Search from "./lib/components/Search.svelte";
  import TopBar from "./lib/components/TopBar.svelte";
  import GameGrid, { type GridSection } from "./lib/views/GameGrid.svelte";
  import ShelfEditor from "./lib/views/ShelfEditor.svelte";
  import Home from "./lib/views/Home.svelte";
  import GamePage, { type PageLevel } from "./lib/views/GamePage.svelte";
  import Browser from "./lib/views/Browser.svelte";
  import Media, { openOn } from "./lib/views/Media.svelte";
  import PadLight from "./lib/views/PadLight.svelte";
  import Pairing from "./lib/views/Pairing.svelte";
  import Phone from "./lib/views/Phone.svelte";
  import MediaFolders from "./lib/views/MediaFolders.svelte";
  import MediaHidden from "./lib/views/MediaHidden.svelte";
  import Trophies from "./lib/views/Trophies.svelte";
  import Controllers from "./lib/views/Controllers.svelte";
  import Downloads from "./lib/views/Downloads.svelte";
  import { pinnedProgramme, pinOption, readPinned, type Pin } from "./lib/pins.svelte";
  import { trophies } from "./lib/trophies.svelte";
  import type { SeriesCard } from "./lib/media/feedCard";
  import { clipProgramme, getPlayer, library as mediaLibrary, seriesProgramme, showFilm, type Kind } from "./lib/media/library.svelte";
  import { gameLamp, ownLamp, themeLamp } from "./lib/padLight";
  import { watchIntros } from "./lib/media/intros";
  import { playSongs, watchSongs } from "./lib/media/songs.svelte";
  import { watchGameMusic } from "./lib/gameMusic/index.svelte";
  import { askPlayer, phones, playingOf, sharePhone } from "./lib/phone.svelte";
  import type { Ask, Shown } from "./lib/phoneTalk";
  import { openPlayers, shareMusic } from "./lib/players.svelte";
  import type { Thing } from "./lib/search";
  import type { Programme } from "./lib/film/film";
  import Settings, { openOnUpdate } from "./lib/views/Settings.svelte";
  import { holdLamps, startLamps } from "./lib/lamplight";
  import { rest, songsShow, watchQuiet, watchSongPicture } from "./lib/quiet.svelte";
  import { SAVER } from "./savers";
  import { broughtSaver, saverName, savers, saverThere } from "./savers/brought.svelte";
  import type { OwnSaver } from "./savers/ids";
  import Music from "./savers/music/Music.svelte";
  import SaverPage from "./savers/Page.svelte";
  import { DESIGNED_VOLUME, setSetting, settings, SONG_PICTURES, speak, spokeAnew } from "./lib/settings.svelte";
  import { boxThemes, shelfTheme, shelfThemes, type Case } from "./lib/shelfThemes.svelte";
  import { SHADE } from "./lib/sheet";
  import { themeById, tileFill } from "./lib/themes";
  import { chooseOutput, readSound, sound } from "./lib/sound.svelte";
  import { stage, type GoingAway, type Power } from "./lib/stage.svelte";
  import { suited } from "./lib/strength";
  import { perfectGames, totalHours } from "./lib/stats";
  import { getUpdate, lookNowAndThen, putUpdate, updates } from "./lib/updates.svelte";
  import { played } from "./lib/versions";

  type View = "home" | "library" | "shelves" | "settings" | "hidden" | "merge" | "wishlist" | "browser" | "media" | "mediaFolders" | "mediaHidden" | "padLight" | "controllers" | "pairing" | "phone" | "trophies" | "downloads";

  let view = $state<View>(spokeAnew ? "settings" : "home");
  let power = $state<Power>("booting");
  /** Made anew after a game that had all the memory (src-tauri/src/sleep.rs): it is not a start. */
  const back = new URLSearchParams(location.search).has("back") || spokeAnew;
  // The first start: the graphics that suit this computer are found out while the name is on the screen.
  let suits = $state(settings.graphics !== null);
  if (settings.graphics === null)
    suited()
      .catch(() => "high" as const)
      .then((graphics) => {
        setSetting("graphics", graphics);
        suits = true;
      });
  $effect(() => {
    const browser = view === "browser";
    void view;
    newPlace(browser);
  });
  const goingAway = $derived(power === "exit" || power === "restart" || power === "shutdown");
  // Going away, the screen has gone black.
  let dark = $state(false);
  // The library and every game you own have been read once: the home screen
  // and the scene can show.
  let loaded = $state(false);
  let library = $state.raw<Game[]>([]);
  let allGames = $state.raw<Game[]>([]);
  // Every game you own has been read once (the trophies can be counted).
  let ownedLoaded = $state(false);
  // An uninstalled game whose Steam install dialog is opening (its cover pulses).
  let launchingId = $state<string | null>(null);
  // A game starting: only the scene shows until the game comes up in front...
  let starting = $state.raw<Game | null>(null);
  let lastStarted: Game | null = null;
  // ...and then it is being played, avalon behind it, until it closes.
  let playing = $state(false);
  // The game running behind avalon (the overlay's Go to avalon leaves it there), if one is.
  let running = $state<Playing | null>(null);
  let menuOpen = $state(false);
  /** A way out was chosen in it: it asks whether they are sure. And where its cursor starts. */
  let asking = $state<Away | null>(null);
  let menuStart = $state<Away>("exit");
  // The View button's menu (M), and whether it opened straight into the player.
  let viewMenu = $state(false);
  let searching = $state(false);
  /** Media is made anew when the search opens something in it while it is open. */
  let mediaTurn = $state(0);
  let settingsTurn = $state(0);
  const gamesById = $derived(new Map(allGames.map((game) => [game.id, game])));
  // The game whose options are open (the options button on a game), if any.
  let gameMenu = $state.raw<Game | null>(null);
  // The game in the open options menu sits where it can be moved (a shelf, in the Library or on Home).
  let gameMenuMovable = false;
  // The Library section the game in the options menu was chosen in (a shelf's id), if any.
  let gameMenuSection: string | null = null;
  // The game in the open options menu is on a shelf pinned under the home row: it has the Library's options.
  let gameMenuOnShelf = false;
  // The options open on a game's page: its own menu, or the one under Change artwork or Manual.
  let pageMenu = $state<"main" | "artwork" | "manual" | null>(null);
  // Quit game asked once: the same option now asks to be sure.
  let quitting = $state(false);
  /** Another picture for a game is being chosen (Change artwork). */
  let picking = $state.raw<{ game: Game; kind: ArtworkKind } | null>(null);
  /** The game being given another name (its page's options). */
  let renaming = $state.raw<Game | null>(null);
  /** The key of SteamGridDB is being written. */
  let givingKey = $state(false);
  // The shelf whose options are open (Shelves: Move, Pin to home), if any.
  let shelfMenu = $state.raw<Shelf | null>(null);
  // The shelf whose theme is being chosen, if any.
  let themeMenu = $state.raw<Shelf | null>(null);
  /** The game whose box is being chosen. */
  let boxMenu = $state.raw<Game | null>(null);
  /** The menu with the orders of the wishlist. */
  let wishSortMenu = $state(false);
  /** The options of the browser: of a site put on its page, or (`site` null) its own. `sure`: forgetting was chosen once. */
  interface BrowserMenu {
    tab?: Tab;
    app?: WebApp;
    site?: Site;
    sure?: boolean;
  }
  let browserMenu = $state.raw<BrowserMenu | null>(null);
  /** Where the folders of a part of Media (or what is hidden in it) were opened from, and whose they are. */
  let mediaFrom: View = "media";
  let mediaFolders = $state.raw<{ kind: Kind; adding: boolean }>({ kind: "films", adding: false });
  /** The options of something in Media. */
  let mediaMenu = $state.raw<{ title: string; options: MenuOption[] } | null>(null);
  // The merged game whose version to play is being chosen, if any.
  let versionMenu = $state.raw<Game | null>(null);
  // The screen being chosen (Settings > Display), or one gone to, until it is kept.
  let screenMenu = $state<"choose" | "keep" | null>(null);
  /** The menu with what sound can come out of (Settings > Audio). */
  let outputMenu = $state(false);
  let saverMenu = $state(false);
  let songPictureMenu = $state(false);
  let touchpadMenu = $state(false);
  let languageMenu = $state(false);
  /** The language chosen: everything goes dark, and the page starts anew in it. */
  let speaking = $state<Language | null>(null);
  /** Controllers are being paired (Settings > Controls). */
  /** A backup was picked (Settings > System): whether it is to be put back. */
  let backupMenu = $state(false);
  /** What avalon goes away for, when it is to start again by itself: a backup put back, a new version. */
  let startAgain: (() => Promise<void>) | null = null;
  // It goes back by itself after this many seconds: a screen that shows nothing cannot be answered on.
  let screenSeconds = $state(0);
  let shelfEditor = $state<ReturnType<typeof ShelfEditor>>();
  // The views that can carry a game when options > Move is chosen.
  let homeView = $state<ReturnType<typeof Home>>();
  let gridView = $state<ReturnType<typeof GameGrid>>();
  // The Library's shelves (Steam collections) as the user arranged them.
  let shelves = $state.raw<Shelf[]>([]);
  // The games given a box of their own.
  let gameBoxes = $state.raw<GameBoxes>({});
  /** What a game stands in on a shelf that wears `theme` (its id): its own box, or else the shelf's. */
  const boxIn = (theme: string | null) => (game: Game): Case | null =>
    shelfTheme(gameBoxes[game.id] ?? null)?.case ?? shelfTheme(theme)?.case ?? null;
  // The shelves pinned under the home row, with their games, in the shelves' order.
  const pinnedShelves = $derived(
    shelves
      .filter((shelf) => shelf.pinned)
      .map((shelf) => ({
        id: shelf.id,
        name: shelf.name,
        games: shelf.games.flatMap((id) => gamesById.get(id) ?? []),
        theme: shelfTheme(shelf.theme),
        boxOf: boxIn(shelf.theme),
      }))
      .filter((shelf) => shelf.games.length > 0),
  );
  const pinnedScenes = $derived([...new Set(pinnedShelves.flatMap((shelf) => shelf.theme?.scene ?? []))]);
  /** The shelf themes to be seen: on Home, and in the Library if the user likes; and those of single games. */
  const wornThemes = $derived([
    ...new Set(
      shelves
        .filter((shelf) => shelf.games.length > 0 && (shelf.pinned || (settings.libraryBoxes && !shelf.hidden)))
        .flatMap((shelf) => shelfTheme(shelf.theme) ?? [])
        .concat(Object.values(gameBoxes).flatMap((id) => shelfTheme(id) ?? [])),
    ),
  ]);
  let hiddenGames = $state.raw<Game[]>([]);
  let profile = $state<Profile | null>(null);
  // The profile has been read (there may be none): the greeting knows the name.
  let profileRead = $state(false);
  // Library focus, kept so coming back from the shelf editor lands where you left.
  let libraryFocus = $state<string | null>(null);
  // The Library opened from a +: A puts a game where that + stands, or takes it
  // off, instead of opening it. The home row, or a shelf pinned on Home (its id).
  const HOME_ROW = "home";
  let adding = $state<string | null>(null);
  const addingShelf = $derived(shelves.find((shelf) => shelf.id === adding) ?? null);

  // Merging stats: the main game, and the screen to go back to afterwards.
  let mergeInto = $state.raw<Game | null>(null);
  let mergeFrom: View = "home";
  let error = $state<string | null>(null);
  // Home focus, kept here so coming back from another view lands where you left.
  let homeFocus = $state<string | null>(null);
  // The pinned shelf it was on there, if it was on one.
  let homeShelf = $state<string | null>(null);

  /** The trophies: one for every game with all its achievements, but for those put away. */
  const perfect = $derived(ownedLoaded ? perfectGames(allGames).filter((game) => !trophies.hidden.includes(game.id)).length : null);
  /** The trophy the cursor was on in their cabinet. */
  let trophyFocus = $state<GameId | null>(null);

  const libraryIds = $derived(new Set(library.map((game) => game.id)));
  /** The games that are already where games are being added. */
  const addedIds = $derived(addingShelf ? new Set(addingShelf.games) : libraryIds);

  // Lists as read from disk: most of the time nothing in them is new, and then
  // nothing on screen is touched (see fresh.ts).
  const showLibrary = (games: Game[]) => (library = fresh(library, games));
  const showAllGames = (games: Game[]) => (allGames = fresh(allGames, games));
  const showShelves = (arranged: Shelf[]) => (shelves = fresh(shelves, arranged));
  const showHidden = (games: Game[]) => (hiddenGames = fresh(hiddenGames, games));

  // The home row, and every game you own (for the Library, the scene and the
  // trophies). Both are read again whenever avalon comes back to the front:
  // games may have been installed or removed in Steam meanwhile, and the game
  // just played has new hours and achievements.
  const refresh = () =>
    Promise.all([
      run(async () => showLibrary(await api.library())),
      run(async () => {
        showAllGames(await api.allGames());
        ownedLoaded = true;
      }),
    ]).then(() => reads++);

  // The scene lights up as avalon wakes and goes out as it goes away.
  $effect(() => {
    stage.power = power;
  });
  // While a menu or the black at the end covers everything, the scene may rest.
  // It wakes only once a closing menu has faded away, or the scene starting up
  // again under the fade would make the menu linger; going away, it starts
  // going out at once.
  /** What of the feed the player is in. */
  let feedLevel = $state<FeedLevel>("closed");

  /** A menu of something chosen is open (a game's, a shelf's). */
  const optionsOpen = $derived(
    gameMenu !== null || pageMenu !== null || shelfMenu !== null || themeMenu !== null || boxMenu !== null || versionMenu !== null || screenMenu !== null || outputMenu || saverMenu || songPictureMenu || touchpadMenu || languageMenu || speaking !== null || backupMenu || picking !== null || renaming !== null || givingKey || wishSortMenu || browserMenu !== null || mediaMenu !== null,
  );
  const covering = $derived(!stage.journey && (menuOpen || optionsOpen || searching || dark));
  // Behind every screen but Home the scene steps back, so what is being set or
  // looked for reads clearly: out of focus behind games and pictures (the feed's too), gone
  // behind lists, where only the theme's colours stay. Going away, or with a
  // game starting, it is itself again.
  const LISTS: View[] = ["shelves", "settings", "mediaFolders", "mediaHidden", "padLight", "controllers", "pairing", "phone", "downloads"];
  const look = $derived.by(() => {
    if (goingAway || starting || stage.journey === "space") return "clear";
    // The user's songs are seen over the theme's colours alone.
    if (stage.journey === "music") return "plain";
    return view === "home" && feedLevel === "closed" ? "clear" : LISTS.includes(view) ? "plain" : "soft";
  });
  // It has settled once that long has passed since the look last changed, and,
  // out of focus, once the scene says it is there: gone through quickly, or with
  // a menu opened on its way, it gets there later.
  const SETTLE_MS = 250;
  let settled = $state(false);
  $effect(() => {
    stage.look = look;
    settled = false;
    const change = setTimeout(() => (settled = true), duration.soften + SETTLE_MS);
    return () => clearTimeout(change);
  });
  // The scene wakes only once a menu has gone altogether.
  let underMenu = $state(false);
  $effect(() => {
    if (covering || goingAway) {
      underMenu = covering;
      return;
    }
    const change = setTimeout(() => (underMenu = false), duration.element);
    return () => clearTimeout(change);
  });
  $effect(() => {
    stage.settled = settled && (look === "plain" || (look === "soft" && stage.softened));
  });
  $effect(() => {
    stage.covered = underMenu;
  });
  $effect(() => setMasterVolume(settings.volume));
  $effect(() => setVolumes(settings.sounds / DESIGNED_VOLUME, settings.ambient / DESIGNED_VOLUME));
  $effect(() => {
    stage.starting = starting?.id ?? null;
  });
  // avalon has stepped aside for a game or the store.
  let aside = $state(false);
  $effect(() => {
    stage.quiet = aside || starting !== null;
  });
  $effect(() => setAside(aside));
  // Nobody sees what is chosen: its light stands still.
  $effect(() => holdLamps(stage.away || stage.journey !== null));
  // What plays in the browser out of sight is silent for a game from its start.
  $effect(() => void hushWeb(starting !== null));
  $effect(() => {
    const { style } = document.documentElement;
    const theme = themeById(settings.theme);
    style.setProperty("--tile", tileFill(theme));
    style.setProperty("--lamp", theme.tile[0]);
  });
  // The controllers' light: the user's own, or of the game that is chosen, open
  // or starting, or else the theme's. Going by many games it waits for one to be stayed on. In
  // a game it stays as it was, unless the game has one of its own.
  const LAMP_SETTLE_MS = 300;
  /** Being mixed it is seen at once, but not told of every step of a bar that runs. */
  const LAMP_MIX_MS = 30;
  const lampGame = $derived(starting ?? stage.game ?? stage.card ?? (stage.page ? (gamesById.get(stage.page) ?? null) : null));
  $effect(() => {
    if (aside) return;
    const { padLight, fullPads: full, padRow: row, padRowStrength: strength, touchpad: awake } = settings;
    const touchpad = { avalon: awake.includes("avalon"), browser: awake.includes("browser"), films: awake.includes("films"), mouse: awake.includes("mouse") };
    const lights = ownLights();
    const own = padLight && settings.padOwn ? ownLamp(settings.padColour) : null;
    const [game, theme] = [lampGame, themeById(settings.theme)];
    let old = false;
    const settle = setTimeout(async () => {
      const lamp = !padLight ? null : own ? own : game ? await gameLamp(game) : themeLamp(theme);
      if (!old) dressPads({ light: lamp, own: lights, full, row, strength, touchpad });
    }, own ? LAMP_MIX_MS : LAMP_SETTLE_MS);
    return () => {
      old = true;
      clearTimeout(settle);
    };
  });
  // The cursor is drawn as its controller's was chosen (app.css).
  $effect(() => {
    const { style, dataset } = document.documentElement;
    const lead = cursors.lead;
    style.setProperty("--cursor", lead?.colour ?? "#ffffff");
    dataset.frame = lead?.frame ?? "line";
    document.documentElement.toggleAttribute("data-coloured", cursors.coloured);
  });
  // What a phone shows of all this, while phones are let in (phone.svelte.ts).
  /** The player a phone has: what is heard, or else the first there is. */
  const forPhone = $derived.by(() => {
    if (!phones.on) return null;
    const players = openPlayers();
    return players.find(({ playing }) => playing) ?? players[0] ?? null;
  });
  const phoneSong = $derived(forPhone && "song" in forPhone.what ? forPhone.what : null);
  const phoneFile = $derived(phoneSong?.song.file);
  let phoneTags = $state.raw<Tags | undefined>();
  $effect(() => {
    phoneTags = undefined;
    const source = untrack(() => phoneSong?.source);
    if (!phoneFile || !source) return;
    let current = true;
    tagsOf(phoneFile, source).then((tags) => current && (phoneTags = tags), () => {});
    return () => (current = false);
  });
  /** The pictures of the film last put on: its own window does not know them. */
  let filmPictures = $state.raw<string[]>([]);
  /** The last game started, or the one that runs behind avalon. */
  const gameForPhone = $derived(starting ?? (running && (gamesById.get(running.id) ?? allGames.find(({ merged }) => merged.includes(running!.id)))) ?? null);

  const PLACE_NAMES: Partial<Record<View, string>> = {
    library: say.places.library,
    browser: say.places.browser,
    media: say.places.media,
    wishlist: say.places.wishlist,
    trophies: say.places.trophies,
    downloads: say.places.downloads,
    shelves: say.places.shelves,
    hidden: say.places.hiddenGames,
  };

  const forPhones = $derived.by((): Omit<Shown, "writing"> => {
    if (!phones.on) return { playing: null };
    const focus = view === "home" ? homeFocus : view === "library" ? libraryFocus : view === "trophies" ? trophyFocus : view === "downloads" ? downloadsFocus : null;
    const chosen = pageGame ?? gamesById.get(focus ?? "");
    return {
      playing: forPhone && playingOf(forPhone, phoneTags, gamesById.get(phoneSong?.song.game ?? "")),
      title: chosen?.title ?? PLACE_NAMES[view] ?? (view === "home" ? (focus === "add" ? say.places.addGames : ((say.places as Record<string, string>)[focus ?? ""] ?? say.places.home)) : say.places.settings),
      line: chosen?.playtime ? hoursOf(chosen.playtime) : "",
      cover: chosen ? { pictures: imageSources(chosen.artwork.cover) } : null,
      art: chosen ? { pictures: backdropSources(chosen) } : null,
      game: gameForPhone && {
        ids: [gameForPhone.id, ...gameForPhone.merged],
        title: gameForPhone.title,
        art: { pictures: backdropSources(gameForPhone) },
        logo: { pictures: imageSources(gameForPhone.artwork.logo) },
      },
      film: { pictures: filmPictures },
      whose: Object.fromEntries(
        cursors.there.map(({ id, key }) => {
          const { name, colour } = cursorOf(id);
          return [key, { name, colour }];
        }),
      ),
      language,
    };
  });

  function askedByPhone(asked: Ask) {
    if (power !== "on") return;
    if (askPlayer(forPhone, asked)) return;
    if (starting || speaking) return;
    if (asked.ask === "home") travel("home");
    else if (asked.ask === "search" && !searching) travel("search");
  }

  /** What covers the whole screen when nothing is touched; the space is there anyway. */
  const saverPage = $derived(broughtSaver(stage.journey)?.page);
  const Saver = $derived(stage.journey && SAVER[stage.journey as OwnSaver]);
  // Not while something is being waited for: a controller, an answer, a game.
  const mayRest = $derived(power === "on" && stage.front && !stage.away && !starting && view !== "pairing" && view !== "phone" && screenMenu !== "keep");
  $effect(() => {
    if (mayRest) return watchQuiet();
  });
  $effect(watchSongPicture);
  $effect(() => {
    if (mayRest && !running && !playing) return watchIntros();
  });
  let hidden = $state(document.hidden);
  $effect(() => {
    stage.away = aside || hidden;
  });
  // The ambient plays wherever no other music does, among the games too. With
  // another window in front it waits: coming back, a game's music carries on
  // at once, with no burst of the ambient before it.
  $effect(() =>
    setAmbient(
      settings.ambient > 0 &&
        power === "on" &&
        stage.front &&
        launchingId === null &&
        !stage.quiet &&
        !playing &&
        !heard(media.now) &&
        !web.now?.playing,
    ),
  );

  onMount(() => {
    refresh().then(() => (loaded = true));
    run(async () => {
      try {
        profile = await api.profile();
      } finally {
        profileRead = true;
      }
    });
    // Loaded ahead, so the Library and Hidden games open without waiting.
    run(async () => showShelves(await api.shelves()));
    run(async () => (gameBoxes = await api.gameBoxes()));
    run(async () => showHidden(await api.hiddenGames()));
    const onFocus = () => {
      stage.front = true;
      refresh();
      readRunning();
      lookNowAndThen();
    };
    readRunning();
    lookNowAndThen();
    const onBlur = () => (stage.front = false);
    window.addEventListener("focus", onFocus);
    window.addEventListener("blur", onBlur);
    const onVisible = () => (hidden = document.hidden);
    document.addEventListener("visibilitychange", onVisible);
    const stopInput = startInput();
    const stopLamps = startLamps();
    const stopWeb = watchWeb();
    const stopSongs = watchSongs();
    const stopGameMusic = watchGameMusic();
    const stopSharing = shareMusic();
    const stopPhones = sharePhone(() => forPhones, askedByPhone);
    const stopMenu = onMenu(() => {
      if (power !== "on" || optionsOpen || starting) return;
      searching = viewMenu = false;
      cue(menuOpen ? "menuClose" : "menuOpen");
      if (!menuOpen) [asking, menuStart] = [null, "exit"];
      menuOpen = !menuOpen;
    });
    // View opens its menu wherever you are, over whatever is open, and closes it.
    const stopMedia = onMedia(() => {
      if (power !== "on" || starting || screenMenu === "keep") return;
      menuOpen = false;
      cue(viewMenu ? "menuClose" : "menuOpen");
      viewMenu = !viewMenu;
    });
    // The same menu over a page or a film leads here.
    const stopErrands = onErrand((errand) => ("to" in errand ? travel(errand.to) : "visit" in errand ? visit(errand.visit) : powerOff(errand.next)));
    // F on a keyboard; with a controller the search is in the View menu.
    const stopSearch = onSearch(() => {
      if (power !== "on" || starting || menuOpen || viewMenu || optionsOpen || searching) return;
      openSearch();
    });
    /** Y paused what plays in the browser: Y again is for that, unless a song of the user's was begun. */
    let webStilled = false;
    // Y keeps the music playing wherever you go; pressed again it pauses, and
    // again it carries on.
    const stopContinue = onContinue(() => {
      const now = media.now;
      // What stands pinned on Home says what this does to it.
      const there = corner?.player();
      // What plays in the browser is what is heard, whatever else waits.
      const goesOn = webStilled && !(media.own && heard(now));
      if (power === "on" && !starting && web.now && (there ? there.id === "web" : web.now.playing || !now || goesOn)) {
        webStilled = web.now.playing;
        cue(webStilled ? "toggleOff" : "toggleOn");
        return void toggleWeb();
      }
      if (there?.id === "music") {
        webStilled = false;
        cue(there.playing ? "toggleOff" : "toggleOn");
        return there.toggle();
      }
      if (power !== "on" || starting || !now) return cue("bump");
      if (!now.pinned) {
        cue("toggleOn");
        command({ action: "continue" });
      } else {
        cue(heard(now) ? "toggleOff" : "toggleOn");
        command({ action: heard(now) ? "pause" : "resume" });
      }
    });
    // Closing the window (X, Alt+F4) goes through the same goodbye as the menu;
    // a second close while it plays closes at once.
    const closing = getCurrentWindow().onCloseRequested((event) => {
      event.preventDefault();
      if (goingAway) api.exitApp();
      else powerOff("exit");
    });
    let stopAddons = () => {};
    if (__ADDONS__)
      import("./addons/host.svelte").then((host) => {
        stopAddons = host.startAddons();
      });
    // The game has come up in front: avalon is behind it, home again, for
    // when the game closes and avalon comes back.
    const gameEvents = [
      listen<boolean>("aside", ({ payload }) => (aside = payload)),
      listen("game-running", () => {
        starting = null;
        playing = true;
        readRunning();
      }),
      // Its launcher has closed and the game itself is coming.
      listen<string>("game-starting", () => {
        playing = false;
        starting = lastStarted;
      }),
      listen("game-closed", () => {
        starting = null;
        playing = false;
        running = null;
        feedIsOld();
      }),
    ];
    return () => {
      gameEvents.forEach((stop) => stop.then((unlisten) => unlisten()));
      closing.then((stop) => stop());
      stopAddons();
      stopMenu();
      stopMedia();
      stopErrands();
      stopContinue();
      stopSearch();
      window.removeEventListener("focus", onFocus);
      window.removeEventListener("blur", onBlur);
      document.removeEventListener("visibilitychange", onVisible);
      stopInput();
      stopLamps();
      stopSongs();
      stopGameMusic();
      stopSharing();
      stopPhones();
      stopWeb();
    };
  });

  // Screens open and close with their own soft sound, never the bells of A and B.
  function go(next: View) {
    cue(next === "home" ? "leave" : "enter");
    view = next;
  }

  // Screens open at once with what is already loaded; fresh data from disk
  // follows a moment later, so a press is answered immediately.
  function openLibrary(addTo: string | null = null) {
    cue("enter");
    adding = addTo;
    libraryFocus = null;
    view = "library";
    run(async () => {
      const [games, arranged] = await Promise.all([api.allGames(), api.shelves()]);
      showAllGames(games);
      showShelves(arranged);
    });
  }

  /** The section of the games on no shelf. */
  const OTHER = "other";
  // The Library: the shown shelves, then every other game A to Z in one run.
  const librarySections = $derived.by((): GridSection[] => {
    const shown = shelves.filter((shelf) => !shelf.hidden);
    const onShelf = new Set(shown.flatMap((shelf) => shelf.games));
    return [
      ...shown.map((shelf) => ({
        key: shelf.id,
        heading: shelf.name,
        style: "shelf" as const,
        movable: true,
        pinned: shelf.pinned,
        boxOf: settings.libraryBoxes ? boxIn(shelf.theme) : undefined,
        games: shelf.games.flatMap((id) => gamesById.get(id) ?? []),
      })),
      {
        key: OTHER,
        heading: shown.length > 0 ? say.library.otherGames : say.library.allGames,
        style: "shelf" as const,
        boxOf: settings.libraryBoxes ? boxIn(null) : undefined,
        games: allGames.filter((game) => !onShelf.has(game.id)),
      },
    ];
  });

  // A shelf's games in another order, moved in the Library or on Home: the same shelf in both.
  function moveOnShelf(id: string, games: Game[]) {
    const ids = games.map((game) => game.id);
    shelves = shelves.map((shelf) => (shelf.id === id ? { ...shelf, games: ids } : shelf));
    run(async () => showShelves(await api.reorderShelf(id, ids)));
  }

  function toggleShelf(shelf: Shelf) {
    shelves = shelves.map((other) => (other.id === shelf.id ? { ...other, hidden: !shelf.hidden } : other));
    run(async () => showShelves(await api.setShelfHidden(shelf.id, !shelf.hidden)));
  }

  function pinShelf(shelf: Shelf) {
    cue(shelf.pinned ? "remove" : "add");
    shelfMenu = null;
    shelves = shelves.map((other) => (other.id === shelf.id ? { ...other, pinned: !shelf.pinned } : other));
    run(async () => showShelves(await api.setShelfPinned(shelf.id, !shelf.pinned)));
  }

  // Shelves > options > Move: the menu closes and the editor picks the shelf up.
  function moveShelf(shelf: Shelf) {
    cue("menuClose");
    shelfMenu = null;
    shelfEditor?.move(shelf.id);
  }

  const shelfOptions = (shelf: Shelf): MenuOption[] => [
    { label: say.common.move, icon: ICONS.moveShelf, run: () => moveShelf(shelf) },
    shelf.pinned
      ? { label: say.shelves.unpin, icon: ICONS.offHome, run: () => pinShelf(shelf) }
      : { label: say.shelves.pin, icon: ICONS.pin, run: () => pinShelf(shelf) },
    themeOption(shelf),
  ];

  /** How the shelf looks (on Home, and in the Library if the user likes): opens its choice of themes. */
  const themeOption = (shelf: Shelf): MenuOption => ({
    label: say.shelves.theme,
    icon: ICONS.theme,
    run: () => {
      shelfMenu = null;
      gameMenu = null;
      themeMenu = shelf;
    },
  });

  /** Plain covers, then every theme; the worn one is ticked. */
  const themeChoices = (shelf: Shelf): { id: string | null; name: string; worn: boolean }[] => {
    const worn = shelfTheme(shelf.theme)?.id ?? null;
    return [{ id: null, name: say.shelves.covers }, ...shelfThemes()].map(({ id, name }) => ({ id, name, worn: id === worn }));
  };

  const themeOptions = (shelf: Shelf): MenuOption[] =>
    themeChoices(shelf).map(({ id, name, worn }) => ({
      label: name,
      icon: worn ? ICONS.verify : id === null ? ICONS.cover : ICONS.theme,
      run: () => wearTheme(shelf, id),
    }));

  function wearTheme(shelf: Shelf, theme: string | null) {
    cue("add");
    themeMenu = null;
    shelves = shelves.map((other) => (other.id === shelf.id ? { ...other, theme } : other));
    run(async () => showShelves(await api.setShelfTheme(shelf.id, theme)));
  }

  /** The chosen game is on a shelf that boxes show on: on Home, or in the Library if the user likes (or it is on Home too). */
  const boxShows = (game: Game) =>
    (gameMenuSection === OTHER || shelves.some(({ id }) => id === gameMenuSection)) &&
    (view === "home" || settings.libraryBoxes || shelves.some(({ pinned, games }) => pinned && games.includes(game.id)));

  /** What this one game stands in. */
  const boxOption = (game: Game): MenuOption => ({
    label: say.shelves.box,
    icon: ICONS.box,
    run: () => {
      gameMenu = null;
      boxMenu = game;
    },
  });

  /** As its shelf (a plain cover, for a game on none), then every box; the one it has is ticked. */
  const boxChoices = (game: Game): { id: string | null; name: string; worn: boolean }[] => {
    const worn = boxThemes().find(({ id }) => id === gameBoxes[game.id])?.id ?? null;
    const none = gameMenuSection === OTHER ? say.shelves.cover : say.shelves.asShelf;
    return [{ id: null, name: none }, ...boxThemes()].map(({ id, name }) => ({ id, name, worn: id === worn }));
  };

  const boxOptions = (game: Game): MenuOption[] =>
    boxChoices(game).map(({ id, name, worn }) => ({
      label: name,
      icon: worn ? ICONS.verify : id === null ? ICONS.cover : ICONS.box,
      run: () => wearBox(game, id),
    }));

  function wearBox(game: Game, theme: string | null) {
    cue("add");
    boxMenu = null;
    const { [game.id]: _, ...others } = gameBoxes;
    gameBoxes = theme === null ? others : { ...others, [game.id]: theme };
    run(async () => (gameBoxes = await api.setGameBox(game.id, theme)));
  }

  function reorderShelves(order: Shelf[]) {
    shelves = order;
    run(async () => (shelves = await api.reorderShelves(order.map((shelf) => shelf.id))));
  }


  function openHidden() {
    cue("enter");
    view = "hidden";
    run(async () => showHidden(await api.hiddenGames()));
  }

  // Options > Edit shelves (Library): the shelves, to show, hide and order.
  function editShelves() {
    gameMenu = null;
    go("shelves");
  }

  // Hidden games leave every list at once; the saved state follows.
  function hide(game: Game) {
    cue("remove");
    gameMenu = null;
    allGames = allGames.filter((other) => other.id !== game.id);
    library = library.filter((other) => other.id !== game.id);
    run(async () => {
      showLibrary(await api.hideGame(game.id));
      showShelves(await api.shelves());
    });
  }

  function unhide(game: Game) {
    cue("add");
    hiddenGames = hiddenGames.filter((other) => other.id !== game.id);
    run(async () => {
      showHidden(await api.unhideGame(game.id));
      await refresh();
    });
  }

  function removeFromHome(game: Game) {
    cue("remove");
    gameMenu = null;
    library = library.filter((other) => other.id !== game.id);
    run(async () => showLibrary(await api.removeGame(game.id)));
  }

  // Library > Options > Add to home: the game joins the end of the home row.
  function addToHome(game: Game) {
    cue("add");
    gameMenu = null;
    library = [...library, game];
    run(async () => showLibrary(await api.addGame(game.id)));
  }

  // Add mode: A toggles the game on the home row, shown at once so the mark
  // answers the press; the saved row follows.
  function toggleHome(game: Game) {
    const removing = libraryIds.has(game.id);
    cue(removing ? "remove" : "add");
    library = removing ? library.filter((other) => other.id !== game.id) : [...library, game];
    run(async () => showLibrary(await (removing ? api.removeGame : api.addGame)(game.id)));
  }

  // The same for a shelf; in avalon only, its collection in Steam stays as it is.
  function toggleOnShelf(shelf: Shelf, game: Game) {
    const on = !shelf.games.includes(game.id);
    cue(on ? "add" : "remove");
    const games = on ? [...shelf.games, game.id] : shelf.games.filter((id) => id !== game.id);
    shelves = shelves.map((other) => (other.id === shelf.id ? { ...other, games } : other));
    run(async () => showShelves(await api.putOnShelf(shelf.id, game.id, on)));
  }

  function reorder(games: Game[]) {
    library = games; // shown at once; the saved order follows
    run(async () => (library = await api.reorderLibrary(games.map((game) => game.id))));
  }

  // A game's page opens over the view it was chosen in (the home row, the
  // Library), which steps back while it is open; B brings it back. The
  // bumpers go along the row it was chosen in, and the view beneath follows,
  // so closing lands on the game last looked at.
  interface Page {
    game: Game;
    /** The row it was chosen in. */
    row: GameId[];
    /** The Library's section it was chosen in (a shelf's id); null on Home. */
    section: string | null;
    /** What the games of that row stand in; undefined: plain covers. */
    boxOf?: (game: Game) => Case | null;
    /** The game can be moved along that row. */
    movable: boolean;
    /** It was chosen in the feed, not in a row; `left`: to see the achievements left in it. */
    feed: { left: boolean } | null;
    closing: boolean;
  }
  let page = $state<Page | null>(null);
  /** What plays, top left. */
  let corner = $state<ReturnType<typeof MiniPlayer>>();
  /** How many times the games have been read: what an open page knows of its game is read again with them. */
  let reads = $state(0);
  let pageLevel = $state<PageLevel>("page");
  /** Nothing else is where what plays is shown, top left. */
  const cornerFree = $derived(pageLevel === "page" && feedLevel !== "glass" && feedLevel !== "pictures" && !stage.exploring && power === "on" && !starting && !viewMenu && !searching);
  /** The manual of the page's game, if it has one. */
  let pageManual = $state<Manual | null>(null);
  /** The page's game as it is now (played, installed, given other art since it opened). */
  const pageGame = $derived(page && (gamesById.get(page.game.id) ?? page.game));
  // Something to do once the page has closed and its cover is back in the row.
  let afterPage: (() => void) | null = null;

  function openPage(game: Game, row: Game[], section: string | null, movable: boolean, boxOf?: Page["boxOf"]) {
    if (page || starting) return cue("bump");
    cue("enter");
    pageLevel = "page";
    page = { game, row: row.map((other) => other.id), section, boxOf, movable, feed: null, closing: false };
  }

  /** A game's page from the feed: on its achievements, if what is `left` of them is the news. */
  function openFeedGame(game: Game, left: boolean) {
    if (page || starting) return cue("bump");
    cue("enter");
    pageLevel = left ? "more" : "page";
    page = { game, row: [game.id], section: null, movable: false, feed: { left }, closing: false };
  }

  /** From the feed: where a series goes on, or the page of one not begun. */
  function openFeedSeries({ series, episode, seen }: SeriesCard) {
    if (page || starting) return cue("bump");
    if (!seen) {
      openOn("series", series.id);
      feedLevel = "closed";
      return go("media");
    }
    cue("launch");
    watching = true;
    show(seriesProgramme(series, episode.path));
  }
  /** An episode was put on from Home: how far it was watched is new once it is over. */
  let watching = false;
  let wasAway = false;
  $effect(() => {
    if (wasAway && !stage.away && watching) {
      watching = false;
      untrack(() => (readSeries(), readPinned()));
    }
    wasAway = stage.away;
  });

  /** What was chosen on the screen of downloads. */
  let downloadsFocus = $state<string | null>(null);

  /** A game's page from a screen without covers: from its trophy (on its achievements), or from the downloads. */
  function openFrom(screen: "trophies" | "downloads", game: Game) {
    openFeedGame(game, false);
    if (!page) return;
    page.section = screen;
    if (screen === "trophies") pageLevel = "more";
  }

  /** What Steam does with a game that is downloading, or here. */
  function openStorageMenu(game: Game, downloading: boolean) {
    const asked = (action: Manage) => () => run(() => api.manageGame(game.id, action));
    openMediaMenu(
      game.title,
      downloading
        ? [{ label: say.downloads.inSteam, icon: ICONS.update, run: asked("downloads") }]
        : [
            { label: say.game.uninstall, icon: ICONS.uninstall, run: asked("uninstall") },
            { label: say.game.verify, icon: ICONS.verify, run: asked("verify") },
            { label: say.game.properties, icon: ICONS.properties, run: asked("properties") },
          ],
    );
  }

  function openTrophyMenu(game: Game, hidden: boolean) {
    openMediaMenu(game.title, [
      { label: say.trophies.openGame, icon: ICONS.cover, run: () => openFrom("trophies", game) },
      {
        label: hidden ? say.trophies.show : say.trophies.hide,
        icon: hidden ? ICONS.show : ICONS.hide,
        run: () => {
          cue(hidden ? "add" : "remove");
          trophies.hide(game.id, !hidden);
        },
      },
    ]);
  }

  function closePage(then: (() => void) | null = null) {
    if (!page || page.closing) return;
    afterPage = then;
    pageLevel = "page";
    page.closing = true;
  }

  function pageClosed() {
    page = null;
    afterPage?.();
    afterPage = null;
  }

  /** LB / RB on the page: the game before or after it in its row; false at the end. */
  function stepPage(by: 1 | -1): boolean {
    if (!page) return false;
    const id = page.row[page.row.indexOf(page.game.id) + by];
    const next = id && gamesById.get(id);
    if (!next) return false;
    page.game = next;
    if (page.section === null) homeFocus = id;
    else libraryFocus = `${page.section}/${id}`;
    return true;
  }

  function openPageMenu() {
    cue("menuOpen");
    quitting = false;
    pageMenu = "main";
  }

  function closePageMenu() {
    cue("menuClose");
    pageMenu = pageMenu === "main" ? null : "main";
  }

  const pageOptions = (game: Game): MenuOption[] => [
    ...(runs(game)
      ? [{ label: quitting ? say.common.sure : say.game.quit, icon: ICONS.quit, run: quitGame }]
      : []),
    ...versionOption(game),
    { label: say.game.artwork, icon: ICONS.artwork, run: () => (pageMenu = "artwork") },
    { label: say.game.rename, icon: ICONS.rename, run: () => startRename(game) },
    pageManual
      ? { label: say.common.manual, icon: ICONS.manual, run: () => (pageMenu = "manual") }
      : { label: say.game.addManual, icon: ICONS.manual, run: () => chooseManual(game) },
    ...(page?.movable ? [{ label: say.common.move, icon: ICONS.move, run: () => leavePage(() => startMove(game)) }] : []),
    { label: say.game.hide, icon: ICONS.hide, run: () => leavePage(() => hide(game)) },
    ...(game.id.startsWith("steam:")
      ? [
          { label: say.game.properties, icon: ICONS.properties, run: () => manage(game, "properties") },
          ...(played(game).installed
            ? [
                { label: say.game.verify, icon: ICONS.verify, run: () => manage(game, "verify") },
                { label: say.game.uninstall, icon: ICONS.uninstall, run: () => manage(game, "uninstall") },
              ]
            : []),
        ]
      : []),
  ];

  const artworkOptions = (game: Game): MenuOption[] => [
    { label: say.game.cover, icon: ICONS.cover, run: () => changeArtwork(game, "cover") },
    { label: say.game.background, icon: ICONS.artwork, run: () => changeArtwork(game, "hero") },
    { label: say.game.logo, icon: ICONS.logo, run: () => changeArtwork(game, "logo") },
    ...(game.artwork.custom ? [{ label: say.game.steamsOwn, icon: ICONS.reset, run: () => resetArtwork(game) }] : []),
  ];

  const manualOptions = (game: Game): MenuOption[] => [
    { label: say.game.read, icon: ICONS.manual, run: readManual },
    { label: say.game.chooseOwn, icon: ICONS.choose, run: () => chooseManual(game) },
    ...(pageManual?.own ? [{ label: say.game.removeOwn, icon: ICONS.remove, run: () => removeManual(game) }] : []),
  ];

  function readManual() {
    pageMenu = null;
    pageLevel = "manual";
  }

  // A PDF or pictures from this computer; what was picked opens right away.
  function chooseManual(game: Game) {
    pageMenu = null;
    run(async () => {
      if (!(await api.manualChoose(game.id))) return;
      await refresh();
      if (page?.game.id === game.id && !page.closing) pageLevel = "manual";
    });
  }

  function removeManual(game: Game) {
    cue("remove");
    pageMenu = null;
    run(async () => {
      await api.manualRemove([game.id, ...game.merged]);
      await refresh();
    });
  }

  /** The page goes first: what is done to the game is then seen in its row. */
  function leavePage(then: () => void) {
    cue("menuClose");
    pageMenu = null;
    closePage(then);
  }

  function changeArtwork(game: Game, kind: ArtworkKind) {
    cue("enter");
    pageMenu = null;
    picking = { game, kind };
  }

  /** The game has other art: it is seen on its page at once. */
  async function artworkChanged() {
    await refresh();
    cue("add");
    picking = null;
  }

  /** Another picture, from a file of the user's. */
  function chooseArtwork({ game, kind }: { game: Game; kind: ArtworkKind }) {
    run(async () => {
      if (await api.artworkChoose(game.id, kind)) await artworkChanged();
    });
  }

  function resetArtwork(game: Game) {
    cue("remove");
    pageMenu = null;
    run(async () => {
      await api.artworkReset(game.id);
      await refresh();
    });
  }

  function startRename(game: Game) {
    cue("enter");
    pageMenu = null;
    renaming = game;
  }

  /** Another name goes everywhere at once: its place A to Z is another one too. */
  function rename(game: Game, name: string) {
    renaming = null;
    if (name === game.title || (!name && game.ownTitle === null)) return cue("menuClose");
    cue("add");
    run(async () => {
      await api.renameGame(game.id, name);
      await refresh();
      showShelves(await api.shelves());
    });
  }

  function manage(game: Game, action: Manage) {
    pageMenu = null;
    run(() => api.manageGame(played(game).id, action));
  }

  function quitGame() {
    if (!quitting) {
      cue("bump");
      quitting = true;
      return;
    }
    cue("remove");
    pageMenu = null;
    run(() => api.quitGame());
  }

  /** The game runs behind avalon (or one merged into it does: the same game). */
  function runs(game: Game): boolean {
    return running !== null && (running.id === game.id || game.merged.includes(running.id));
  }

  function readRunning() {
    run(async () => (running = await api.playing()));
  }

  /** Where the page's game is in the view beneath it: its chosen cover. */
  function pageOrigin(): DOMRect | null {
    if (!page) return null;
    const tile = document.querySelector(`.views .tile.focused[data-game="${CSS.escape(page.game.id)}"]`);
    return tile?.getBoundingClientRect() ?? null;
  }

  // Steam takes a few seconds to open its install dialog; the cover pulses meanwhile.
  const INSTALL_FEEDBACK_MS = 6000;

  // An installed game starts the console way: the home screen goes, the scene
  // shows with "Starting game", and avalon stays in front of everything (Steam's
  // own windows too) until the game comes up. An uninstalled one opens Steam's
  // install dialog.
  function launch(game: Game) {
    if (launchingId || starting) return cue("bump");
    cue("launch");
    if (runs(game)) {
      run(() => api.resumeGame());
      return;
    }
    const version = played(game);
    if (!version.installed) {
      launchingId = game.id;
      setTimeout(() => (launchingId = null), INSTALL_FEEDBACK_MS);
      run(() => api.launchGame(version.id));
      return;
    }
    starting = lastStarted = game;
    run(async () => {
      try {
        await api.startGame(version.id);
      } catch (cause) {
        starting = null;
        throw cause;
      }
    });
  }

  // B while starting: stop waiting and come back; if the game starts after all, avalon still steps aside.
  function stopWaiting() {
    cue("leave");
    starting = null;
    run(() => api.stopWaiting());
  }

  // Line icons on a 24 grid.
  const ICONS = {
    restart: RESTART,
    update: "M12 3v11M7.5 10l4.5 4.5 4.5-4.5M4 20h16",
    merge: "M6 3v6l6 6v6M18 3v6l-6 6",
    unmerge: "M12 3v6l-6 6v6M12 9l6 6v6",
    play: "M7 4.5l11.5 7.5L7 19.5z",
    // A cover between its neighbours, on its way to either side; a shelf, up or down.
    move: "M8 4h8v16H8zM4.5 8.5L1 12l3.5 3.5M19.5 8.5L23 12l-3.5 3.5",
    moveShelf: "M4 8h16v8H4zM8.5 4.5L12 1l3.5 3.5M8.5 19.5L12 23l3.5-3.5",
    hide: HIDE,
    show: SHOW,
    remove: "M5 12h14",
    shelves: "M3 5h18M3 12h18M3 19h18M7 3v4M14 10v4M10 17v4",
    // The house of the Home tile.
    pin: "M2 11.5L12 3l10 8.5M5.5 8.5v12h13v-12",
    // That house with a plus or a minus in it: onto Home, off it.
    toHome: TO_HOME,
    offHome: OFF_HOME,
    quit: "M5 5l14 14M19 5L5 19",
    // A picture: a hill and the sun.
    artwork: "M3 5h18v14H3zM3 16l5.5-5.5L16 18M14 15l3-3 4 4M15.5 8.5h.01",
    cover: "M6 3h12v18H6zM6 15l4-4 8 8",
    // An open booklet.
    manual: "M12 6.5L4 4.5v13l8 2 8-2v-13zM12 6.5v13",
    choose: "M3 5.5h6l2 2.5h10v11H3z",
    logo: "M4 6h16M12 6v13",
    // A pencil.
    rename: "M4 20l1.2-4.8L16.5 3.9l3.6 3.6L8.8 18.8zM14 6.4l3.6 3.6",
    reset: "M4 5v5h5M4.5 10a8 8 0 1 1-.5 4",
    // A box seen from its corner; one alone, face on, by its spine.
    box: "M5 3h14v18H5zM8.5 3v18M12 7h3.5",
    theme: "M4 6l6-2.5v17L4 18zM10 3.5h10v17H10",
    properties: "M4 7h9M17 7h3M15 4.5v5M4 17h3M11 17h9M9 14.5v5",
    verify: "M4 12.5l5 5L20 6.5",
    // Its rune.
    // A TV on its two feet.
    screen: "M3 5h18v12H3zM7.5 17L6 20M16.5 17l1.5 3",
    // A speech bubble with an A in it.
    language: "M3.5 4h17v12.5H11L6.5 20.5v-4h-3zM9 13l3-7 3 7M10 10.8h4",
    // A loudspeaker.
    // The moon.
    saver: "M19.5 14.5A8.5 8.5 0 1 1 10 4a7 7 0 0 0 9.5 10.5z",
    // A touchpad, with its two buttons.
    touchpad: "M3 5h18v14H3zM3 15h18M12 15v4",
    songPicture: "M3 9.5c3-5 6-5 9 0s6 5 9 0M3 15.5c3-5 6-5 9 0s6 5 9 0",
    output: "M4 9.5h4L13 5v14l-5-4.5H4zM16.5 9a4 4 0 0 1 0 6M19 6.5a7.5 7.5 0 0 1 0 11",
    // The orders of the wishlist: a percent sign, prices going up and down, a calendar, letters, a list.
    discount: "M18.5 5.5l-13 13M7.5 5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M16.5 14a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5",
    cheapest: "M4 19v-4M10 19v-8M16 19V7M21 19V4",
    dearest: "M4 19V4M9 19V7M15 19v-8M21 19v-4",
    newest: "M4 6h16v14H4zM4 10.5h16M8 3.5V6M16 3.5V6",
    name: "M3 18l4.5-12L12 18M4.5 14h6M14.5 6H21l-6.5 12H21",
    own: "M8 6h13M8 12h13M8 18h13M3.5 6h.01M3.5 12h.01M3.5 18h.01",
    uninstall: "M4 6.5h16M9 6.5V4h6v2.5M6.5 6.5V20h11V6.5M10 10v6.5M14 10v6.5",
  };

  // In the same order as in the View menu; the cursor starts on Exit avalon.
  const systemOptions = $derived<MenuOption[]>([
    ...(updates.found
      ? [
          {
            label: say.power.updateTo(updates.found),
            icon: ICONS.update,
            run: () => {
              menuOpen = false;
              openOnUpdate();
              // Already there, it has to be opened anew to stand on it.
              settingsTurn += 1;
              travel("settings");
            },
          },
        ]
      : []),
    ...(["sleep", "restart", "exit", "shutdown"] as const).map((away) => ({
      label: say.power[away],
      icon: AWAY_ICONS[away],
      run: () => {
        cue("menuOpen");
        asking = menuStart = away;
      },
    })),
  ]);

  /** Not sure: back to the same menu, on what was chosen. */
  function stay() {
    cue("menuClose");
    asking = null;
  }

  function openGameMenu(game: Game, movable = false, onShelf = false, section: string | null = null) {
    cue("menuOpen");
    gameMenuMovable = movable;
    gameMenuOnShelf = onShelf;
    gameMenuSection = section;
    gameMenu = game;
  }

  // Options > Move: the menu closes and the view picks the game up.
  function startMove(game: Game) {
    cue("menuClose");
    gameMenu = null;
    if (view === "home") homeView?.move(game.id);
    else gridView?.move();
  }

  // On the home row a game can be moved or taken off the row; in the Library
  // put on the home row or taken off it, moved (on a shelf) and hidden everywhere.
  const gameOptions = (game: Game): MenuOption[] => [
    ...(view === "home" && !gameMenuOnShelf
      ? [
          { label: say.common.move, icon: ICONS.move, run: () => startMove(game) },
          { label: say.shelves.removeFrom(), icon: ICONS.offHome, run: () => removeFromHome(game) },
        ]
      : [
          ...(gameMenuMovable ? [{ label: say.common.move, icon: ICONS.move, run: () => startMove(game) }] : []),
          libraryIds.has(game.id)
            ? { label: say.shelves.removeFrom(), icon: ICONS.offHome, run: () => removeFromHome(game) }
            : { label: say.shelves.addTo(), icon: ICONS.toHome, run: () => addToHome(game) },
          { label: say.game.hide, icon: ICONS.hide, run: () => hide(game) },
        ]),
    ...versionOption(game),
    ...(boxShows(game) ? [boxOption(game)] : []),
    ...shelfOptionsFor(gameMenuSection),
    ...(view === "library" ? [{ label: say.shelves.edit, icon: ICONS.shelves, run: editShelves }] : []),
    { label: say.game.merge, icon: ICONS.merge, run: () => startMerge(game) },
    ...(game.merged.length > 0 ? [{ label: say.game.unmerge, icon: ICONS.unmerge, run: () => unmerge(game) }] : []),
  ];

  /** On a game of a shelf: pin that shelf to Home (or unpin it) right away, in the Library; its theme, where it shows. */
  function shelfOptionsFor(id: string | null): MenuOption[] {
    const shelf = shelves.find((shelf) => shelf.id === id);
    if (!shelf) return [];
    const theme = shelf.pinned || settings.libraryBoxes ? [themeOption(shelf)] : [];
    if (view !== "library") return theme;
    return [
      ...theme,
      {
        label: shelf.pinned ? say.shelves.unpinThis : say.shelves.pinThis,
        icon: shelf.pinned ? ICONS.offHome : ICONS.pin,
        run: () => {
          gameMenu = null;
          pinShelf(shelf);
        },
      },
    ];
  }

  /** On a game others are merged into: which of them Play and Install are about. */
  const versionOption = (game: Game): MenuOption[] =>
    game.versions.length > 1
      ? [
          {
            label: say.game.version,
            icon: ICONS.play,
            run: () => {
              gameMenu = null;
              pageMenu = null;
              versionMenu = game;
            },
          },
        ]
      : [];

  /** Its versions by name, the one played ticked. */
  const versionOptions = (game: Game): MenuOption[] =>
    game.versions.map((version) => ({
      label: version.title,
      icon: version.id === played(game).id ? ICONS.verify : ICONS.play,
      run: () => playVersion(game, version.id),
    }));

  function playVersion(game: Game, version: GameId) {
    cue("add");
    versionMenu = null;
    run(async () => {
      showLibrary(await api.setPlayedVersion(game.id, version));
      showAllGames(await api.allGames());
    });
  }

  // Merge stats: the same game owned twice (an original and its remaster). The
  // chosen game's hours are added to this one's and the further progress is
  // kept; this game keeps its own name and everything else.
  async function startMerge(game: Game) {
    cue("enter");
    gameMenu = null;
    mergeFrom = view;
    mergeInto = game;
    await run(async () => {
      showAllGames(await api.allGames());
      view = "merge";
    });
  }

  function merge(other: Game) {
    const main = mergeInto;
    if (!main) return;
    cue("add");
    run(async () => {
      showLibrary(await api.mergeStats(main.id, other.id));
      showAllGames(await api.allGames());
      // Two games are one now: which of them is meant by Play is asked at once.
      const merged = gamesById.get(main.id);
      if (merged && merged.versions.length > 1) versionMenu = merged;
      renewFeed();
    });
    endMerge();
  }

  function endMerge() {
    view = mergeFrom;
    mergeInto = null;
  }

  function unmerge(game: Game) {
    cue("remove");
    gameMenu = null;
    run(async () => {
      showLibrary(await api.unmergeStats(game.id));
      showAllGames(await api.allGames());
      renewFeed();
    });
  }

  // Which screen avalon is on (Settings > Display > Screen).
  const KEEP_SECONDS = 15;

  async function chooseScreen() {
    await run(readScreens);
    cue("menuOpen");
    screenMenu = "choose";
  }

  async function openOutputs() {
    await run(readSound);
    cue("menuOpen");
    outputMenu = true;
  }

  const outputOptions = (): MenuOption[] =>
    sound.outputs.map(({ id, name }) => ({
      label: name,
      icon: id === sound.chosen ? ICONS.verify : ICONS.output,
      run: () => {
        outputMenu = false;
        // Heard from the new one, once it is in use.
        run(() => chooseOutput(id)).then(() => cue("add"));
      },
    }));

  /** Each by the name it calls itself. */
  const languageOptions = (): MenuOption[] =>
    (Object.keys(LANGUAGES) as Language[]).map((one) => ({
      label: LANGUAGES[one],
      icon: one === language ? ICONS.verify : ICONS.language,
      run: () => {
        languageMenu = false;
        if (one === language) return cue("menuClose");
        cue("add");
        speaking = one;
      },
    }));

  /** Chosen, it shows itself at once, until something is touched. */
  const saverOptions = (): MenuOption[] =>
    savers().map((one) => ({
      label: saverName(one),
      icon: one === saverThere(settings.saver) ? ICONS.verify : ICONS.saver,
      run: () => {
        saverMenu = false;
        setSetting("saver", one);
        cue("add");
        rest(saverThere(one));
      },
    }));

  /** Chosen while the user's songs play, it shows itself at once too. */
  const songPictureOptions = (): MenuOption[] =>
    SONG_PICTURES.map((one) => ({
      label: say.settings.songPicture.names[one],
      icon: one === settings.songPicture ? ICONS.verify : ICONS.songPicture,
      run: () => {
        songPictureMenu = false;
        setSetting("songPicture", one);
        cue("add");
        if (songsShow() || (settings.saver === "music" && one !== "none")) rest("music");
      },
    }));

  /** Where the touchpads need no press: any of them, so it stays open. */
  const touchpadOptions = (): MenuOption[] =>
    TOUCH_PLACES.map((place) => {
      const on = settings.touchpad.includes(place);
      return {
        label: say.settings.touchpad.places[place],
        icon: on ? ICONS.verify : ICONS.touchpad,
        run: () => {
          setSetting("touchpad", TOUCH_PLACES.filter((one) => (one === place ? !on : settings.touchpad.includes(one))));
          cue(on ? "toggleOff" : "toggleOn");
        },
      };
    });

  /** Downloads the new version, and avalon goes away for it. */
  async function update() {
    if (running) return showError(say.game.stillOn);
    cue("confirm");
    await run(async () => {
      await getUpdate();
      // Something else was begun meanwhile: it waits, downloaded, for the next time it is asked for.
      if (running || starting || goingAway || aside) return;
      startAgain = putUpdate;
      powerOff("restart");
    });
  }

  async function pickBackup() {
    await run(async () => {
      if (!(await openBackup())) return;
      cue("menuOpen");
      backupMenu = true;
    });
  }

  const backupOptions = (): MenuOption[] => [
    {
      label: say.asked.restoreYes,
      icon: ICONS.restart,
      run: () => {
        startAgain = restoreBackup;
        powerOff("restart");
      },
    },
    { label: say.asked.restoreNo, icon: ICONS.verify, run: () => (backupMenu = false) },
  ];

  function screenOptions(): MenuOption[] {
    return [null, ...screens.connected].map((screen) => ({
      label: screen ? screenName(screen) : say.asked.mainScreen,
      icon: ICONS.screen,
      run: () => goToScreen(screen),
    }));
  }

  async function goToScreen(screen: Screen | null) {
    cue("enter");
    screenMenu = null;
    if (screen?.id === screens.chosen?.id) return;
    await run(async () => {
      await api.screenTry(screen);
      // Back on the main one there is nothing to be sure of.
      if (!screen) return keepScreen();
      screenSeconds = KEEP_SECONDS;
      screenMenu = "keep";
    });
  }

  async function keepScreen() {
    screenMenu = null;
    await run(async () => {
      await api.screenKeep();
      await readScreens();
    });
  }

  function leaveScreen() {
    cue("menuClose");
    screenMenu = null;
    run(() => api.screenTry(screens.chosen));
  }

  $effect(() => {
    if (screenMenu !== "keep") return;
    const timer = setInterval(() => {
      screenSeconds -= 1;
      if (screenSeconds <= 0) leaveScreen();
    }, 1000);
    return () => clearInterval(timer);
  });

  /** A game's hours and achievements, for choosing which one to merge. */
  function statsLine(game: Game): string {
    const minutes = game.playtime ?? 0;
    const achievements = game.achievements ? say.library.achievements(game.achievements.unlocked, game.achievements.total) : say.library.noAchievements;
    return `${hoursOf(minutes)} · ${achievements}`;
  }

  /** Whatever is open over the screen itself. */
  function closeMenus() {
    menuOpen = viewMenu = searching = false;
    gameMenu = pageMenu = shelfMenu = themeMenu = boxMenu = versionMenu = screenMenu = null;
    outputMenu = saverMenu = songPictureMenu = touchpadMenu = languageMenu = backupMenu = givingKey = wishSortMenu = false;
    picking = renaming = browserMenu = mediaMenu = null;
  }

  /** The computer sleeps, avalon as it is: once the menu has gone, so waking is not into it. */
  function sleep() {
    cue("menuClose");
    menuOpen = false;
    viewMenu = false;
    if (heard(media.now)) command({ action: "pause" });
    pauseWeb();
    setTimeout(() => run(() => api.sleep()), duration.scene);
  }

  function powerOff(next: GoingAway) {
    if (goingAway) return;
    cue(null);
    pauseWeb();
    closeMenus();
    power = next;
  }

  // After the goodbye screen. Turning the computer off can fail (no permission): avalon comes back.
  async function finishPowerOff() {
    try {
      await (startAgain ? startAgain() : power === "exit" ? api.exitApp() : power === "restart" ? api.restart() : api.shutDown());
    } catch (cause) {
      startAgain = null;
      power = "on";
      dark = false;
      powerUp();
      showError(cause);
    }
  }

  // The feed under the home row: shown as it was left, then made anew once
  // avalon is up, now and then while it is, and after a game.
  const feedCards = $derived(feedItems(feed.cards, gamesById, wishlist.games, feed.series));
  let feedAt = $state(0);

  /** The whole wishlist, from the Store tile, the feed's last card or the View menu; back goes where it came from. */
  function openWishlist() {
    wishFocus = null;
    go("wishlist");
    readWishlist();
  }
  const wishes = $derived(wishlistSections(wishlist.games ?? [], settings.wishlistSort));
  let wishFocus = $state<string | null>(null);
  const wishSortOptions = (): MenuOption[] =>
    WISH_SORTS.map((sort) => ({
      label: WISH_SORT_NAMES[sort],
      icon: sort === settings.wishlistSort ? ICONS.verify : ICONS[sort],
      run: () => sortWishes(sort),
    }));

  /** In another order the screen starts again from its first game. */
  function sortWishes(sort: WishSort) {
    cue("add");
    wishSortMenu = false;
    if (sort === settings.wishlistSort) return;
    setSetting("wishlistSort", sort);
    const first = wishes.find(({ games }) => games.length > 0);
    wishFocus = first ? `${first.key}/${first.games[0].id}` : null;
  }
  const wishedById = $derived(new Map(wishlist.games?.map((wished) => [wished.game, wished])));
  const wishlistSummary = $derived.by(() => {
    const [sales, all] = [wishlist.games?.filter(onSale).length ?? 0, wishedById.size];
    return all === 0 ? "" : `${say.wishlist.summary(all, sales)} · ${WISH_SORT_NAMES[settings.wishlistSort]}`;
  });

  readPinned();
  const feedOff = $derived(feed.off);
  $effect(() => {
    // Other kinds are to be shown: they may not have been asked for before.
    void feedOff;
    readFeed();
    feedIsOld();
  });
  /** Goes up each time the feed is to be made anew at once. */
  let feedRound = $state(0);
  function renewFeed() {
    feedIsOld();
    feedRound++;
  }
  $effect(() => {
    void feedOff;
    void feedRound;
    if (power === "on" && !stage.away) return keepFeed();
  });

  // A finished download makes the game installed.
  $effect(() => {
    if (!stage.away) return watchDownloads(refresh);
  });

  /** Steam's store, in Steam's own Big Picture: avalon steps aside until it closes. */
  function openStore(id?: GameId) {
    cue("enter");
    run(() => api.openStore(id));
  }

  /** On the browser's page: what can be done with a tab, an app or a site there, and with all that was visited. */
  const browserOptions = ({ tab, app, site, sure }: BrowserMenu): MenuOption[] => [
    ...(tab ? [{ label: say.browser.close(tab.site), icon: ICONS.quit, run: () => endWeb(tab) }] : []),
    ...(app ? [pinAppOption(app)] : []),
    ...(app || site ? [menuCubeOption(app ? { kind: "app", id: app.id } : { kind: "site", site: { ...site! } })] : []),
    ...(site ? [{ label: say.browser.removeSite, icon: ICONS.remove, run: () => dropSite(site) }] : []),
    ...(web.now && !tab ? [{ label: say.browser.close(web.now.site), icon: ICONS.quit, run: () => endWeb() }] : []),
    { label: sure ? say.common.sure : say.browser.forget, icon: ICONS.uninstall, run: () => forgetBrowsing({ tab, site, sure }) },
  ];

  /** Into the View menu, or off it. */
  function menuCubeOption(cube: MenuCube): MenuOption {
    const there = inMenu(cube);
    return {
      label: there ? say.viewMenu.removeThere : say.viewMenu.addThere,
      // A panel at the left edge.
      icon: `M3 4h18v16H3zM10 4v16${there ? "M13.5 12h5" : "M13.5 12h5M16 9.5v5"}`,
      run: () => {
        browserMenu = null;
        cue(there ? "remove" : "add");
        (there ? removeCube : addCube)(cube);
      },
    };
  }

  function pinAppOption({ id, name }: WebApp): MenuOption {
    const option = pinOption({ kind: "app", id, name }, openMediaMenu);
    return {
      ...option,
      run: () => {
        browserMenu = null;
        option.run();
      },
    };
  }

  /** What is pinned to Home is opened from there; a series goes on where it was left. */
  function openPin(pin: Pin) {
    if (page || starting) return cue("bump");
    if (pin.kind === "app") {
      cue("enter");
      return run(() => api.browserOpen(APPS.find(({ id }) => id === pin.id)!.url));
    }
    const programme = pinnedProgramme(pin);
    if (!programme) return cue("bump");
    cue("launch");
    watching = true;
    show(programme);
  }

  function openPinMenu(pin: Pin) {
    const all = {
      label: say.media.allEpisodes,
      icon: ICONS.choose,
      run: () => {
        cue("enter");
        openOn("series", pin.id);
        go("media");
      },
    };
    openMediaMenu(pin.name, [...(pin.kind === "series" ? [all] : []), pinOption(pin, openMediaMenu)]);
  }

  /** A tab goes, or the one that plays. */
  function endWeb(tab?: Tab) {
    cue("remove");
    browserMenu = null;
    if (tab) closeTab(tab);
    else closeWeb();
  }

  function dropSite(site: Site) {
    cue("remove");
    browserMenu = null;
    toggleSite(site);
  }

  function forgetBrowsing(on: BrowserMenu) {
    if (!on.sure) {
      cue("bump");
      browserMenu = { ...on, sure: true };
      return;
    }
    cue("remove");
    browserMenu = null;
    run(async () => {
      await api.browserForget();
      forgetVisited();
    });
  }

  /** The folders of a part of Media, or what the user hid in it; back to where it was opened. */
  function openMediaList(list: "mediaFolders" | "mediaHidden") {
    mediaFrom = view;
    go(list);
  }
  function openMediaFolders(kind: Kind, adding = false) {
    mediaFolders = { kind, adding };
    openMediaList("mediaFolders");
  }
  function closeMediaList() {
    cue("leave");
    view = mediaFrom;
  }

  /** Options in Media: whatever is chosen, the menu closes first. */
  function openMediaMenu(title: string, options: MenuOption[]) {
    cue("menuOpen");
    mediaMenu = {
      title,
      options: options.map((option) => ({
        ...option,
        run: () => {
          cue("menuClose");
          mediaMenu = null;
          option.run();
        },
      })),
    };
  }

  /** A film over avalon; without VLC, where to get it. */
  function show(programme: Programme) {
    const { path } = programme.films[programme.at];
    const { films = [], series = [] } = mediaLibrary.all ?? {};
    const one = films.find((film) => film.path === path) ?? series.find(({ seasons }) => seasons.some(({ episodes }) => episodes.some((episode) => episode.path === path)));
    filmPictures = one ? imageSources([...one.background, ...one.poster]) : [];
    run(async () => {
      if (await showFilm(programme)) return;
      openMediaMenu(say.media.noVlc, [{ label: say.media.getVlc, icon: ICONS.play, run: () => run(getPlayer) }]);
    });
  }

  function openSearch() {
    cue("menuOpen");
    searching = true;
  }

  /** Something of the user's was found: straight to it, or it plays. */
  async function openThing(thing: Thing) {
    searching = false;
    if (thing.kind === "song") {
      cue("toggleOn");
      return playSongs(thing.album.songs, thing.album.songs.indexOf(thing.song));
    }
    if (thing.kind === "video") {
      cue("launch");
      return show(clipProgramme(thing.clip));
    }
    page = null;
    feedLevel = "closed";
    if (thing.kind === "game") {
      // Its page stands over Home, with nothing beside it.
      view = "home";
      await tick();
      return openFeedGame(thing.game, false);
    }
    if (thing.kind === "film") openOn("films", thing.film.id);
    else if (thing.kind === "series") openOn("series", thing.series.id);
    else openOn("music", thing.album.id);
    if (view === "media") {
      cue("enter");
      mediaTurn += 1;
    } else go("media");
  }

  /** From the View menu to an app or a site of the browser. */
  function visit(url: string) {
    closeMenus();
    cue("enter");
    run(() => api.browserOpen(url));
  }

  /** From the View menu straight to one of the main places. */
  function travel(to: Destination) {
    closeMenus();
    if (to === "search") return openSearch();
    if (to === "store") return openStore();
    // Home was left some time ago, perhaps by the very cube of where this leads: the
    // way back is to its beginning, not to that.
    if (view !== "home" && view !== to) homeFocus = homeShelf = null;
    page = null;
    feedLevel = "closed";
    pageLevel = "page";
    if (to === "library") openLibrary();
    else if (to === "wishlist" && view !== to) openWishlist();
    else if (to === "downloads" && view !== to) {
      downloadsFocus = null;
      go(to);
    }
    else if (to === "trophies" && view !== to) {
      trophyFocus = null;
      go(to);
    }
    else if (view !== to) go(to);
    else cue("leave");
  }

  // Under the Library's heading: how many games there are, how many installed.
  const librarySummary = $derived.by(() => {
    const installed = allGames.filter((game) => game.installed).length;
    return say.library.summary(allGames.length, installed);
  });

  const ERROR_VISIBLE_MS = 6000;

  function showError(cause: unknown) {
    noteFailure(cause);
    error = explain(cause);
    setTimeout(() => (error = null), ERROR_VISIBLE_MS);
  }

  async function run(task: () => Promise<unknown>) {
    try {
      await task();
    } catch (cause) {
      showError(cause);
    }
  }
</script>

<!-- Avalon's theme, behind every view; game art covers it where there is one. -->
<Ambient games={library} owned={allGames} />

<!-- The scenes of the pinned shelves' themes, over it while such a shelf is chosen. -->
<ShelfScene scenes={pinnedScenes} />

<!-- Everything there is to be seen but the scene, which is all there is with nothing touched for long. -->
<div class="front" class:gone={stage.journey !== null}>
<!-- A little darkness between the scene and every screen but Home. -->
{#if look !== "clear"}
  <div class="shade" class:drawn={stage.sheet} style:background={SHADE} transition:fade={{ duration: duration.screen, easing: cubicOut }}></div>
{/if}

<!--
  The screens. Waking, they arrive once the scene has lit up; going away, they
  are the first to go.
-->
<div class="views" class:waking={power === "waking"} class:away={(power !== "on" && power !== "waking") || starting}>
  {#if view === "home"}
    <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <Home
        bind:this={homeView}
        games={library}
        {launchingId}
        bind:focus={homeFocus}
        bind:shelfId={homeShelf}
        onLaunch={(game, row, shelf) => openPage(game, row, null, true, shelf?.boxOf)}
        paged={page !== null && !page.closing}
        returning={page?.closing}
        onLibrary={() => openLibrary()}
        onAddGames={(shelf) => openLibrary(shelf ?? HOME_ROW)}
        onSettings={() => go("settings")}
        onBrowser={() => go("browser")}
        onMedia={() => go("media")}
        onTrophies={() => {
          trophyFocus = null;
          go("trophies");
        }}
        onPin={openPin}
        onPinOptions={openPinMenu}
        onStore={openStore}
        feed={feedCards}
        bind:feedLevel
        bind:cardAt={feedAt}
        onWishlist={openWishlist}
        onBumper={(part) => corner?.bumper(part)}
        owned={gamesById}
        onFeedGame={openFeedGame}
        onFeedSeries={openFeedSeries}
        onOptions={openGameMenu}
        pinned={pinnedShelves}
        onShelfOptions={(game, shelf) => openGameMenu(game, true, true, shelf)}
        onReorder={(games, shelf) => (shelf === null ? reorder(games) : moveOnShelf(shelf, games))}
      />
    </div>
  {:else if view === "library"}
    <div class="view" class:paged={page && !page.closing} class:returning={page?.closing} in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <GameGrid
        bind:this={gridView}
        games={allGames}
        sections={addingShelf ? undefined : librarySections}
        bind:focusKey={libraryFocus}
        title={adding ? say.places.addGames : say.places.library}
        summary={librarySummary}
        status={(game) => (played(game).installed ? say.library.installed : say.library.notInstalled)}
        marked={(game) => addedIds.has(game.id)}
        mark={addingShelf ? "tick" : "home"}
        hints={(game) => [
          {
            button: "confirm",
            label: !adding ? say.common.open : (game && addedIds.has(game.id) ? say.shelves.removeFrom : say.shelves.addTo)(addingShelf?.name),
          },
          { button: "options", label: say.common.options },
          { button: "back", label: say.common.back },
        ]}
        onConfirm={(game, section) => {
          if (addingShelf) toggleOnShelf(addingShelf, game);
          else if (adding) toggleHome(game);
          else openPage(game, section.games, section.key, section.movable ?? false, section.boxOf);
        }}
        onOptions={(game, movable, section) => openGameMenu(game, movable, false, section)}
        onMoved={(section, games) => moveOnShelf(section.key, games)}
        onBack={() => go("home")}
      />
    </div>
  {:else if view === "wishlist"}
    <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <GameGrid
        sections={wishes}
        title={say.places.wishlist}
        summary={wishlistSummary}
        empty={wishlist.games
          ? say.wishlist.empty
          : wishlist.failed
            ? say.wishlist.failed
            : ""}
        status={(game) => wishLine(wishedById.get(game.id)!)}
        tag={(game) => wishTag(wishedById.get(game.id)!)}
        bind:focusKey={wishFocus}
        hints={(game) => [
          ...(game ? [{ button: "confirm" as const, label: say.wishlist.inStore }, { button: "options" as const, label: say.wishlist.sort }] : []),
          { button: "back", label: say.common.back },
        ]}
        onConfirm={(game) => openStore(game.id)}
        onOptions={() => {
          cue("menuOpen");
          wishSortMenu = true;
        }}
        onBack={() => go("home")}
      />
    </div>
  {:else if view === "shelves"}
    <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <ShelfEditor
        bind:this={shelfEditor}
        {shelves}
        onToggle={toggleShelf}
        onOptions={(shelf) => {
          cue("menuOpen");
          shelfMenu = shelf;
        }}
        onReorder={reorderShelves}
        onBack={() => {
          cue("leave");
          view = "library";
        }}
      />
    </div>
  {:else if view === "settings"}
    <!-- Global: the screen comes and goes with what is around the key, too. -->
    {#key settingsTurn}
      <div class="view" in:viewSwap|global={{ leaving: false }} out:viewSwap|global={{ leaving: true }}>
        <Settings
          onHiddenGames={openHidden}
          onMediaFolders={openMediaFolders}
          onHiddenMedia={() => openMediaList("mediaHidden")}
          onScreen={chooseScreen}
          onPadLight={() => go("padLight")}
          onControllers={() => go("controllers")}
          onPair={() => go("pairing")}
          onPhone={() => go("phone")}
          onLanguage={() => {
            cue("menuOpen");
            languageMenu = true;
          }}
          onOutput={openOutputs}
          onSaver={() => {
            cue("menuOpen");
            saverMenu = true;
          }}
          onSongPicture={() => {
            cue("menuOpen");
            songPictureMenu = true;
          }}
          onTouchpad={() => {
            cue("menuOpen");
            touchpadMenu = true;
          }}
          onGalleryKey={() => {
            cue("enter");
            givingKey = true;
          }}
          onRestore={pickBackup}
          onUpdate={update}
          {run}
          onBack={() => go("home")}
        />
      </div>
    {/key}
  {:else if view === "browser"}
    <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <Browser
        onOpen={(url, tab) => run(() => api.browserOpen(url, tab))}
        onOptions={(on) => (browserMenu = on)}
        onBack={() => go("home")}
      />
    </div>
  {:else if view === "media"}
    {#key mediaTurn}
      <!-- As it goes the theme is there again at once, not only when it has gone. -->
      <div class="view" in:viewSwap|global={{ leaving: false }} out:viewSwap|global={{ leaving: true }} onoutrostart={() => (stage.filmShows = false)}>
        <Media
          onShow={show}
          onMenu={openMediaMenu}
          onFolders={openMediaFolders}
          covered={mediaMenu !== null}
          {run}
          onBack={() => go("home")}
        />
      </div>
    {/key}
  {:else if view === "mediaFolders"}
    <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <MediaFolders {...mediaFolders} onMenu={openMediaMenu} covered={mediaMenu !== null} {run} onBack={closeMediaList} />
    </div>
  {:else if view === "padLight"}
    <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <PadLight
        onBack={() => {
          cue("leave");
          view = "settings";
        }}
      />
    </div>
  {:else if view === "controllers"}
    <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <Controllers
        games={library}
        onBack={() => {
          cue("leave");
          view = "settings";
        }}
      />
    </div>
  {:else if view === "pairing"}
    <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <Pairing
        {run}
        onBack={() => {
          cue("leave");
          view = "settings";
        }}
      />
    </div>
  {:else if view === "phone"}
    <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <Phone
        {run}
        onBack={() => {
          cue("leave");
          view = "settings";
        }}
      />
    </div>
  {:else if view === "mediaHidden"}
    <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <MediaHidden {run} onBack={closeMediaList} />
    </div>
  {:else if view === "trophies"}
    <div class="view" class:paged={page && !page.closing} class:returning={page?.closing} in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <Trophies games={gamesById} bind:focus={trophyFocus} {run} onOptions={openTrophyMenu} onBack={() => go("home")} />
    </div>
  {:else if view === "downloads"}
    <div class="view" class:paged={page && !page.closing} class:returning={page?.closing} in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <Downloads games={gamesById} {reads} bind:focus={downloadsFocus} {run} onOpen={(game) => openFrom("downloads", game)} onOptions={openStorageMenu} onBack={() => go("home")} />
    </div>
  {:else if view === "hidden"}
    <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <GameGrid
        games={hiddenGames}
        title={say.places.hiddenGames}
        status={() => say.library.hidden}
        hints={(game) => [
          ...(game ? [{ button: "confirm" as const, label: say.common.showAgain }] : []),
          { button: "back", label: say.common.back },
        ]}
        onConfirm={unhide}
        onBack={() => {
          cue("leave");
          view = "settings";
        }}
      />
    </div>
  {:else if view === "merge" && mergeInto}
    <div class="view" in:viewSwap={{ leaving: false }} out:viewSwap={{ leaving: true }}>
      <GameGrid
        games={allGames.filter((game) => game.id !== mergeInto?.id)}
        title={say.library.mergeInto(mergeInto.title)}
        status={statsLine}
        hints={() => [
          { button: "confirm", label: say.library.merge },
          { button: "back", label: say.common.back },
        ]}
        onConfirm={merge}
        onBack={() => {
          cue("leave");
          endMerge();
        }}
      />
    </div>
  {/if}

</div>

{#if page && pageGame}
  <div class="views" class:away={(power !== "on" && power !== "waking") || starting}>
    <GamePage
      game={pageGame}
      origin={pageOrigin}
      box={page.boxOf?.(pageGame) ?? null}
      stay={page.section === null}
      feed={page.feed}
      closing={page.closing}
      pulsing={launchingId === pageGame.id}
      running={running && runs(pageGame) ? running.since : null}
      steps={page.row.length > 1}
      {reads}
      bind:level={pageLevel}
      bind:manual={pageManual}
      onPlay={launch}
      onOptions={openPageMenu}
      onStep={stepPage}
      onBack={() => {
        cue("leave");
        closePage();
      }}
      onClosed={pageClosed}
    />
  </div>
{/if}

<!-- The time and the player, top right on Home and on a game's page. -->
{#if view === "home" || (page && !page.closing)}
  <div class="views" class:waking={power === "waking"} class:away={(power !== "on" && power !== "waking") || starting}>
    <div transition:fade={{ duration: duration.screen, easing: cubicOut }}>
      <TopBar
        {profile}
        {perfect}
        hours={ownedLoaded ? totalHours(allGames) : null}
        ready={power === "on"}
        hidden={stage.exploring || pageLevel === "screenshot" || pageLevel === "manual" || feedLevel === "pictures"}
      />
    </div>
  </div>
{/if}

<!-- What is playing, top left, where the screen has room for it. -->
<MiniPlayer
  bind:this={corner}
  games={gamesById}
  shown={cornerFree && (view === "home" || page !== null) && media.corner}
  home={cornerFree && view === "home" && page === null}
/>

{#if viewMenu}
  <ViewMenu games={gamesById} onTravel={travel} onVisit={visit} onPower={powerOff} onSleep={sleep} onClose={() => (viewMenu = false)} />
{/if}

{#if searching}
  <Search
    games={allGames}
    onChoose={openThing}
    onWeb={(url) => {
      cue("enter");
      searching = false;
      run(() => api.browserOpen(url));
    }}
    onClose={() => {
      if (input.device === "keyboard") cue("menuClose");
      searching = false;
    }}
  />
{/if}

{#if menuOpen}
  <Menu
    title={asking ? say.common.sure : undefined}
    options={asking ? sureOptions(asking, () => (asking === "sleep" ? sleep() : powerOff(asking as GoingAway)), stay) : systemOptions}
    start={asking ? STAY : systemOptions.findIndex(({ icon }) => icon === AWAY_ICONS[menuStart])}
    onClose={() => {
      if (asking) return stay();
      cue("menuClose");
      menuOpen = false;
    }}
  />
{/if}

{#if shelfMenu}
  <Menu
    title={shelfMenu.name}
    options={shelfOptions(shelfMenu)}
    onClose={() => {
      cue("menuClose");
      shelfMenu = null;
    }}
  />
{/if}

{#if themeMenu}
  <Menu
    title={say.shelves.themeOf(themeMenu.name)}
    options={themeOptions(themeMenu)}
    start={themeChoices(themeMenu).findIndex((choice) => choice.worn)}
    onClose={() => {
      cue("menuClose");
      themeMenu = null;
    }}
  />
{/if}

{#if boxMenu}
  <Menu
    title={say.shelves.boxOf(boxMenu.title)}
    options={boxOptions(boxMenu)}
    start={boxChoices(boxMenu).findIndex((choice) => choice.worn)}
    onClose={() => {
      cue("menuClose");
      boxMenu = null;
    }}
  />
{/if}

{#if wishSortMenu}
  <Menu
    title={say.common.sortBy}
    options={wishSortOptions()}
    start={WISH_SORTS.indexOf(settings.wishlistSort)}
    onClose={() => {
      cue("menuClose");
      wishSortMenu = false;
    }}
  />
{/if}

{#if browserMenu}
  <Menu
    title={browserMenu.tab?.title || (browserMenu.tab?.page ?? browserMenu.site?.title ?? browserMenu.app?.name ?? say.places.browser)}
    options={browserOptions(browserMenu)}
    start={browserMenu.sure ? browserOptions(browserMenu).length - 1 : 0}
    onClose={() => {
      cue("menuClose");
      browserMenu = null;
    }}
  />
{/if}

{#if mediaMenu}
  <Menu
    {...mediaMenu}
    onClose={() => {
      cue("menuClose");
      mediaMenu = null;
    }}
  />
{/if}

{#if versionMenu}
  <Menu
    title={say.game.playStarts}
    lines={[say.game.versionAbout(versionMenu.title)]}
    options={versionOptions(versionMenu)}
    start={versionMenu.versions.findIndex((version) => version.id === (versionMenu && played(versionMenu).id))}
    onClose={() => {
      cue("menuClose");
      versionMenu = null;
    }}
  />
{/if}

{#if outputMenu}
  <Menu
    title={say.asked.output}
    options={outputOptions()}
    start={Math.max(sound.outputs.findIndex(({ id }) => id === sound.chosen), 0)}
    onClose={() => {
      cue("menuClose");
      outputMenu = false;
    }}
  />
{/if}

{#if saverMenu}
  <Menu
    title={say.settings.saver.name}
    options={saverOptions()}
    start={savers().indexOf(saverThere(settings.saver))}
    onClose={() => {
      cue("menuClose");
      saverMenu = false;
    }}
  />
{/if}

{#if songPictureMenu}
  <Menu
    title={say.settings.songPicture.name}
    options={songPictureOptions()}
    start={SONG_PICTURES.indexOf(settings.songPicture)}
    onClose={() => {
      cue("menuClose");
      songPictureMenu = false;
    }}
  />
{/if}

{#if touchpadMenu}
  <Menu
    title={say.settings.touchpad.name}
    lines={[say.settings.touchpad.lead]}
    options={touchpadOptions()}
    start={TOUCH_PLACES.indexOf("browser")}
    onClose={() => {
      cue("menuClose");
      touchpadMenu = false;
    }}
  />
{/if}

{#if languageMenu}
  <Menu
    title={say.asked.language}
    options={languageOptions()}
    start={Object.keys(LANGUAGES).indexOf(language)}
    onClose={() => {
      cue("menuClose");
      languageMenu = false;
    }}
  />
{/if}

{#if backupMenu}
  <Menu
    title={say.asked.restore}
    options={backupOptions()}
    start={1}
    onClose={() => {
      cue("menuClose");
      backupMenu = false;
    }}
  />
{/if}

{#if screenMenu === "choose"}
  <Menu
    title={say.asked.screen}
    options={screenOptions()}
    start={screens.connected.findIndex((screen) => screen.id === screens.chosen?.id) + 1}
    onClose={() => {
      cue("menuClose");
      screenMenu = null;
    }}
  />
{:else if screenMenu === "keep"}
  <Menu
    title={say.asked.keepScreen}
    options={[
      {
        label: say.asked.keep,
        icon: ICONS.verify,
        run: () => {
          cue("add");
          keepScreen();
        },
      },
      { label: say.asked.goBack(screenSeconds), icon: ICONS.reset, run: leaveScreen },
    ]}
    onClose={leaveScreen}
  />
{/if}

{#if gameMenu}
  <Menu
    title={gameMenu.title}
    options={gameOptions(gameMenu)}
    onClose={() => {
      cue("menuClose");
      gameMenu = null;
    }}
  />
{/if}

{#if pageMenu && pageGame}
  <Menu
    title={{ main: pageGame.title, artwork: say.game.artwork, manual: say.common.manual }[pageMenu]}
    options={{ main: pageOptions, artwork: artworkOptions, manual: manualOptions }[pageMenu](pageGame)}
    onClose={closePageMenu}
  />
{/if}

{#if picking}
  <ArtworkPicker
    {...picking}
    covered={givingKey}
    onOwn={() => picking && chooseArtwork(picking)}
    onKey={() => {
      cue("enter");
      givingKey = true;
    }}
    onTaken={() => run(artworkChanged)}
    onClose={() => {
      cue("leave");
      picking = null;
    }}
  />
{/if}

{#if renaming}
  <Rename
    game={renaming}
    onName={(name) => renaming && rename(renaming, name)}
    onClose={() => (renaming = null)}
  />
{/if}

{#if givingKey}
  <GalleryKey
    onSite={() => {
      cue("enter");
      run(() => api.browserOpen(KEY_PAGE));
    }}
    onClose={() => (givingKey = false)}
  />
{/if}

{#if starting}
  <Starting onCancel={stopWaiting} />
{/if}

{#if power === "booting" || power === "waking"}
  <Warmup themes={wornThemes} game={allGames[0] ?? null} />
  <Boot {back} ready={loaded && profileRead && suits} name={profile?.name ?? null} onLeave={() => (power = "waking")} onDone={() => power === "waking" && (power = "on")} />
{/if}

{#if goingAway}
  <PowerOff
    name={profile?.name ?? null}
    going={power as GoingAway}
    onDark={() => (dark = true)}
    onFinish={finishPowerOff}
  />
{/if}

{#if speaking}
  <div class="speaking" in:fade={{ duration: duration.screen, easing: cubicOut }} onintroend={() => speaking && speak(speaking)}></div>
{/if}

{#if error}
  <div class="error" role="alert">{error}</div>
{/if}
</div>
<!-- It draws itself in, over the theme's sky. -->
{#if stage.journey === "music"}
  <div class="saver" out:fade={{ duration: duration.scene, easing: cubicOut }}><Music /></div>
{/if}
{#if Saver || saverPage}
  <div class="saver" in:fade={{ duration: duration.sleep, easing: cubicInOut }} out:fade={{ duration: duration.scene, easing: cubicOut }}>
    {#if saverPage}<SaverPage page={saverPage} />{:else}<Saver />{/if}
  </div>
{/if}
<Pointer />

<style>
  .saver {
    position: fixed;
    inset: 0;
  }

  .speaking {
    position: fixed;
    inset: 0;
    z-index: 4;
    background: #000;
  }

  /* It goes slowly as the quiet screen comes, and is back at once. */
  .front {
    transition:
      opacity var(--motion-screen) var(--ease-in-out),
      visibility 0s;
  }

  .front.gone {
    opacity: 0;
    visibility: hidden;
    transition:
      opacity var(--motion-sleep) var(--ease-in-out),
      visibility 0s var(--motion-sleep);
  }

  /* Leaving quickly, like any screen. */
  .views {
    /* Layers of their own: what stands in front inside one never covers what comes after it. */
    isolation: isolate;
    transition: opacity var(--motion-screen) var(--ease-in-out);
  }

  .views.away {
    opacity: 0;
  }

  /* Waking, the home screen comes in over the last part of the scene lighting up. */
  .views.waking {
    transition: opacity var(--motion-arrive) var(--ease-in-out) calc(var(--motion-wake) - var(--motion-arrive));
  }

  /* Views overlap while one animates out and the next one in. */
  .view {
    position: fixed;
    inset: 0;
  }

  /* A screen with a game's page open over it steps back. */
  .view.paged {
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-leave);
  }

  .view.returning {
    transition: opacity calc(var(--motion-page) * 0.8) var(--ease-page);
  }

  /* The scene behind steps back a little, so words read clearly on it. */
  .shade {
    position: fixed;
    inset: 0;
  }

  /* It is in the picture of the theme at rest. */
  .drawn {
    visibility: hidden;
  }

  .error {
    position: fixed;
    top: 3vh;
    left: 50%;
    translate: -50% 0;
    max-width: 70vw;
    padding: 1.2vh 2vh;
    background: rgb(180 30 30 / 0.92);
    font-size: 1.9vh;
  }
</style>
