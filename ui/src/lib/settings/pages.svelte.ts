// What Settings is made of: seven categories, their rows in groups, and what is
// set inside a row on a page of its own (the screensaver, a list to choose
// from). Only what there is and how it is set; views/Settings.svelte shows it
// and goes through it.
//
// A new setting is one more row here. What only matters because of another
// setting belongs on that one's page, never under it.

import { saverName, savers, saverThere } from "../../savers/brought.svelte";
import { canHear } from "../../savers/music/sound";
import { cue, play } from "../audio";
import { saveBackup } from "../backup";
import { saveReport } from "../failures";
import { feed } from "../feed.svelte";
import { openSongsFolder } from "../gameMusic/index.svelte";
import { gallery, giveKey } from "../gallery.svelte";
import { TOUCH_PLACES } from "../input";
import { language, LANGUAGES, say, type Language } from "../lang";
import { setTotalVolume, setVolume } from "../media.svelte";
import { KIND, KINDS } from "../media/kinds";
import type { Kind } from "../media/library.svelte";
import { phones } from "../phone.svelte";
import { QUIET_AFTER, rest, songsShow } from "../quiet.svelte";
import { canChooseScreen, chosenIsThere, readScreens, screenName, screens } from "../screens.svelte";
import { setSetting, settings, SONG_PICTURES, type Settings } from "../settings.svelte";
import { HOUSE } from "../shapes";
import { chooseOutput, outputName, readSound, setComputerVolume, sound } from "../sound.svelte";
import type { Screen } from "../types";
import { lookForUpdate, updates } from "../updates.svelte";

type KeysOf<T> = { [K in keyof Settings]: Settings[K] extends T ? K : never }[keyof Settings];

export type Row = {
  /** Its own on its page: Settings remembers by it where it was. */
  id: string;
  name: string;
  /** Said at the foot of the screen while it is chosen; only what the name does not say. */
  about?: string;
  /** Line icon on a 24 grid; only the rows of a category have one. */
  icon?: string;
  /** What it is set to. */
  value?: string;
} & (
  | { toggle: KeysOf<boolean> }
  /** A switch of one thing in a list of them. */
  | { on: boolean; flip: () => void }
  /** Left and right, or a finger, from 0 to 1. */
  | { level: number; steps: number; set: (level: number) => void }
  | { theme: true }
  /** Goes further in. */
  | { page: Page }
  /** One of a list: chosen, it goes back out. */
  | { pick: () => void; picked: boolean }
  /** Opens a screen of its own. */
  | { open: () => void }
  | { act: () => void; label: string }
);

export interface Page {
  name: string;
  /** In groups, set a little apart. */
  rows: () => Row[][];
  /** Asked as it opens: what it shows may have changed elsewhere. */
  ask?: () => Promise<unknown>;
}

export interface Category extends Page {
  id: string;
  icon: string;
  /** It has no rows of its own: the addon manager stands in their place. */
  addons?: true;
}

/** What is done outside of Settings. */
export interface Does {
  /** Opens the hidden games, where they can be shown again. */
  onHiddenGames: () => void;
  /** Opens the folders of a part of Media, and what the user hid in it. */
  onMediaFolders: (kind: Kind) => void;
  onHiddenMedia: () => void;
  /** Goes to another screen; null: the main one. */
  onScreen: (screen: Screen | null) => void;
  /** Looks for controllers to pair. */
  onPair: () => void;
  onPhone: () => void;
  /** Opens the light of the controllers. */
  onPadLight: () => void;
  /** Goes to what each controller has of its own. */
  onControllers: () => void;
  /** Speaks another language. */
  onLanguage: (language: Language) => void;
  /** Asks for the key of SteamGridDB. */
  onGalleryKey: () => void;
  /** Lets the user pick a backup, and asks before it is put back. */
  onRestore: () => void;
  /** Installs the new version there is. */
  onUpdate: () => void;
  /** Runs a task, showing its error if it fails. */
  run: (task: () => Promise<unknown>) => Promise<void>;
}

const onOff = (on: boolean) => (on ? say.common.on : say.common.off);

/** Those of a list that are on, by name. */
const listed = (names: (string | false)[]) => names.filter(Boolean).join(", ");

