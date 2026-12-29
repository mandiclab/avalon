<script lang="ts" module>
  import { spokeAnew } from "../settings.svelte";
  import { HOUSE } from "../shapes";

  // Where Settings was left, so coming back to it (from Hidden games) lands on the same row.
  // Started anew for another language, it is back on the row that chose it: Display's second.
  const remembered = spokeAnew ? { category: 2, row: 1, inRows: true } : { category: 0, row: 0, inRows: false };
  let toUpdate = false;

  /** Settings opens on the new version the next time it comes. */
  export function openOnUpdate(): void {
    toUpdate = true;
  }

  // The Addons tab, only in editions with addons; otherwise this code is
  // dropped from the bundle (see vite.config.ts).
  const AddonManager = __ADDONS__ ? import("../../addons/AddonManager.svelte").then((module) => module.default) : null;
</script>

<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import type { TransitionConfig } from "svelte/transition";
  import { cue, play } from "../audio";
  import Hints, { type Hint } from "../components/Hints.svelte";
  import ScreenTitle from "../components/ScreenTitle.svelte";
  import MadeBy from "../components/MadeBy.svelte";
  import Switch from "../components/Switch.svelte";
  import { saveBackup } from "../backup";
  import { saveReport } from "../failures";
  import { saverName, saverThere } from "../../savers/brought.svelte";
  import { canHear } from "../../savers/music/sound";
  import { feed } from "../feed.svelte";
  import { openSongsFolder } from "../gameMusic/index.svelte";
  import { gallery, giveKey, readGallery } from "../gallery.svelte";
  import { onAction, TOUCH_PLACES, type Action } from "../input";
  import { language, LANGUAGES, say } from "../lang";
  import { phones } from "../phone.svelte";
  import { media, setTotalVolume, setVolume } from "../media.svelte";
  import { KIND, KINDS } from "../media/kinds";
  import type { Kind } from "../media/library.svelte";
  import { duration } from "../motion";
  import { Led, takeSpots, tappable, type Spots } from "../pointer.svelte";
  import { canChooseScreen, chosenIsThere, readScreens, screenName, screens } from "../screens.svelte";
  import { QUIET_AFTER } from "../quiet.svelte";
  import { setSetting, settings, type Settings } from "../settings.svelte";
  import { outputName, readSound, setComputerVolume, sound } from "../sound.svelte";
  import { stage } from "../stage.svelte";
  import { THEMES } from "../themes";
  import { lookForUpdate, updates } from "../updates.svelte";

  // Settings: the categories in a column on the left, the chosen one's
  // settings on the right, one long row each, like the addon manager: its
  // icon, name and what it does, and on the right a pill switch (A flips it),
  // a volume bar or the theme's colours (left/right). Up/down choose; right
  // or A goes into a category, left or B comes back out; B leaves. The
  // Addons tab holds the addon manager itself.
  interface Props {
    /** Opens the hidden games, where they can be shown again. */
    onHiddenGames: () => void;
    /** Opens the folders of a part of Media, and what the user hid in it. */
    onMediaFolders: (kind: Kind) => void;
    onHiddenMedia: () => void;
    /** Opens the list of screens avalon can be on. */
    onScreen: () => void;
    /** Looks for controllers to pair. */
    onPair: () => void;
    onPhone: () => void;
    /** Opens the light of the controllers. */
    onPadLight: () => void;
    /** Goes to what each controller has of its own. */
    onControllers: () => void;
    /** Opens the list of languages. */
    onLanguage: () => void;
    /** Opens the list of what sound can come out of. */
    onOutput: () => void;
    /** Opens the list of what the quiet screen can show. */
    onSaver: () => void;
    /** Opens the list of what it can show while the user's own songs play. */
    onSongPicture: () => void;
    /** Opens the list of where the touchpads need no press. */
    onTouchpad: () => void;
    /** Asks for the key of SteamGridDB. */
    onGalleryKey: () => void;
    /** Lets the user pick a backup, and asks before it is put back. */
    onRestore: () => void;
    /** Installs the new version there is. */
    onUpdate: () => void;
    /** Runs a task, showing its error if it fails (the Addons tab). */
    run: (task: () => Promise<unknown>) => Promise<void>;
    onBack: () => void;
  }

  let { onHiddenGames, onMediaFolders, onHiddenMedia, onScreen, onPair, onPhone, onPadLight, onControllers, onLanguage, onOutput, onSaver, onSongPicture, onTouchpad, onGalleryKey, onRestore, onUpdate, run, onBack }: Props = $props();

  type KeysOf<T> = { [K in keyof Settings]: Settings[K] extends T ? K : never }[keyof Settings];
  // A row flips a setting with its switch, sets a volume, picks the theme or opens a screen of its own.
  type Row = { name: string; description: string; icon: string } & (
    | { key: KeysOf<boolean> }
    | { volume: KeysOf<number> }
    | { computer: true }
    | { theme: true }
    | { open: () => void; value?: () => string }
    | { act: () => void; label: string; value?: () => string }
  );
  // The Addons tab has no rows of its own: the addon manager stands in their place.
  type Category = { name: string; icon: string; rows: Row[]; addons?: true };

  const audioRows: Row[] = [
    {
      volume: "volume",
      name: say.settings.total.name,
      description: say.settings.total.about,
      // A dial: its mark, and the scale around it.
      icon: "M12 7a6 6 0 1 0 0 12 6 6 0 0 0 0-12zM12 13l3-3.6M4.2 17.5A9 9 0 1 1 19.8 17.5",
    },
    {
      volume: "sounds",
      name: say.settings.sounds.name,
      description: say.settings.sounds.about,
      icon: "M4 9h4l5-4v14l-5-4H4zM16.5 9a4 4 0 0 1 0 6M19 6.5a7.5 7.5 0 0 1 0 11",
    },
    {
      volume: "ambient",
      name: say.settings.ambient.name,
      description: say.settings.ambient.about,
      icon: "M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
    },
  ];
  // The computer's own, above avalon's: each where the system lets it be set.
  const computerRow: Row = {
    computer: true,
    name: say.settings.computer.name,
    description: say.settings.computer.about,
    // A loudspeaker: its box, a small cone and a large one.
    icon: "M6 3h12v18H6zM12 5.8a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2M12 11.2a3.6 3.6 0 1 0 0 7.2 3.6 3.6 0 0 0 0-7.2",
  };
  const outputRow: Row = {
    act: () => onOutput(),
    label: say.common.choose,
    name: say.settings.output.name,
    description: say.settings.output.about,
    value: outputName,
    // A plug on its cable.
    icon: "M8.5 3v5M15.5 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v4",
  };
  // It may have been changed elsewhere, or something plugged in, since the last time.
  $effect(() => {
    if (stage.front) readSound().catch(() => {});
  });
  // What plays music now (the games' music, or the user's own songs), under its own name.
  const playerRow: Row = {
    volume: "player",
    get name() {
      return media.source?.name ?? say.settings.player.name;
    },
    description: say.settings.player.about,
    // A record.
    icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M12 6a6 6 0 0 1 6 6",
  };
  // The house of the Home tile with a note in it.
  const HOUSE_NOTE = `${HOUSE}M13 15.8V9.8l2.4 1M13 15.8a1.7 1.7 0 1 1-3.4 0 1.7 1.7 0 0 1 3.4 0z`;
  const playerOnHomeRow: Row = {
    key: "playerOnHome",
    name: say.settings.playerOnHome.name,
    description: say.settings.playerOnHome.about,
    icon: HOUSE_NOTE,
  };

  const displayRows: Row[] = [
    {
      theme: true,
      name: say.settings.theme.name,
      description: say.settings.theme.about,
      // A sphere half in light, half in shade.
      icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 3v18M12 7.5h7.6M12 12h9M12 16.5h7.6",
    },
    {
      act: () => onLanguage(),
      label: say.common.choose,
      name: say.settings.language.name,
      description: say.settings.language.about,
      value: () => LANGUAGES[language],
      // Two who speak: a speech bubble with an A in it.
      icon: "M3.5 4h17v12.5H11L6.5 20.5v-4h-3zM9 13l3-7 3 7M10 10.8h4",
    },
    {
      key: "clock24",
      name: say.settings.clock.name,
      description: say.settings.clock.about,
      icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3.5 2",
    },
  ];
  const graphicsRow: Row = {
    act: () => {
      setSetting("graphics", settings.graphics === "low" ? "high" : "low");
      cue(settings.graphics === "low" ? "toggleOff" : "toggleOn");
    },
    label: say.settings.changeIt,
    name: say.settings.graphics.name,
    get description() {
      return settings.graphics === "low"
        ? say.settings.graphics.low
        : say.settings.graphics.high;
    },
    value: () => (settings.graphics === "low" ? say.settings.graphics.isLow : say.settings.graphics.isHigh),
    // A graphics card: its fan, and the edge it is plugged in by.
    icon: "M3 6h18v10H3zM6 16v3h7v-3M9 8.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M14.5 9h3.5M14.5 13h3.5",
  };
  const quietRow: Row = {
    act: () => {
      setSetting("quietAfter", QUIET_AFTER[(QUIET_AFTER.indexOf(settings.quietAfter) + 1) % QUIET_AFTER.length]);
      cue(settings.quietAfter ? "toggleOn" : "toggleOff");
    },
    label: say.settings.changeIt,
    name: say.settings.quiet.name,
    description: say.settings.quiet.about,
    value: () => (settings.quietAfter ? say.settings.quiet.after(settings.quietAfter) : say.common.off),
    // The moon, and a star beside it.
    icon: "M19.5 14.5A8.5 8.5 0 1 1 10 4a7 7 0 0 0 9.5 10.5zM17 3.5v5M14.5 6h5",
  };
  const saverRow: Row = {
    act: () => onSaver(),
    label: say.common.choose,
    name: say.settings.saver.name,
    description: say.settings.saver.about,
    value: () => saverName(saverThere(settings.saver)),
    // A screen, and something on its way across it.
    icon: "M3 5h18v13H3zM7 14.5l3-3M12.5 8h4v3h-4z",
  };
  const songPictureRow: Row = {
    act: () => onSongPicture(),
    label: say.common.choose,
    name: say.settings.songPicture.name,
    description: say.settings.songPicture.about,
    value: () => say.settings.songPicture.names[settings.songPicture],
    // Two waves, one over the other.
    icon: "M3 9.5c3-5 6-5 9 0s6 5 9 0M3 15.5c3-5 6-5 9 0s6 5 9 0",
  };
  const screenRow: Row = {
    act: () => onScreen(),
    label: say.common.choose,
    name: say.settings.screen.name,
    get description() {
      if (!screens.chosen) return say.settings.screen.none;
      return chosenIsThere()
        ? say.settings.screen.there
        : say.settings.screen.gone;
    },
    value: () => (screens.chosen ? screenName(screens.chosen) : say.asked.mainScreen),
    // A TV on its two feet.
    icon: "M3 5h18v12H3zM7.5 17L6 20M16.5 17l1.5 3",
  };
  // Screens may have come or gone since the last time.
  readScreens().catch(() => {});
  if (gallery.ready === null) readGallery().catch(() => {});

  const feedRow: Row = {
    key: "feed",
    name: say.settings.feedTab,
    description: say.settings.feed.about,
    // A row, and the cards that look in under it.
    icon: "M3 4h18v9H3zM3 20v-3.5h8V20M13 20v-3.5h8V20",
  };
  const feedKindRows: Row[] = [
    {
      key: "feedWishlist",
      name: say.settings.feedWishlist.name,
      get description() {
        return feed.wishes === 0
          ? say.settings.feedWishlist.closed
          : say.settings.feedWishlist.about;
      },
      // A price tag.
      icon: "M3.5 3.5h8l9 9-8 8-9-9zM8 8h.01",
    },
    {
      key: "feedMilestones",
      name: say.settings.feedMilestones.name,
      description: say.settings.feedMilestones.about,
      icon: "M6 21V3.5h12l-3 4 3 4H6",
    },
    {
      key: "feedMemories",
      name: say.settings.feedMemories.name,
      description: say.settings.feedMemories.about,
      // A print with its white foot.
      icon: "M4.5 3.5h15v17h-15zM7.5 6.5h9v8h-9z",
    },
    {
      key: "feedAlmost",
      name: say.settings.feedAlmost.name,
      description: say.settings.feedAlmost.about,
      icon: "M12 3a9 9 0 1 0 9 9M12 7.5l4 4.5-4 4.5L8 12z",
    },
    {
      key: "feedUpdates",
      name: say.settings.feedUpdates.name,
      description: say.settings.feedUpdates.about,
      icon: "M5 3.5h14v17H5zM8.5 8h7M8.5 12h7M8.5 16h4",
    },
    {
      key: "feedWeek",
      name: say.settings.feedWeek.name,
      description: say.settings.feedWeek.about,
      icon: "M4 20.5h16M6.5 20.5v-6M12 20.5v-15M17.5 20.5v-10",
    },
    {
      key: "feedSeries",
      name: say.settings.feedSeries.name,
      description: say.settings.feedSeries.about,
      icon: KIND.series.icon,
    },
  ];

  const gameMusicRow: Row = {
    key: "gameMusic",
    name: say.gameMusic.name,
    description: say.gameMusic.about,
    // A note.
    icon: "M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
  };
  const gameMusicRows: Row[] = [
    {
      act: () => run(openSongsFolder),
      label: say.common.open,
      name: say.gameMusic.folder.name,
      description: say.gameMusic.folder.about,
      icon: "M3 5.5h6.5l2 2.5H21v11H3z",
    },
    {
      key: "gameMusicTheme",
      name: say.gameMusic.themes.name,
      description: say.gameMusic.themes.about,
      // A note with a spark beside it.
      icon: "M14.5 4v12M14.5 4c.4 2.6 4.5 3.2 4.5 6.5M11.8 13.8a2.7 2.7 0 1 0 0 5.4 2.7 2.7 0 0 0 0-5.4M6 2l1.1 3.4L10.5 6.5 7.1 7.6 6 11 4.9 7.6 1.5 6.5l3.4-1.1z",
    },
    {
      key: "gameMusicSoundtrack",
      name: say.gameMusic.soundtrack.name,
      description: say.gameMusic.soundtrack.about,
      // A disc with its grooves.
      icon: "M12 3.5a8.5 8.5 0 1 0 0 17 8.5 8.5 0 0 0 0-17zM12 9.8a2.2 2.2 0 1 0 0 4.4 2.2 2.2 0 0 0 0-4.4M12 6.5a5.5 5.5 0 0 1 5.5 5.5",
    },
    {
      key: "gameMusicUserTracks",
      name: say.gameMusic.userTracks.name,
      description: say.gameMusic.userTracks.about,
      // A person and their note.
      icon: "M9 5.3a3.2 3.2 0 1 0 0 6.4 3.2 3.2 0 0 0 0-6.4zM3 20c0-3.6 2.6-6 6-6s6 2.4 6 6M19.5 5v9M19.5 5l2 1.2M17.7 12.8a1.8 1.8 0 1 0 0 3.6 1.8 1.8 0 0 0 0-3.6z",
    },
    {
      key: "gameMusicShuffle",
      name: say.gameMusic.shuffle.name,
      description: say.gameMusic.shuffle.about,
      // Two ways crossing.
      icon: "M3 7h4l10 10h3.5M3 17h4l3-3M14 10l3-3h3.5M18 4.5L20.5 7 18 9.5M18 14.5l2.5 2.5-2.5 2.5",
    },
    {
      key: "gameMusicCorner",
      name: say.gameMusic.corner.name,
      description: say.gameMusic.corner.about,
      // A screen with a small cover top left, its lines beside it.
      icon: "M2.5 4.5h19v15h-19zM5.5 7.5h4v4h-4zM12 8.5h4.5M12 10.5h3",
    },
    {
      key: "gameMusicOnHome",
      name: say.gameMusic.onHome.name,
      description: say.gameMusic.onHome.about,
      icon: HOUSE_NOTE,
    },
  ];

  const mediaRows: Row[] = [
    ...KINDS.map((kind) => ({
      open: () => onMediaFolders(kind),
      name: KIND[kind].folders,
      description: say.media.kinds[kind].only,
      icon: KIND[kind].icon,
    })),
    {
      open: () => onHiddenMedia(),
      name: say.settings.hiddenMedia.name,
      description: say.settings.hiddenMedia.about,
      // An eye, crossed out.
      icon: "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M4 20L20 4",
    },
    {
      key: "mediaDetails",
      name: say.settings.details.name,
      description: say.settings.details.about,
      // The globe.
      icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c2.6 2.5 3.9 5.5 3.9 9s-1.3 6.5-3.9 9c-2.6-2.5-3.9-5.5-3.9-9s1.3-6.5 3.9-9z",
    },
  ];

  /** The report saved just now. */
  let report = $state<string | null>(null);
  const reportRow: Row = {
    act: () =>
      run(async () => {
        report = await saveReport();
        cue("add");
      }),
    label: say.common.save,
    name: say.settings.report.name,
    get description() {
      return report ? say.settings.onDesktop(report) : say.settings.report.about;
    },
    // A page with an exclamation mark.
    icon: "M5 3h9.5L19 7.5V21H5zM14.5 3v4.5H19M12 10.5v4.5M12 16.6v1.4",
  };

  const updateRow: Row = {
    act: () => {
      if (updates.doing === "looking" || updates.doing === "getting") return cue("bump");
      if (updates.found) return onUpdate();
      cue("add");
      run(lookForUpdate);
    },
    get label() {
      return updates.found ? say.settings.update.install : say.settings.update.look;
    },
    get name() {
      return updates.found ? say.settings.update.here(updates.found) : say.settings.update.name;
    },
    get description() {
      if (updates.doing === "getting") return say.settings.update.getting;
      if (updates.found) return say.settings.update.have(updates.own);
      if (updates.doing === "looking") return say.settings.update.looking;
      return updates.doing === "looked" ? say.settings.update.newest(updates.own) : say.settings.update.own(updates.own);
    },
    value: () => (updates.doing === "getting" ? `${updates.percent}%` : ""),
    // Round and round.
    icon: "M20 12a8 8 0 0 1-14.3 4.9M4 12a8 8 0 0 1 14.3-4.9M18.5 3v4.5H14M5.5 21v-4.5H10",
  };

  /** The name of the backup just saved. */
  let backup = $state<string | null>(null);
  let saving = false;
  const backupRow: Row = {
    act: () => {
      if (saving) return;
      saving = true;
      run(async () => {
        backup = await saveBackup();
        cue("add");
      }).finally(() => (saving = false));
    },
    label: say.common.save,
    name: say.settings.backup.name,
    get description() {
      return backup ? say.settings.onDesktop(backup) : say.settings.backup.about;
    },
    // An arrow down into a box.
    icon: "M12 3v11M8 10l4 4 4-4M4 14v6h16v-6",
  };

  const systemRows: Row[] = [
    {
      open: () => onHiddenGames(),
      name: say.settings.hiddenGames.name,
      description: say.settings.hiddenGames.about,
      icon: "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M4 20L20 4",
    },
    {
      act: () => (gallery.ready ? run(() => giveKey("")).then(() => cue("remove")) : onGalleryKey()),
      get label() {
        return gallery.ready ? say.settings.galleryKey.remove : say.settings.galleryKey.enter;
      },
      name: say.settings.galleryKey.name,
      get description() {
        return gallery.ready
          ? say.settings.galleryKey.have
          : say.settings.galleryKey.none;
      },
      value: () => (gallery.ready ? say.settings.galleryKey.saved : ""),
      // A key.
      icon: "M8.5 11a4 4 0 1 0 0 .01M12.5 11H21v4M17 11v3",
    },
    backupRow,
    {
      act: () => onRestore(),
      label: say.common.choose,
      name: say.settings.restore.name,
      description: say.settings.restore.about,
      // An arrow up out of a box.
      icon: "M12 14V3M8 7l4-4 4 4M4 14v6h16v-6",
    },
    reportRow,
  ];

  // Line icons on a 24 grid.
  const categories: Category[] = [
    {
      name: say.settings.audio,
      // Headphones.
      icon: "M4 16v-4a8 8 0 0 1 16 0v4M4 15h3.5v6H4zM16.5 15H20v6h-3.5z",
      // The player's only while something fills it.
      get rows() {
        return [
          ...(sound.volume !== null ? [computerRow] : []),
          ...(sound.outputs.length > 0 ? [outputRow] : []),
          ...audioRows,
          ...(media.source ? [playerRow] : []),
          playerOnHomeRow,
        ];
      },
    },
    {
      name: say.gameMusic.name,
      // A game's box with a note on it.
      icon: "M5 3h14v18H5zM10.5 15.5V8.5l5-1.2v6.7M10.5 15.5a1.6 1.6 0 1 1-3.2 0 1.6 1.6 0 0 1 3.2 0zM15.5 14a1.6 1.6 0 1 1-3.2 0 1.6 1.6 0 0 1 3.2 0z",
      // How it plays only while it does.
      get rows() {
        return settings.gameMusic ? [gameMusicRow, ...gameMusicRows] : [gameMusicRow];
      },
    },
    {
      name: say.settings.display,
      // A screen on its stand.
      icon: "M3 4.5h18v12H3zM8 20.5h8M12 16.5v4",
      // The screen only where there is another to choose.
      get rows() {
        return [...displayRows, quietRow, saverRow, ...(canHear ? [songPictureRow] : []), graphicsRow, ...(canChooseScreen() ? [screenRow] : [])];
      },
    },
    {
      name: say.places.media,
      // A screen with a play sign.
      icon: "M2.5 5h19v14h-19zM10 8.8v6.4l5-3.2z",
      rows: mediaRows,
    },
    {
      name: say.places.browser,
      // The globe.
      icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c2.6 2.5 3.9 5.5 3.9 9s-1.3 6.5-3.9 9c-2.6-2.5-3.9-5.5-3.9-9s1.3-6.5 3.9-9z",
      rows: [
        {
          key: "youtubeTv",
          name: say.settings.youtubeTv.name,
          description: say.settings.youtubeTv.about,
          // A television on its stand, playing.
          icon: "M3 5h18v12H3zM8.5 20.5h7M12 17v3.5M10.3 8.6v4.8l4-2.4z",
        },
      ],
    },
    {
      name: say.settings.feedTab,
      // Cards, one behind the other.
      icon: "M3 9.5h14v10H3zM6 9.5V6.5h14v10h-3M9 6.5V3.5h12",
      // Its kinds only while there is a feed to show them in.
      get rows() {
        return settings.feed ? [feedRow, ...feedKindRows] : [feedRow];
      },
    },
    {
      name: say.places.shelves,
      // Boxes side by side on a shelf.
      icon: "M3 20.5h18M4.5 20.5v-15h4.5v15M9 20.5v-11h4.5v11M13.5 20.5v-15H18v15",
      rows: [
        {
          key: "addCards",
          name: say.settings.addCards.name,
          description: say.settings.addCards.about,
          icon: "M6 3h12v18H6zM12 8.5v7M8.5 12h7",
        },
        {
          key: "trophiesOnHome",
          name: say.settings.trophiesOnHome.name,
          description: say.settings.trophiesOnHome.about,
          // The cup on its cube.
          icon: "M3 3h18v18H3zM8.5 7.5h7v2c0 2-1.4 3.3-2.9 3.6v2.2h2V17H9.4v-1.7h2v-2.2C9.9 12.8 8.5 11.5 8.5 9.5z",
        },
        {
          key: "compactShelves",
          name: say.settings.compact.name,
          description: say.settings.compact.about,
          // Spines, and one box out among them.
          icon: "M4 4v16M7 4v16M10 4h7v16h-7zM20 4v16",
        },
        {
          key: "libraryBoxes",
          name: say.settings.boxes.name,
          description: say.settings.boxes.about,
          // A box seen from its side: a spine and a front.
          icon: "M9 4.5l9.5 -1.5v18L9 19.5zM9 4.5L5.5 3v18L9 19.5",
        },
      ],
    },
    {
      name: say.settings.controls,
      // A D-pad.
      icon: "M9 3h6v6h6v6h-6v6H9v-6H3V9h6z",
      rows: [
        {
          act: () => onPair(),
          label: say.settings.pairing.pair,
          name: say.settings.pairing.name,
          description: say.settings.pairing.about,
          // Bluetooth's rune.
          icon: "M6.5 7.5l11 9L12 21V3l5.5 4.5-11 9",
        },
        {
          open: () => onControllers(),
          name: say.settings.controllers.name,
          description: say.settings.controllers.about,
          // A name tag in a frame's corners.
          icon: "M3 8V4h4M17 4h4v4M21 16v4h-4M7 20H3v-4M8 10h8M8 14h5",
        },
        {
          open: () => onPhone(),
          value: () => (phones.all.length > 0 ? phones.all.map(({ name }) => name).join(", ") : phones.on ? say.common.on : say.common.off),
          name: say.settings.phone.name,
          description: say.settings.phone.about,
          // A phone, and what it sends.
          icon: "M4 2.5h9v19H4zM7.500 18.500h2M16.500 9.500q1.500 2.500 0 5M19.500 7.500q2.700 4.500 0 9",
        },
        {
          key: "vibration",
          name: say.settings.vibration.name,
          description: say.settings.vibration.about,
          // A controller as it is (two grips, a pad and two buttons), shaking: an arc each side.
          icon: "M9 8h6c1.8 0 3 1.2 3.3 3l.8 4.6c.2 1.3-.7 2.4-2 2.4-.8 0-1.5-.5-1.8-1.2l-.7-.8H9.4l-.7.8c-.3.7-1 1.2-1.8 1.2-1.3 0-2.2-1.1-2-2.4l.8-4.6C6 9.2 7.2 8 9 8zM8.6 10.9v2.6M7.3 12.2h2.6M15.3 11.3h1v1h-1zM16.8 12.8h1v1h-1zM3.1 10.8q-.8 1.6 0 3.2M20.9 10.8q.8 1.6 0 3.2M1.6 9.6q-1.4 2.8 0 5.6M22.4 9.6q1.4 2.8 0 5.6",
        },
        {
          act: () => onTouchpad(),
          label: say.common.choose,
          name: say.settings.touchpad.name,
          description: say.settings.touchpad.about,
          value: () => TOUCH_PLACES.filter((place) => settings.touchpad.includes(place)).map((place) => say.settings.touchpad.places[place]).join(", ") || say.settings.touchpad.nowhere,
          // A touchpad, with its two buttons.
          icon: "M3 5h18v14H3zM3 15h18M12 15v4",
        },
        {
          open: () => onPadLight(),
          value: () => say.padLight.ways[!settings.padLight ? "off" : settings.padOwn ? "own" : "auto"],
          name: say.settings.light.name,
          description: say.settings.light.about,
          // A lamp and its rays.
          icon: "M9 18h6M10 21h4M12 6.5a5 5 0 0 0-3 9V18h6v-2.5a5 5 0 0 0-3-9zM12 1.5v2M4.2 4.7l1.4 1.4M19.8 4.7l-1.4 1.4M1.5 11.5h2M20.5 11.5h2",
        },
        {
          key: "padPercent",
          name: say.settings.padPercent.name,
          description: say.settings.padPercent.about,
          // A percent sign.
          icon: "M19 5L5 19M7.5 4.5a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM16.5 13.5a3 3 0 1 0 0 6 3 3 0 0 0 0-6z",
        },
        {
          key: "fullPads",
          name: say.settings.fullPads.name,
          description: say.settings.fullPads.about,
          // Four corners pulled out: all of it.
          icon: "M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5M9.5 12h5M12 9.5v5",
        },
        {
          key: "invertRotation",
          name: say.settings.invert.name,
          description: say.settings.invert.about,
          icon: "M20 12a8 8 0 1 1-2.6-5.9M20 3.5v4h-4",
        },
      ],
    },
    {
      name: say.settings.system,
      // A chip with its pins.
      icon: "M7 7h10v10H7zM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4",
      get rows() {
        return __UPDATES__ && updates.renewable ? [updateRow, ...systemRows] : systemRows;
      },
    },
    ...(__ADDONS__
      ? [
          {
            name: say.settings.addons,
            // A puzzle piece, as beside the addons' title.
            icon: "M4 6.8h3.9a2.6 2.6 0 0 1 5.2 0H17v3.9a2.6 2.6 0 0 1 0 5.2v3.9h-3.9a2.6 2.6 0 0 0-5.2 0H4v-3.9a2.6 2.6 0 0 0 0-5.2z",
            rows: [],
            addons: true as const,
          },
        ]
      : []),
  ];

  const VOLUME_STEP = 0.1;

  // The new version is the first row of its tab.
  if (toUpdate) Object.assign(remembered, { category: categories.findIndex(({ name }) => name === say.settings.system), row: 0, inRows: true });
  toUpdate = false;

  let category = $state(remembered.category);
  let index = $state(remembered.row);
  /** The cursor is on the rows; otherwise on the categories. */
  let inRows = $state(remembered.inRows);
  $effect(() => {
    Object.assign(remembered, { category, row: index, inRows });
  });

  const rows = $derived(categories[category].rows);
  const inAddons = $derived(categories[category].addons === true);
  // The addon manager while it is the tab shown, and what its buttons do.
  let manager = $state<{ handle: (action: Action) => void; spots: Spots } | null>(null);
  let addonHints = $state<Hint[]>([]);
  const focusedRow = $derived(rows[index]);
  const themeIndex = $derived(THEMES.findIndex((theme) => theme.id === settings.theme));

  // A touchpad (lib/pointer.svelte.ts): two fingers take the rows, a finger on a bar the volume.
  const ROW_VH = 12.2;
  const led = new Led(() => Math.max(index - 4, 0), () => rows.length - 6.4);
  let main: HTMLElement;
  const TAB = "tab ";
  $effect(() => {
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => main,
        here: () => (!inRows ? `${TAB}${category}` : inAddons ? manager?.spots.here?.() : `${index}`),
        choose: (spot) => {
          if (!spot.startsWith(TAB)) {
            inRows = true;
            if (inAddons) manager?.spots.choose?.(spot);
            else index = Number(spot);
            return;
          }
          inRows = false;
          const next = Number(spot.slice(TAB.length));
          if (next === category) return;
          led.free();
          category = next;
          index = 0;
        },
        slide: (_, part) => slideTo(part),
        scroll: (x, y) => (inAddons ? manager?.spots.scroll?.(x, y) : led.by((y / innerHeight) * (100 / ROW_VH))),
        get led() {
          return [led, ...((manager?.spots.led as Led | undefined) ? [manager!.spots.led as Led] : [])];
        },
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });

  /** A finger on the chosen row's bar: by twentieths. */
  function slideTo(part: number) {
    const row = focusedRow;
    const level = Math.round(part * COMPUTER_STEPS) / COMPUTER_STEPS;
    if ("computer" in row && level !== sound.volume) setComputerVolume(level).catch(() => {});
    else if ("volume" in row && level !== settings[row.volume]) setLevel(row.volume, level);
  }

  function handle(action: Action) {
    if (inRows && inAddons) manager?.handle(action);
    else if (inRows) handleRows(action);
    else handleCategories(action);
  }

  function handleCategories(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = clamp(category + (action === "up" ? -1 : 1), categories.length - 1);
        if (next === category) return cue("bump");
        category = next;
        index = 0;
        break;
      }
      case "right":
      case "confirm":
        if (inAddons && !manager) return cue("bump");
        inRows = true;
        cue("move");
        break;
      case "left":
        cue("bump");
        break;
      case "back":
        onBack();
        break;
    }
  }

  function handleRows(action: Action) {
    const row = focusedRow;
    switch (action) {
      case "up":
      case "down": {
        const next = clamp(index + (action === "up" ? -1 : 1), rows.length - 1);
        if (next === index) cue("bump");
        index = next;
        break;
      }
      case "left":
      case "right": {
        const step = action === "left" ? -1 : 1;
        if ("volume" in row) return stepVolume(row.volume, step);
        if ("computer" in row) return stepComputer(step);
        if ("theme" in row) return stepTheme(step);
        if (action === "left") return leaveRows();
        cue("bump");
        break;
      }
      case "confirm": {
        if ("open" in row) return row.open();
        if ("act" in row) return row.act();
        if (!("key" in row)) return cue("bump");
        setSetting(row.key, !settings[row.key]);
        cue(settings[row.key] ? "toggleOn" : "toggleOff");
        break;
      }
      case "back":
        leaveRows();
        break;
    }
  }

  function leaveRows() {
    inRows = false;
    cue("move");
  }

  function stepVolume(key: KeysOf<number>, step: number) {
    const next = Math.round(clamp(settings[key] + step * VOLUME_STEP, 1) * 10) / 10;
    if (next === settings[key]) return cue("bump");
    // A sound at the new level answers the step (music is heard as it changes).
    cue(null);
    setLevel(key, next);
  }

  function setLevel(key: KeysOf<number>, next: number) {
    if (key === "player") setVolume(next);
    else if (key === "volume") setTotalVolume(next);
    else setSetting(key, next);
    // After the new volume has reached the audio engine.
    if (key === "sounds" || key === "volume") setTimeout(() => play("move"));
  }

  /** Finer than avalon's own: how loud half of it is depends on what it comes out of. */
  const COMPUTER_STEPS = 20;
  function stepComputer(step: number) {
    const next = clamp(Math.round((sound.volume ?? 0) * COMPUTER_STEPS) + step, COMPUTER_STEPS) / COMPUTER_STEPS;
    if (next === sound.volume) return cue("bump");
    cue(null);
    run(async () => {
      await setComputerVolume(next);
      play("move");
    });
  }

  function stepTheme(step: number) {
    const next = clamp(themeIndex + step, THEMES.length - 1);
    if (next === themeIndex) return cue("bump");
    setSetting("theme", THEMES[next].id);
  }

  function clamp(value: number, max: number): number {
    return Math.min(Math.max(value, 0), max);
  }

  // A category's settings arrive rising a little into place; the ones before
  // them only fade, quickly, so the two never crowd each other.
  function arrive(_node: Element, { leaving }: { leaving: boolean }): TransitionConfig {
    return leaving
      ? { duration: duration.micro, css: (t) => `opacity: ${t}` }
      : {
          duration: duration.element,
          easing: cubicOut,
          css: (t, u) => `opacity: ${t}; transform: translateY(${u * 2}vh)`,
        };
  }
