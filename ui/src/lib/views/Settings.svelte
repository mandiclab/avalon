<script lang="ts" module>
  // Where Settings was left, so coming back to it (from Hidden games) lands on the same row.
  const remembered = { category: 0, row: 0, inRows: false };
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
  import Switch from "../components/Switch.svelte";
  import { saveBackup } from "../backup";
  import { saveReport } from "../failures";
  import { feed } from "../feed.svelte";
  import { gallery, giveKey, readGallery } from "../gallery.svelte";
  import { onAction, type Action } from "../input";
  import { media, setTotalVolume, setVolume } from "../media.svelte";
  import { KIND, KINDS } from "../media/kinds";
  import type { Kind } from "../media/library.svelte";
  import { duration } from "../motion";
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
    /** Opens the list of what sound can come out of. */
    onOutput: () => void;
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

  let { onHiddenGames, onMediaFolders, onHiddenMedia, onScreen, onPair, onOutput, onGalleryKey, onRestore, onUpdate, run, onBack }: Props = $props();

  type KeysOf<T> = { [K in keyof Settings]: Settings[K] extends T ? K : never }[keyof Settings];
  // A row flips a setting with its switch, sets a volume, picks the theme or opens a screen of its own.
  type Row = { name: string; description: string; icon: string } & (
    | { key: KeysOf<boolean> }
    | { volume: KeysOf<number> }
    | { computer: true }
    | { theme: true }
    | { open: () => void }
    | { act: () => void; label: string; value?: () => string }
  );
  // The Addons tab has no rows of its own: the addon manager stands in their place.
  type Category = { name: string; icon: string; rows: Row[]; addons?: true };

  const audioRows: Row[] = [
    {
      volume: "volume",
      name: "Total volume",
      description: "Everything avalon plays, together",
      // A dial: its mark, and the scale around it.
      icon: "M12 7a6 6 0 1 0 0 12 6 6 0 0 0 0-12zM12 13l3-3.6M4.2 17.5A9 9 0 1 1 19.8 17.5",
    },
    {
      volume: "sounds",
      name: "Sounds",
      description: "Soft sounds when moving, choosing and opening menus",
      icon: "M4 9h4l5-4v14l-5-4H4zM16.5 9a4 4 0 0 1 0 6M19 6.5a7.5 7.5 0 0 1 0 11",
    },
    {
      volume: "ambient",
      name: "Ambient music",
      description: "The theme's quiet music, while nothing else plays",
      icon: "M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
    },
  ];
  // The computer's own, above avalon's: each where the system lets it be set.
  const computerRow: Row = {
    computer: true,
    name: "Computer volume",
    description: "Everything on this computer, games too",
    // A loudspeaker: its box, a small cone and a large one.
    icon: "M6 3h12v18H6zM12 5.8a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2M12 11.2a3.6 3.6 0 1 0 0 7.2 3.6 3.6 0 0 0 0-7.2",
  };
  const outputRow: Row = {
    act: () => onOutput(),
    label: "Choose",
    name: "Sound output",
    description: "What it all comes out of: a TV, speakers or headphones",
    value: outputName,
    // A plug on its cable.
    icon: "M8.5 3v5M15.5 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v4",
  };
  // It may have been changed elsewhere, or something plugged in, since the last time.
  $effect(() => {
    if (stage.front) readSound().catch(() => {});
  });
  // What plays music now (an addon, or the user's own songs), under its own name.
  const playerRow: Row = {
    volume: "player",
    get name() {
      return media.source?.name ?? "Music player";
    },
    description: "The music it plays. Up and down in the player change it too",
    // A record.
    icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M12 6a6 6 0 0 1 6 6",
  };

  const displayRows: Row[] = [
    {
      theme: true,
      name: "Theme",
      description: "avalon's colours, lighter by day and darker at night",
      // A sphere half in light, half in shade.
      icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 3v18M12 7.5h7.6M12 12h9M12 16.5h7.6",
    },
    {
      key: "clock24",
      name: "24-hour clock",
      description: "Off: 12-hour clock with AM and PM",
      icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3.5 2",
    },
  ];
  const graphicsRow: Row = {
    act: () => {
      setSetting("graphics", settings.graphics === "low" ? "high" : "low");
      cue(settings.graphics === "low" ? "toggleOff" : "toggleOn");
    },
    label: "Change",
    name: "Graphics",
    get description() {
      return settings.graphics === "low"
        ? "Easier on a weak computer: everything as sharp, drawn 30 times a second"
        : "As smooth as it gets: 60 times a second. Low is easier on a weak computer";
    },
    value: () => (settings.graphics === "low" ? "Low" : "High"),
    // A graphics card: its fan, and the edge it is plugged in by.
    icon: "M3 6h18v10H3zM6 16v3h7v-3M9 8.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M14.5 9h3.5M14.5 13h3.5",
  };
  const quietRow: Row = {
    act: () => {
      setSetting("quietAfter", QUIET_AFTER[(QUIET_AFTER.indexOf(settings.quietAfter) + 1) % QUIET_AFTER.length]);
      cue(settings.quietAfter ? "toggleOn" : "toggleOff");
    },
    label: "Change",
    name: "Quiet screen",
    description: "With nothing touched, only your space stays, travelling, with the clock and your screenshots",
    value: () => (settings.quietAfter ? `After ${settings.quietAfter} min` : "Off"),
    // The moon, and a star beside it.
    icon: "M19.5 14.5A8.5 8.5 0 1 1 10 4a7 7 0 0 0 9.5 10.5zM17 3.5v5M14.5 6h5",
  };
  const screenRow: Row = {
    act: () => onScreen(),
    label: "Choose",
    name: "Screen",
    get description() {
      if (!screens.chosen) return "Choose a TV and only it is on while avalon runs. Games open on it too";
      return chosenIsThere()
        ? "Only this one is on while avalon runs. The others come back when you exit"
        : "Not connected now, so avalon is on the main screen";
    },
    value: () => (screens.chosen ? screenName(screens.chosen) : "Main screen"),
    // A TV on its two feet.
    icon: "M3 5h18v12H3zM7.5 17L6 20M16.5 17l1.5 3",
  };
  // Screens may have come or gone since the last time.
  readScreens().catch(() => {});
  if (gallery.ready === null) readGallery().catch(() => {});

  const feedRow: Row = {
    key: "feed",
    name: "Feed",
    description: "News of your games under the row on Home: press down on the Home tile",
    // A row, and the cards that look in under it.
    icon: "M3 4h18v9H3zM3 20v-3.5h8V20M13 20v-3.5h8V20",
  };
  const feedKindRows: Row[] = [
    {
      key: "feedWishlist",
      name: "Wishlist",
      get description() {
        return feed.wishes === 0
          ? "Steam shows no games on it. If there are some, set Game details to Public in Steam's privacy settings"
          : "Games from your Steam wishlist, on the day they come out or go on sale";
      },
      // A price tag.
      icon: "M3.5 3.5h8l9 9-8 8-9-9zM8 8h.01",
    },
    {
      key: "feedMilestones",
      name: "Milestones",
      description: "A round number of hours, or every achievement in a game",
      icon: "M6 21V3.5h12l-3 4 3 4H6",
    },
    {
      key: "feedMemories",
      name: "Memories",
      description: "Your screenshots and achievements from this time last year, or some months ago",
      // A print with its white foot.
      icon: "M4.5 3.5h15v17h-15zM7.5 6.5h9v8h-9z",
    },
    {
      key: "feedAlmost",
      name: "Almost perfect",
      description: "Games with only a few achievements left",
      icon: "M12 3a9 9 0 1 0 9 9M12 7.5l4 4.5-4 4.5L8 12z",
    },
    {
      key: "feedUpdates",
      name: "Updates",
      description: "What changed in a game you play, once its update is in",
      icon: "M5 3.5h14v17H5zM8.5 8h7M8.5 12h7M8.5 16h4",
    },
    {
      key: "feedWeek",
      name: "Your week",
      description: "On Mondays the week you had, and at the end of December the year",
      icon: "M4 20.5h16M6.5 20.5v-6M12 20.5v-15M17.5 20.5v-10",
    },
  ];

  const mediaRows: Row[] = [
    ...KINDS.map((kind) => ({
      open: () => onMediaFolders(kind),
      name: KIND[kind].folders,
      description: `${KIND[kind].name} shows only what is in these folders`,
      icon: KIND[kind].icon,
    })),
    {
      open: () => onHiddenMedia(),
      name: "Hidden",
      description: "Films, series, albums and videos you hid; show them again",
      // An eye, crossed out.
      icon: "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M4 20L20 4",
    },
    {
      key: "mediaDetails",
      name: "Details from the internet",
      description: "Posters, stories and episode names. Only the title of a film or series is asked about",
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
    label: "Save",
    name: "Error report",
    get description() {
      return report ? `On the desktop: ${report}` : "What went wrong lately, as a text file on the desktop. Nothing is sent by itself";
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
      return updates.found ? "Install" : "Look now";
    },
    get name() {
      return updates.found ? `avalon ${updates.found} is here` : "Updates";
    },
    get description() {
      if (updates.doing === "getting") return "Downloading. avalon starts again by itself";
      if (updates.found) return `You have ${updates.own}. Your shelves and settings stay as they are`;
      if (updates.doing === "looking") return "Looking for a new version";
      return updates.doing === "looked" ? `avalon ${updates.own} is the newest` : `avalon ${updates.own}. It says so when there is a new one`;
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
    label: "Save",
    name: "Back up avalon",
    get description() {
      return backup ? `On the desktop: ${backup}` : "Shelves, artwork, play journal and settings in one file on the desktop, for a new computer";
    },
    // An arrow down into a box.
    icon: "M12 3v11M8 10l4 4 4-4M4 14v6h16v-6",
  };

  const systemRows: Row[] = [
    {
      open: () => onHiddenGames(),
      name: "Hidden games",
      description: "Games you hid. Show them again from here",
      icon: "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M4 20L20 4",
    },
    {
      act: () => (gallery.ready ? run(() => giveKey("")).then(() => cue("remove")) : onGalleryKey()),
      get label() {
        return gallery.ready ? "Remove" : "Enter";
      },
      name: "SteamGridDB key",
      get description() {
        return gallery.ready
          ? "Change artwork on a game's page offers covers, backgrounds and logos made by players"
          : "For covers, backgrounds and logos made by players, in Change artwork on a game's page. It is free";
      },
      value: () => (gallery.ready ? "Saved" : ""),
      // A key.
      icon: "M8.5 11a4 4 0 1 0 0 .01M12.5 11H21v4M17 11v3",
    },
    backupRow,
    {
      act: () => onRestore(),
      label: "Choose",
      name: "Restore a backup",
      description: "Puts one in place of what avalon has here. Addons are installed again by hand",
      // An arrow up out of a box.
      icon: "M12 14V3M8 7l4-4 4 4M4 14v6h16v-6",
    },
    reportRow,
  ];

  // Line icons on a 24 grid.
  const categories: Category[] = [
    {
      name: "Audio",
      // Headphones.
      icon: "M4 16v-4a8 8 0 0 1 16 0v4M4 15h3.5v6H4zM16.5 15H20v6h-3.5z",
      // The player's only while something fills it.
      get rows() {
        return [
          ...(sound.volume !== null ? [computerRow] : []),
          ...(sound.outputs.length > 0 ? [outputRow] : []),
          ...audioRows,
          ...(media.source ? [playerRow] : []),
        ];
      },
    },
    {
      name: "Display",
      // A screen on its stand.
      icon: "M3 4.5h18v12H3zM8 20.5h8M12 16.5v4",
      // The screen only where there is another to choose.
      get rows() {
        return [...displayRows, quietRow, graphicsRow, ...(canChooseScreen() ? [screenRow] : [])];
      },
    },
    {
      name: "Media",
      // A screen with a play sign.
      icon: "M2.5 5h19v14h-19zM10 8.8v6.4l5-3.2z",
      rows: mediaRows,
    },
    {
      name: "Feed",
      // Cards, one behind the other.
      icon: "M3 9.5h14v10H3zM6 9.5V6.5h14v10h-3M9 6.5V3.5h12",
      // Its kinds only while there is a feed to show them in.
      get rows() {
        return settings.feed ? [feedRow, ...feedKindRows] : [feedRow];
      },
    },
    {
      name: "Shelves",
      // Boxes side by side on a shelf.
      icon: "M3 20.5h18M4.5 20.5v-15h4.5v15M9 20.5v-11h4.5v11M13.5 20.5v-15H18v15",
      rows: [
        {
          key: "addCards",
          name: "Add card",
          description: "A + at the end of each shelf on Home, to put games on it right there",
          icon: "M6 3h12v18H6zM12 8.5v7M8.5 12h7",
        },
        {
          key: "compactShelves",
          name: "Compact shelves",
          description: "Boxes stand side by side, spines out, and the chosen one turns to you",
          // Spines, and one box out among them.
          icon: "M4 4v16M7 4v16M10 4h7v16h-7zM20 4v16",
        },
        {
          key: "libraryBoxes",
          name: "Themes in the Library",
          description: "Shelves with a theme stand in its boxes in the Library too",
          // A box seen from its side: a spine and a front.
          icon: "M9 4.5l9.5 -1.5v18L9 19.5zM9 4.5L5.5 3v18L9 19.5",
        },
      ],
    },
    {
      name: "Controls",
      // A D-pad.
      icon: "M9 3h6v6h6v6h-6v6H9v-6H3V9h6z",
      rows: [
        {
          act: () => onPair(),
          label: "Pair",
          name: "Pair a controller",
          description: "Over Bluetooth, with nothing but its own buttons",
          // Bluetooth's rune.
          icon: "M6.5 7.5l11 9L12 21V3l5.5 4.5-11 9",
        },
        {
          key: "vibration",
          name: "Vibration",
          description: "Light controller vibration as you move and choose",
          // A controller as it is (two grips, a pad and two buttons), shaking: an arc each side.
          icon: "M9 8h6c1.8 0 3 1.2 3.3 3l.8 4.6c.2 1.3-.7 2.4-2 2.4-.8 0-1.5-.5-1.8-1.2l-.7-.8H9.4l-.7.8c-.3.7-1 1.2-1.8 1.2-1.3 0-2.2-1.1-2-2.4l.8-4.6C6 9.2 7.2 8 9 8zM8.6 10.9v2.6M7.3 12.2h2.6M15.3 11.3h1v1h-1zM16.8 12.8h1v1h-1zM3.1 10.8q-.8 1.6 0 3.2M20.9 10.8q.8 1.6 0 3.2M1.6 9.6q-1.4 2.8 0 5.6M22.4 9.6q1.4 2.8 0 5.6",
        },
        {
          key: "padLight",
          name: "Controller light",
          description: "In the colour of the theme or the game. With two controllers, each player has their own",
          // A lamp and its rays.
          icon: "M9 18h6M10 21h4M12 6.5a5 5 0 0 0-3 9V18h6v-2.5a5 5 0 0 0-3-9zM12 1.5v2M4.2 4.7l1.4 1.4M19.8 4.7l-1.4 1.4M1.5 11.5h2M20.5 11.5h2",
        },
        {
          key: "fullPads",
          name: "Full PlayStation controller over Bluetooth",
          description: "Light, battery, vibration and touchpad with no cable. If an older game then does not see it, turn it off and on",
          // Four corners pulled out: all of it.
          icon: "M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5M9.5 12h5M12 9.5v5",
        },
        {
          key: "invertRotation",
          name: "Invert rotation",
          description: "Exploring the theme, the right stick turns and tilts the other way",
          icon: "M20 12a8 8 0 1 1-2.6-5.9M20 3.5v4h-4",
        },
      ],
    },
    {
      name: "System",
      // A chip with its pins.
      icon: "M7 7h10v10H7zM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4",
      get rows() {
        return __UPDATES__ && updates.renewable ? [updateRow, ...systemRows] : systemRows;
      },
    },
    ...(__ADDONS__
      ? [
          {
            name: "Addons",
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
  if (toUpdate) Object.assign(remembered, { category: categories.findIndex(({ name }) => name === "System"), row: 0, inRows: true });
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
  let manager = $state<{ handle: (action: Action) => void } | null>(null);
  let addonHints = $state<Hint[]>([]);
  const focusedRow = $derived(rows[index]);
  const themeIndex = $derived(THEMES.findIndex((theme) => theme.id === settings.theme));

  $effect(() => onAction(handle));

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
    if (key === "player") setVolume(next);
    else if (key === "volume") setTotalVolume(next);
    else setSetting(key, next);
    // A sound at the new level answers the step (music is heard as it changes).
    cue(null);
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
  <ScreenTitle place="settings" name="Settings" />
  <Hints
    hints={inRows && inAddons
      ? addonHints
      : !inRows
      ? [
          { button: "confirm", label: "Open" },
          { button: "back", label: "Back" },
        ]
      : [
          "volume" in focusedRow || "computer" in focusedRow
            ? { button: "move", label: "Volume" }
            : "theme" in focusedRow
              ? { button: "move", label: "Theme" }
              : { button: "confirm", label: "act" in focusedRow ? focusedRow.label : "open" in focusedRow ? "Open" : "Toggle" },
          { button: "back", label: "Back" },
        ]}
  />
</header>

<main class="settings">
  <ul class="categories">
    {#each categories as item, i (item.name)}
      <li class="category" class:chosen={category === i} class:focused={!inRows && category === i}>
        <div class="plate"></div>
        <svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={item.icon} /></svg>
        <span class="category-name">{item.name}</span>
      </li>
    {/each}
  </ul>

  <div class="pane" class:resting={!inRows}>
    {#key category}
      {#if inAddons && AddonManager}
        <div class="tab" in:arrive={{ leaving: false }} out:arrive={{ leaving: true }}>
          {#await AddonManager then Manager}
            <Manager bind:this={manager} {run} active={inRows} onHints={(hints) => (addonHints = hints)} onBack={leaveRows} />
          {/await}
        </div>
      {:else}
      <ul class="rows" style:--index={index} in:arrive={{ leaving: false }} out:arrive={{ leaving: true }}>
        {#each rows as row, i (`${i} ${row.name}`)}
          <li class="row" class:focused={inRows && index === i}>
            <div class="plate"></div>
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
                <span class="value">{level === 0 ? "Off" : `${Math.round(level * 100)}%`}</span>
                <div class="track"><div class="fill" style:transform="scaleX({level})"></div></div>
              </div>
            {:else if "theme" in row}
              <!-- The themes as small squares of their own light, the chosen one raised and ringed. -->
              <div class="control" role="radiogroup" aria-label={row.name}>
                <span class="value">{THEMES[themeIndex].name}</span>
                <div class="swatches">
                  {#each THEMES as theme, t (theme.id)}
                    <span
                      class="swatch"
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
    gap: 1.2vh;
    flex: none;
    width: 30vh;
  }

  .category {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2vh;
    height: 7.4vh;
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
    transition:
      opacity var(--motion-micro) var(--ease-out),
      outline-color var(--motion-micro) var(--ease-out);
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
    transform: translateY(calc(max(var(--index) - 4, 0) * -12.2vh));
    transition: transform var(--motion-element) var(--ease-out);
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

  /* A row's (or the chosen category's) surface and outline. */
  .plate {
    position: absolute;
    inset: 0;
    background: rgb(255 255 255 / 0.06);
    outline: 0.35vh solid transparent;
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  .focused .plate {
    outline-color: var(--accent);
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