/** A row that opens a list to choose one from. */
function choice<T>(row: Pick<Row, "id" | "name" | "about" | "icon">, all: () => readonly T[], named: (one: T) => string, chosen: () => T, choose: (one: T) => void, ask?: () => Promise<unknown>): Row {
  const rows = () => [all().map((one, i) => ({ id: `${i}`, name: named(one), picked: one === chosen(), pick: () => choose(one) }))];
  return { ...row, value: named(chosen()), page: { name: row.name, rows, ask } };
}

/** One of avalon's own volumes. */
function volume(key: KeysOf<number>, row: Pick<Row, "name" | "about" | "icon">): Row {
  const set = (level: number) => {
    if (key === "player") return setVolume(level);
    if (key === "volume") setTotalVolume(level);
    else setSetting(key, level);
    // A sound at the new level answers, once it has reached the audio engine (music is heard as it changes).
    if (key !== "ambient") setTimeout(() => play("move"));
  };
  return { id: key, level: settings[key], steps: 10, set, ...row };
}

export function settingsPages(does: Does): Category[] {
  const words = say.settings;
  /** The files saved just now. */
  let report = $state<string | null>(null);
  let backup = $state<string | null>(null);
  let saving = false;

  /** Saves something on the desktop; once more only when that is done. */
  const save = (task: () => Promise<void>) => () => {
    if (saving) return;
    saving = true;
    does.run(async () => {
      await task();
      cue("add");
    }).finally(() => (saving = false));
  };

  const screensaver: Page = {
    name: words.quiet.name,
    rows: () => [
      [
        choice(
          { id: "after", name: words.quiet.start, about: words.quiet.about },
          () => QUIET_AFTER,
          (minutes) => (minutes ? words.quiet.minutes(minutes) : say.common.off),
          () => settings.quietAfter,
          (minutes) => setSetting("quietAfter", minutes),
        ),
        // Chosen, it shows itself at once, until something is touched.
        choice(
          { id: "saver", name: words.saver.name },
          savers,
          saverName,
          () => saverThere(settings.saver),
          (one) => {
            setSetting("saver", one);
            rest(saverThere(one));
          },
        ),
        ...(canHear
          ? [
              choice(
                { id: "songs", name: words.songPicture.name, about: words.songPicture.about },
                () => SONG_PICTURES,
                (one) => words.songPicture.names[one],
                () => settings.songPicture,
                (one) => {
                  setSetting("songPicture", one);
                  if (songsShow() || (settings.saver === "music" && one !== "none")) rest("music");
                },
              ),
            ]
          : []),
      ],
    ],
  };

  const gameMusic: Page = {
    name: say.gameMusic.name,
    // How it plays only while it does.
    rows: () => [
      [{ id: "on", toggle: "gameMusic", name: say.gameMusic.name }],
      ...(settings.gameMusic
        ? ([
            [{ id: "folder", act: () => does.run(openSongsFolder), label: say.common.open, ...say.gameMusic.folder }],
            [
              { id: "themes", toggle: "gameMusicTheme", ...say.gameMusic.themes },
              { id: "soundtrack", toggle: "gameMusicSoundtrack", ...say.gameMusic.soundtrack },
              { id: "userTracks", toggle: "gameMusicUserTracks", ...say.gameMusic.userTracks },
              { id: "shuffle", toggle: "gameMusicShuffle", ...say.gameMusic.shuffle },
            ],
            [{ id: "corner", toggle: "gameMusicCorner", ...say.gameMusic.corner }],
          ] satisfies Row[][])
        : []),
    ],
  };

  const feedPage: Page = {
    name: words.feed.name,
    // Its kinds only while there is a feed to show them in.
    rows: () => [
      [{ id: "on", toggle: "feed", name: words.feed.name }],
      ...(settings.feed
        ? ([
            [
              { id: "wishlist", toggle: "feedWishlist", name: words.feedWishlist.name, about: feed.wishes === 0 ? words.feedWishlist.closed : words.feedWishlist.about },
              { id: "milestones", toggle: "feedMilestones", ...words.feedMilestones },
              { id: "memories", toggle: "feedMemories", ...words.feedMemories },
              { id: "almost", toggle: "feedAlmost", ...words.feedAlmost },
              { id: "updates", toggle: "feedUpdates", ...words.feedUpdates },
              { id: "week", toggle: "feedWeek", ...words.feedWeek },
              { id: "series", toggle: "feedSeries", ...words.feedSeries },
            ],
          ] satisfies Row[][])
        : []),
    ],
  };

  const playerPage: Page = {
    name: words.playerOnHome.name,
    // The house in the player's card, in the View menu, turns the same two.
    rows: () => [
      [
        { id: "own", toggle: "playerOnHome", name: words.playerOnHome.own },
        { id: "games", toggle: "gameMusicOnHome", name: say.gameMusic.name },
      ],
    ],
  };

  const touchpad: Page = {
    name: words.touchpad.name,
    rows: () => [
      TOUCH_PLACES.map((place) => {
        const on = settings.touchpad.includes(place);
        const flip = () => setSetting("touchpad", TOUCH_PLACES.filter((one) => (one === place ? !on : settings.touchpad.includes(one))));
        return { id: place, on, flip, name: words.touchpad.places[place], about: words.touchpad.about };
      }),
    ],
  };

  const display = (): Row[][] => [
    [
      // A sphere half in light, half in shade.
      { id: "theme", theme: true, ...words.theme, icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 3v18M12 7.5h7.6M12 12h9M12 16.5h7.6" },
      choice(
        // A graphics card: its fan, and the edge it is plugged in by.
        { id: "graphics", name: words.graphics.name, about: words.graphics.about, icon: "M3 6h18v10H3zM6 16v3h7v-3M9 8.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M14.5 9h3.5M14.5 13h3.5" },
        () => ["high", "low"] as const,
        (one) => (one === "low" ? words.graphics.isLow : words.graphics.isHigh),
        () => (settings.graphics === "low" ? "low" : "high"),
        (one) => setSetting("graphics", one),
      ),
      // Only where there is another to choose.
      ...(canChooseScreen()
        ? [
            choice<Screen | null>(
              {
                id: "screen",
                name: words.screen.name,
                about: !screens.chosen ? words.screen.none : chosenIsThere() ? words.screen.there : words.screen.gone,
                // A TV on its two feet.
                icon: "M3 5h18v12H3zM7.5 17L6 20M16.5 17l1.5 3",
              },
              () => [null, ...screens.connected],
              (screen) => (screen ? screenName(screen) : say.asked.mainScreen),
              () => screens.connected.find(({ id }) => id === screens.chosen?.id) ?? screens.chosen,
              does.onScreen,
              readScreens,
            ),
          ]
        : []),
    ],
    [
      {
        id: "screensaver",
        page: screensaver,
        name: words.quiet.name,
        value: settings.quietAfter ? words.quiet.after(settings.quietAfter) : say.common.off,
        // The moon, and a star beside it.
        icon: "M19.5 14.5A8.5 8.5 0 1 1 10 4a7 7 0 0 0 9.5 10.5zM17 3.5v5M14.5 6h5",
      },
    ],
  ];

  const audio = (): Row[][] => [
    // The computer's own, above avalon's: each where the system lets it be set.
    [
      ...(sound.volume !== null
        ? [
            {
              id: "computer",
              level: sound.volume,
              // Finer than avalon's own: how loud half of it is depends on what it comes out of.
              steps: 20,
              set: (level: number) =>
                void does.run(async () => {
                  await setComputerVolume(level);
                  play("move");
                }),
              ...words.computer,
              // A loudspeaker: its box, a small cone and a large one.
              icon: "M6 3h12v18H6zM12 5.8a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2M12 11.2a3.6 3.6 0 1 0 0 7.2 3.6 3.6 0 0 0 0-7.2",
            },
          ]
        : []),
      ...(sound.outputs.length > 0
        ? [
            choice(
              // A plug on its cable.
              { id: "output", name: words.output.name, icon: "M8.5 3v5M15.5 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v4" },
              () => sound.outputs.map(({ id }) => id as string | null),
              (one) => sound.outputs.find(({ id }) => id === one)?.name ?? outputName(),
              () => sound.chosen,
              // Heard from the new one, once it is in use.
              (id) => id !== null && void does.run(() => chooseOutput(id)).then(() => cue("add")),
              readSound,
            ),
          ]
        : []),
    ],
    [
      // A dial: its mark, and the scale around it.
      volume("volume", { ...words.total, icon: "M12 7a6 6 0 1 0 0 12 6 6 0 0 0 0-12zM12 13l3-3.6M4.2 17.5A9 9 0 1 1 19.8 17.5" }),
      volume("sounds", { ...words.sounds, icon: "M4 9h4l5-4v14l-5-4H4zM16.5 9a4 4 0 0 1 0 6M19 6.5a7.5 7.5 0 0 1 0 11" }),
      volume("ambient", { ...words.ambient, icon: "M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z" }),
      // A record.
      volume("player", { ...words.player, icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M12 6a6 6 0 0 1 6 6" }),
    ],
    [
      {
        id: "gameMusic",
        page: gameMusic,
        name: say.gameMusic.name,
        about: say.gameMusic.about,
        value: onOff(settings.gameMusic),
        // A game's box with a note on it.
        icon: "M5 3h14v18H5zM10.5 15.5V8.5l5-1.2v6.7M10.5 15.5a1.6 1.6 0 1 1-3.2 0 1.6 1.6 0 0 1 3.2 0zM15.5 14a1.6 1.6 0 1 1-3.2 0 1.6 1.6 0 0 1 3.2 0z",
      },
    ],
  ];

  const home = (): Row[][] => [
    [
      // A row, and the cards that look in under it.
      { id: "feed", page: feedPage, ...words.feed, value: onOff(settings.feed), icon: "M3 4h18v9H3zM3 20v-3.5h8V20M13 20v-3.5h8V20" },
      // The house of the Home tile with a note in it.
      {
        id: "player",
        page: playerPage,
        name: words.playerOnHome.name,
        about: words.playerOnHome.about,
        value: listed([settings.playerOnHome && words.playerOnHome.own, settings.gameMusicOnHome && say.gameMusic.name]) || say.common.off,
        icon: `${HOUSE}M13 15.8V9.8l2.4 1M13 15.8a1.7 1.7 0 1 1-3.4 0 1.7 1.7 0 0 1 3.4 0z`,
      },
      // The cup on its cube.
      { id: "trophies", toggle: "trophiesOnHome", ...words.trophiesOnHome, icon: "M3 3h18v18H3zM8.5 7.5h7v2c0 2-1.4 3.3-2.9 3.6v2.2h2V17H9.4v-1.7h2v-2.2C9.9 12.8 8.5 11.5 8.5 9.5z" },
    ],
    [
      // Spines, and one box out among them.
      { id: "compact", toggle: "compactShelves", ...words.compact, icon: "M4 4v16M7 4v16M10 4h7v16h-7zM20 4v16" },
      // A box seen from its side: a spine and a front.
      { id: "boxes", toggle: "libraryBoxes", ...words.boxes, icon: "M9 4.5l9.5 -1.5v18L9 19.5zM9 4.5L5.5 3v18L9 19.5" },
      { id: "addCards", toggle: "addCards", ...words.addCards, icon: "M6 3h12v18H6zM12 8.5v7M8.5 12h7" },
    ],
    [
      { id: "hidden", open: does.onHiddenGames, name: words.hiddenGames.name, icon: "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M4 20L20 4" },
      {
        id: "gallery",
        act: () => (gallery.ready ? does.run(() => giveKey("")).then(() => cue("remove")) : does.onGalleryKey()),
        label: gallery.ready ? words.galleryKey.remove : words.galleryKey.enter,
        name: words.galleryKey.name,
        about: gallery.ready ? words.galleryKey.have : words.galleryKey.none,
        value: gallery.ready ? words.saved : words.none,
        // A key.
        icon: "M8.5 11a4 4 0 1 0 0 .01M12.5 11H21v4M17 11v3",
      },
    ],
  ];

  const media = (): Row[][] => [
    KINDS.map((kind) => ({ id: kind, open: () => does.onMediaFolders(kind), name: KIND[kind].folders, icon: KIND[kind].icon })),
    [
      // An eye, crossed out.
      { id: "hidden", open: does.onHiddenMedia, name: words.hiddenMedia.name, icon: "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M4 20L20 4" },
      // The globe.
      { id: "details", toggle: "mediaDetails", ...words.details, icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c2.6 2.5 3.9 5.5 3.9 9s-1.3 6.5-3.9 9c-2.6-2.5-3.9-5.5-3.9-9s1.3-6.5 3.9-9z" },
    ],
    // A television on its stand, playing.
    [{ id: "youtubeTv", toggle: "youtubeTv", ...words.youtubeTv, icon: "M3 5h18v12H3zM8.5 20.5h7M12 17v3.5M10.3 8.6v4.8l4-2.4z" }],
  ];

  const controls = (): Row[][] => [
    [
      // A name tag in a frame's corners.
      { id: "controllers", open: does.onControllers, ...words.controllers, icon: "M3 8V4h4M17 4h4v4M21 16v4h-4M7 20H3v-4M8 10h8M8 14h5" },
      // Bluetooth's rune.
      { id: "pair", open: does.onPair, ...words.pairing, icon: "M6.5 7.5l11 9L12 21V3l5.5 4.5-11 9" },
      {
        id: "phone",
        open: does.onPhone,
        value: phones.all.length > 0 ? phones.all.map(({ name }) => name).join(", ") : onOff(phones.on),
        ...words.phone,
        // A phone, and what it sends.
        icon: "M4 2.5h9v19H4zM7.500 18.500h2M16.500 9.500q1.500 2.500 0 5M19.500 7.500q2.700 4.500 0 9",
      },
    ],
    [
      // A controller as it is (two grips, a pad and two buttons), shaking: an arc each side.
      { id: "vibration", toggle: "vibration", ...words.vibration, icon: "M9 8h6c1.8 0 3 1.2 3.3 3l.8 4.6c.2 1.3-.7 2.4-2 2.4-.8 0-1.5-.5-1.8-1.2l-.7-.8H9.4l-.7.8c-.3.7-1 1.2-1.8 1.2-1.3 0-2.2-1.1-2-2.4l.8-4.6C6 9.2 7.2 8 9 8zM8.6 10.9v2.6M7.3 12.2h2.6M15.3 11.3h1v1h-1zM16.8 12.8h1v1h-1zM3.1 10.8q-.8 1.6 0 3.2M20.9 10.8q.8 1.6 0 3.2M1.6 9.6q-1.4 2.8 0 5.6M22.4 9.6q1.4 2.8 0 5.6" },
      {
        id: "touchpad",
        page: touchpad,
        name: words.touchpad.name,
        about: words.touchpad.about,
        value: listed(TOUCH_PLACES.map((place) => settings.touchpad.includes(place) && words.touchpad.places[place])) || words.touchpad.nowhere,
        // A touchpad, with its two buttons.
        icon: "M3 5h18v14H3zM3 15h18M12 15v4",
      },
      {
        id: "light",
        open: does.onPadLight,
        value: say.padLight.ways[!settings.padLight ? "off" : settings.padOwn ? "own" : "auto"],
        ...words.light,
        // A lamp and its rays.
        icon: "M9 18h6M10 21h4M12 6.5a5 5 0 0 0-3 9V18h6v-2.5a5 5 0 0 0-3-9zM12 1.5v2M4.2 4.7l1.4 1.4M19.8 4.7l-1.4 1.4M1.5 11.5h2M20.5 11.5h2",
      },
      // A percent sign.
      { id: "percent", toggle: "padPercent", ...words.padPercent, icon: "M19 5L5 19M7.5 4.5a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM16.5 13.5a3 3 0 1 0 0 6 3 3 0 0 0 0-6z" },
      { id: "invert", toggle: "invertRotation", ...words.invert, icon: "M20 12a8 8 0 1 1-2.6-5.9M20 3.5v4h-4" },
    ],
    // Four corners pulled out: all of it.
    [{ id: "full", toggle: "fullPads", ...words.fullPads, icon: "M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5M9.5 12h5M12 9.5v5" }],
  ];

  const lookOrInstall = () => {
    if (updates.doing === "looking" || updates.doing === "getting") return cue("bump");
    if (updates.found) return does.onUpdate();
    cue("add");
    does.run(lookForUpdate);
  };
  const about = () => {
    if (updates.doing === "getting") return words.update.getting;
    if (updates.found) return words.update.have;
    return updates.doing === "looked" ? words.update.newest : undefined;
  };

  const system = (): Row[][] => [
    // Which one this is; where avalon looks for new ones itself, also that.
    updates.own
      ? [
          {
            id: "version",
            name: updates.found ? words.update.here(updates.found) : words.update.name,
            about: about(),
            value: updates.doing === "getting" ? `${updates.percent}%` : updates.doing === "looking" ? words.update.looking : updates.own,
            // Round and round.
            icon: "M20 12a8 8 0 0 1-14.3 4.9M4 12a8 8 0 0 1 14.3-4.9M18.5 3v4.5H14M5.5 21v-4.5H10",
            act: __UPDATES__ && updates.renewable ? lookOrInstall : () => cue("bump"),
            label: __UPDATES__ && updates.renewable ? (updates.found ? words.update.install : words.update.look) : "",
          },
        ]
      : [],
    [
      choice(
        // Two who speak: a speech bubble with an A in it.
        { id: "language", name: words.language.name, icon: "M3.5 4h17v12.5H11L6.5 20.5v-4h-3zM9 13l3-7 3 7M10 10.8h4" },
        () => Object.keys(LANGUAGES) as Language[],
        (one) => LANGUAGES[one],
        () => language,
        (one) => one !== language && does.onLanguage(one),
      ),
      { id: "clock", toggle: "clock24", ...words.clock, icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3.5 2" },
    ],
    [
      {
        id: "backup",
        act: save(async () => void (backup = await saveBackup())),
        label: say.common.save,
        name: words.backup.name,
        about: backup ? words.onDesktop(backup) : words.backup.about,
        value: backup ? words.saved : undefined,
        // An arrow down into a box.
        icon: "M12 3v11M8 10l4 4 4-4M4 14v6h16v-6",
      },
      // An arrow up out of a box.
      { id: "restore", act: does.onRestore, label: say.common.choose, ...words.restore, icon: "M12 14V3M8 7l4-4 4 4M4 14v6h16v-6" },
      {
        id: "report",
        act: save(async () => void (report = await saveReport())),
        label: say.common.save,
        name: words.report.name,
        about: report ? words.onDesktop(report) : words.report.about,
        value: report ? words.saved : undefined,
        // A page with an exclamation mark.
        icon: "M5 3h9.5L19 7.5V21H5zM14.5 3v4.5H19M12 10.5v4.5M12 16.6v1.4",
      },
    ],
  ];

  return [
    // A screen on its stand.
    { id: "display", name: words.display, icon: "M3 4.5h18v12H3zM8 20.5h8M12 16.5v4", rows: display },
    // Headphones.
    { id: "audio", name: words.audio, icon: "M4 16v-4a8 8 0 0 1 16 0v4M4 15h3.5v6H4zM16.5 15H20v6h-3.5z", rows: audio },
    { id: "home", name: words.homeTab, icon: HOUSE, rows: home },
    // A screen with a play sign.
    { id: "media", name: say.places.media, icon: "M2.5 5h19v14h-19zM10 8.8v6.4l5-3.2z", rows: media },
    // A D-pad.
    { id: "controls", name: words.controls, icon: "M9 3h6v6h6v6h-6v6H9v-6H3V9h6z", rows: controls },
    // A chip with its pins.
    { id: "system", name: words.system, icon: "M7 7h10v10H7zM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4", rows: system },
    // A puzzle piece, as beside the addons' title. Only in editions with addons.
    ...(__ADDONS__ ? [{ id: "addons", name: words.addons, icon: "M4 6.8h3.9a2.6 2.6 0 0 1 5.2 0H17v3.9a2.6 2.6 0 0 1 0 5.2v3.9h-3.9a2.6 2.6 0 0 0-5.2 0H4v-3.9a2.6 2.6 0 0 0 0-5.2z", rows: () => [], addons: true as const }] : []),
  ];
}