</script>

<header>
  <ScreenTitle place="settings" name={say.places.settings} />
  <Hints
    hints={inRows && inAddons
      ? addonHints
      : !inRows
      ? [
          { button: "confirm", label: say.common.open },
          { button: "back", label: say.common.back },
        ]
      : [
          "volume" in focusedRow || "computer" in focusedRow
            ? { button: "move", label: say.common.volume }
            : "theme" in focusedRow
              ? { button: "move", label: say.settings.theme.name }
              : { button: "confirm", label: "act" in focusedRow ? focusedRow.label : "open" in focusedRow ? say.common.open : say.settings.toggle },
          { button: "back", label: say.common.back },
        ]}
  />
</header>

<main class="settings" bind:this={main}>
  <ul class="categories">
    {#each categories as item, i (item.name)}
      <li class="category" data-spot="tab {i}" data-stay class:chosen={category === i} class:focused={!inRows && category === i}>
        <div class="plate framed pane" class:focused={!inRows && category === i}></div>
        <svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={item.icon} /></svg>
        <span class="category-name">{item.name}</span>
      </li>
    {/each}
  </ul>

  <div class="made-by"><MadeBy /></div>

  <div class="pane" class:resting={!inRows}>
    {#key category}
      {#if inAddons && AddonManager}
        <div class="tab" in:arrive={{ leaving: false }} out:arrive={{ leaving: true }}>
          {#await AddonManager then Manager}
            <Manager bind:this={manager} {run} active={inRows} onHints={(hints) => (addonHints = hints)} onBack={leaveRows} />
          {/await}
        </div>
      {:else}
      <ul class="rows" class:led={led.at !== null} style:--first={led.now} in:arrive={{ leaving: false }} out:arrive={{ leaving: true }}>
        {#each rows as row, i (`${i} ${row.name}`)}
          <li class="row" data-spot={i} class:focused={inRows && index === i}>
            <div class="plate framed pane" class:focused={inRows && index === i}></div>
            <svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={row.icon} /></svg>
            <div class="text">
              <span class="name">{row.name}</span>
              <span class="description">{row.description}</span>
            </div>
            {#if "key" in row}
              <Switch on={settings[row.key]} label={row.name} />
            {:else if "volume" in row || "computer" in row}
              {@const level = "volume" in row ? settings[row.volume] : (sound.volume ?? 0)}
              <div class="control" role="meter" aria-label={row.name} aria-valuenow={level * 100}>
                {#if level === 0}<span class="value">{say.common.off}</span>{/if}
                <div class="track" data-slide><div class="fill" style:transform="scaleX({level})"></div></div>
              </div>
            {:else if "theme" in row}
              <!-- The themes as small squares of their own light, the chosen one raised and ringed. -->
              <div class="control" role="radiogroup" aria-label={row.name}>
                <span class="value">{THEMES[themeIndex].name}</span>
                <div class="swatches">
                  {#each THEMES as theme, t (theme.id)}
                    <span
                      class="swatch"
                      {@attach tappable(() => {
                        cue("move");
                        setSetting("theme", theme.id);
                      })}
                      class:picked={t === themeIndex}
                      role="radio"
                      aria-checked={t === themeIndex}
                      aria-label={theme.name}
                      style:--light="rgb({theme.lights[0].replace(/\/.*/, '')})"
                      style:--field={theme.field[0]}
                    ></span>
                  {/each}
                </div>
              </div>
            {:else if "act" in row}
              {#if row.value}
                <span class="value">{row.value()}</span>
              {/if}
            {:else}
              {#if "value" in row && row.value}
                <span class="value">{row.value()}</span>
              {/if}
              <svg class="open" viewBox="0 0 24 24" aria-hidden="true"><path d="M9 5l7 7-7 7" /></svg>
            {/if}
          </li>
        {/each}
      </ul>
      {/if}
    {/key}
  </div>
</main>

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 5vh var(--edge) 0;
  }

  .settings {
    position: fixed;
    inset: 0;
    display: flex;
    gap: 4vh;
    padding: 17vh var(--edge) 0;
    overflow: hidden;
    mask-image: linear-gradient(transparent 14vh, #000 18vh);
  }

  ul {
    margin: 0;
    padding: 1vh 0;
    list-style: none;
  }

  /* The categories: a column of names with their icons; the chosen one sits on
     a plate, the rest wait dimmed. */
  .categories {
    display: flex;
    flex-direction: column;
    /* All ten fit on the screen, over who makes it. */
    gap: 0.6vh;
    flex: none;
    width: 30vh;
  }

  .made-by {
    position: fixed;
    /* In line with the icons above it. */
    left: calc(var(--edge) + 2.6vh);
    bottom: 4vh;
    font-size: 2.4vh;
    color: var(--text-dim);
  }

  .category {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2vh;
    height: 6.6vh;
    padding: 0 2.6vh;
    color: var(--text-dim);
    will-change: transform;
    transition:
      transform var(--motion-element) var(--ease-out),
      color var(--motion-micro) var(--ease-out);
  }

  .category .icon {
    width: 3vh;
    height: 3vh;
    stroke: currentColor;
  }

  .category-name {
    position: relative;
    font-size: 2.2vh;
    font-weight: 600;
  }

  .category .plate {
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .category.chosen {
    color: var(--text);
  }

  .category.chosen .plate {
    opacity: 1;
  }

  .category.focused {
    z-index: 1;
    transform: scale(1.025);
  }

  /* The chosen category's settings; quieter while the cursor is on the categories. */
  .pane {
    display: grid;
    align-content: start;
    flex: 1;
    min-width: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .pane.resting {
    opacity: 0.6;
  }

  /* The settings of the category before and after a change share one place. */
  .rows,
  .tab {
    grid-area: 1 / 1;
    min-width: 0;
  }

  .rows {
    display: flex;
    flex-direction: column;
    gap: 2.2vh;
    /* The list slides so the focused row stays in view past the fifth row. */
    transform: translateY(calc(var(--first) * -12.2vh));
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* Two fingers take it along: close behind them, and softly to its end. */
  .rows.led {
    transition-duration: var(--motion-micro);
  }

  /* A focused row grows a little on every side, like a focused game. */
  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2.6vh;
    height: 10vh;
    padding: 0 3vh;
    will-change: transform;
    transition: transform var(--motion-element) var(--ease-out);
  }

  .row.focused {
    z-index: 1;
    transform: scale(1.025);
  }

  /* A row's (or the chosen category's) surface. */
  .plate {
    position: absolute;
    inset: 0;
    background: rgb(255 255 255 / 0.06);
  }

  /* A line icon, as thin as the tiles' icons. */
  .icon {
    position: relative;
    flex: none;
    width: 3.6vh;
    height: 3.6vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.4;
    stroke-linejoin: miter;
  }

  .text {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 0.6vh;
    flex: 1;
    min-width: 0;
  }

  .name {
    font-size: 2.4vh;
    font-weight: 700;
  }

  .description {
    font-size: 1.9vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.75);
  }

  /* A row that opens a screen of its own: a thin arrow instead of a switch. */
  .open {
    position: relative;
    width: 3vh;
    height: 3vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.5;
    stroke-linejoin: miter;
  }

  /* What left/right sets, with its value written beside it. */
  .control {
    position: relative;
    display: flex;
    align-items: center;
    gap: 1.6vh;
  }

  .value {
    min-width: 5vh;
    text-align: right;
    font-size: 2vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  /* Volume: a thin track that fills from the left. */
  .track {
    width: 22vh;
    height: 0.6vh;
    background: rgb(255 255 255 / 0.18);
  }

  .fill {
    height: 100%;
    background: var(--accent);
    transform-origin: left;
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* Theme: each one a small square of its main light glowing in its field. */
  .swatches {
    display: flex;
    gap: 1vh;
  }

  .swatch {
    width: 2.6vh;
    height: 2.6vh;
    background: radial-gradient(circle at 35% 30%, var(--light), var(--field) 85%);
    outline: 0.25vh solid transparent;
    outline-offset: 0.3vh;
    transition:
      transform var(--motion-element) var(--ease-out),
      outline-color var(--motion-micro) var(--ease-out);
  }

  .swatch.picked {
    transform: scale(1.15);
    outline-color: var(--accent);
  }
</style>
