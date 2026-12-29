<script lang="ts">
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { api } from "../api";
  import { cue, setMasterVolume, setVolumes } from "../audio";
  import Hints from "../components/Hints.svelte";
  import Pointer from "../components/Pointer.svelte";
  import Menu, { type MenuOption } from "../components/Menu.svelte";
  import ViewMenu from "../components/ViewMenu.svelte";
  import { sendErrand, type Errand } from "../errand";
  import { clock as clockOf } from "../format";
  import { onAction, onContinue, onMedia, onMenu, startInput, takeTouch, type Action, type Pointing } from "../input";
  import { explain, say } from "../lang";
  import { gainOf, levelOf, rounded, stepped } from "../loudness";
  import { clock } from "../media.svelte";
  import ViewPanel, { type Choice } from "../media/ViewPanel.svelte";
  import { duration } from "../motion";
  import { askPlayer, playingOf, sharePhone } from "../phone.svelte";
  import type { Ask } from "../phoneTalk";
  import { SIGNS, type Player } from "../players.svelte";
  import { settings } from "../settings.svelte";
  import { film, languageOf, trackName, type FilmState, type Picture, type Programme, type Start, type Tracks } from "./film";

  // avalon's window over a film (src-tauri/src/film). Only the film is seen
  // until something is pressed: then its name is on top and its timeline along
  // the foot for a moment, and while it is paused.
  //
  // A or X pauses, left and right go ten seconds back and on, the bumpers a
  // minute, up and down are the volume, Y goes through the subtitles, the menu
  // button has the rest. On the touchpad a finger goes along the film, or up and
  // down for the volume, and pressing it pauses. While the titles of a series go, A skips them. B leaves; the film goes on from there the next time.

  const SEEK_S = 10;
  const FAR_S = 60;
  const SUBTITLE_STEP_S = 0.25;
  const SOUND_STEP_S = 0.05;
  const SPEEDS = [0.5, 0.75, 1, 1.25, 1.5, 2];
  const PICTURES: Picture[] = ["whole", "fill", "stretch"];
  const PICTURE_NAMES: Record<Picture, string> = say.film.pictures;
  /** How large subtitles are, in percent. */
  const TEXT_SIZES = [75, 100, 130, 165];
  const TEXT_SIZE_NAMES = say.film.textSizes;
  /** Gone through quickly, only the last size is shown: the film stops for a blink each time. */
  const TEXT_RESTS_MS = 450;
  /** For this long from its beginning the film's own choice of tracks gives way to the user's. */
  const SETTLES_MS = 4000;
  const BAR_MS = 3500;
  const NOTE_MS = 2500;
  /** Held, a seek is told to the engine this often; it shows at once. */
  const SEEK_EVERY_MS = 220;
  /** After this the engine's own word counts again. */
  const SEEK_SETTLES_MS = 900;
  /** A file that says nothing for this long is not going to. */
  const GIVE_UP_MS = 20_000;
  const NEXT_AFTER_S = 8;
  /** So long the way past the titles is offered by itself; after that, whenever the timeline is seen. */
  const OFFERED_S = 12;
  /** Titles with less left than this are not worth a button. */
  const WORTH_S = 3;

  /** This window's own, so it never writes over avalon's settings. */
  const VOLUME_KEY = "avalon.film.volume";
  /** Until 2026-12-29 what VLC was told, which cubes it. */
  const OLD_VOLUME_KEY = "avalon.film";
  let volume = $state(readVolume());

  function readVolume(): number {
    const saved = Number.parseFloat(localStorage.getItem(VOLUME_KEY) ?? "");
    if (saved >= 0 && saved <= 1) return saved;
    const old = Number.parseFloat(localStorage.getItem(OLD_VOLUME_KEY) ?? "");
    return old >= 0 && old <= 1 ? rounded(levelOf(old ** 3)) : 1;
  }

  const loud = () => gainOf(volume) * gainOf(settings.volume);

  // What the user likes, for every film.
  const LIKES_KEY = "avalon.film.likes";
  interface Likes {
    picture: Picture;
    /** An index into the sizes. */
    text: number;
    ground: boolean;
    /** The languages last chosen; "" for no subtitles, null while none was. */
    audio: string | null;
    subtitles: string | null;
    /** The next episode comes by itself. */
    goesOn: boolean;
  }
  const likes = $state<Likes>(readLikes());

  function readLikes(): Likes {
    const usual: Likes = { picture: "whole", text: 1, ground: false, audio: null, subtitles: null, goesOn: true };
    try {
      const saved = { ...usual, ...JSON.parse(localStorage.getItem(LIKES_KEY) ?? "{}") };
      return PICTURES.includes(saved.picture) && TEXT_SIZES[saved.text] ? saved : usual;
    } catch {
      return usual;
    }
  }

  function like(change: Partial<Likes>) {
    Object.assign(likes, change);
    localStorage.setItem(LIKES_KEY, JSON.stringify(likes));
  }

  /** The window covers everything: going in, and going out. */
  let covered = $state(false);
  let leaving = $state(false);
  /** Which opening this is: what is left of an earlier one does nothing. */
  let opening = 0;
  let programme = $state.raw<Programme | null>(null);
  let at = $state(0);
  let told = $state.raw<FilmState | null>(null);
  let bar = $state(false);
  let loudness = $state(false);
  let menu = $state<"main" | "audio" | "subtitles" | null>(null);
  /** avalon's left menu, over whatever else is open. */
  let left = $state(false);
  /** The panel with how it looks and sounds. */
  let adjusting = $state(false);
  let speed = $state(1);
  /** In seconds later. */
  let subtitlesLater = $state(0);
  let soundLater = $state(0);
  let subtitled = $state(false);
  let note = $state<string | null>(null);
  /** The film is over: the next one comes in this many seconds. */
  let coming = $state<number | null>(null);
  /** Where a seek is going, until the engine is there. */
  let target = $state<number | null>(null);
  let now = $state(Date.now());
  /** Where this episode's titles are, if avalon has found them. */
  let titles = $state.raw<{ from: number; to: number } | null>(null);

  const showing = $derived(programme?.films[at] ?? null);
  const next = $derived(programme?.films[at + 1] ?? null);
  const paused = $derived(told?.phase === "paused");
  const position = $derived(target ?? told?.position ?? 0);
  const length = $derived(told?.duration ?? 0);
  const barShows = $derived((bar || paused) && !covered && coming === null && menu === null && !left && !adjusting);
  const inTitles = $derived(titles !== null && position >= titles.from && position < titles.to - WORTH_S && titles.to < length / 2);
  const skips = $derived(
    inTitles && !paused && !covered && !leaving && coming === null && menu === null && !left && !adjusting && (bar || position < titles!.from + OFFERED_S),
  );

  const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

  async function open(asked: Programme) {
    leaving = false;
    programme = asked;
    at = asked.at;
    speed = 1;
    covered = true;
    await wait(duration.screen);
    begin(asked.anew);
  }

  /** The film at `at`, behind the cover. */
  async function begin(anew: boolean) {
    const mine = ++opening;
    const { path } = programme!.films[at];
    told = target = coming = menu = null;
    adjusting = subtitled = resting = false;
    began = 0;
    subtitlesLater = soundLater = 0;
    wanted = liked;
    titles = null;
    film.titles(path).then(
      (found) => mine === opening && (titles = found),
      () => {},
    );
    try {
      await film.begin(path, start(anew, null));
    } catch (cause) {
      if (mine === opening) giveUp(explain(cause));
      return;
    }
    setTimeout(() => mine === opening && covered && giveUp(say.film.doesNotPlay), GIVE_UP_MS);
  }

  const start = (anew: boolean, from: number | null): Start => ({
    anew,
    from,
    volume: loud(),
    subtitles: { size: TEXT_SIZES[likes.text], ground: likes.ground },
  });

  // The tracks the user wants, looked for in what the film turns out to have.
  type Wish = (tracks: Tracks) => number | undefined;
  const inLanguage =
    (language: string | null): Wish =>
    ({ chosen, all }) => {
      if (language === null) return undefined;
      if (language === "") return -1;
      // Subtitles beside the film say no language, and are there because the user put them there.
      const now = all.find(({ id }) => id === chosen);
      return now && !languageOf(now.name) ? undefined : all.find(({ name }) => languageOf(name) === language)?.id;
    };
  const liked = () => ({ audio: inLanguage(likes.audio), subtitles: inLanguage(likes.subtitles) });
  let wanted: (() => { audio: Wish; subtitles: Wish }) | null = null;
  /** When it began to play; 0 before that. */
  let began = 0;
  /** It was paused when it was made again. */
  let resting = false;

  /** The engine forgets with every film: it is told again. */
  function settle(state: FilmState) {
    if (state.phase !== "playing") return;
    if (!began) {
      began = Date.now();
      film.control({ kind: "picture", value: likes.picture });
      if (speed !== 1) film.control({ kind: "speed", value: speed });
      if (subtitlesLater) film.control({ kind: "subtitleDelay", value: subtitlesLater });
      if (soundLater) film.control({ kind: "audioDelay", value: soundLater });
      if (resting) film.control({ kind: "pause", value: true });
      resting = false;
    }
    if (!wanted) return;
    if (Date.now() - began > SETTLES_MS) return void (wanted = null);
    const wishes = wanted();
    for (const kind of ["audio", "subtitles"] as const) {
      const id = wishes[kind](state[kind]);
      if (id !== undefined && id !== state[kind].chosen && state[kind].all.length > 0) film.control({ kind, value: id });
    }
  }

  /** How subtitles look is told to the engine only when it is made: it is made again, where the film is. */
  let making = 0;
  function makeAgain() {
    clearTimeout(making);
    const mine = opening;
    making = window.setTimeout(async () => {
      if (mine !== opening || !told || !showing) return;
      const { audio, subtitles } = told;
      resting = paused;
      wanted = () => ({ audio: () => audio.chosen, subtitles: () => subtitles.chosen });
      began = 0;
      await film.begin(showing.path, start(false, position)).catch((cause) => giveUp(explain(cause)));
    }, TEXT_RESTS_MS);
  }

  async function giveUp(why: string) {
    note = why;
    await wait(NOTE_MS);
    leave();
  }

  /** `errand`: what avalon does then, still unseen. */
  async function leave(errand?: Errand) {
    if (leaving) return;
    leaving = true;
    const mine = ++opening;
    cue("leave");
    menu = coming = null;
    left = false;
    covered = true;
    await wait(duration.screen);
    await film.end();
    if (errand) sendErrand(errand);
    told = null;
    covered = false;
    await wait(duration.screen);
    // Asked for another meanwhile: it stays.
    if (mine === opening) await film.hide();
  }

  async function goTo(index: number) {
    covered = true;
    coming = null;
    await wait(duration.screen);
    at = index;
    // One already seen is seen from its beginning again.
    begin(false);
  }

  function hear(state: FilmState) {
    if (leaving || state.path !== showing?.path) return;
    // Made again: until it plays, what was known holds.
    if (told && state.phase === "opening") return;
    settle(state);
    told = state;
    subtitled ||= state.subtitles.all.length > 0;
    if (covered && state.phase === "playing") {
      covered = false;
      showBar();
    }
    if (state.phase === "failed") giveUp(say.film.doesNotPlay);
    if (state.phase === "ended") {
      if (next) coming = NEXT_AFTER_S;
      else leave();
    }
  }

  $effect(() => {
    if (coming === null || !likes.goesOn) return;
    if (coming <= 0) return void goTo(at + 1);
    const tick = setTimeout(() => coming !== null && coming--, 1000);
    return () => clearTimeout(tick);
  });

  $effect(() => {
    if (!note) return;
    const gone = setTimeout(() => (note = null), NOTE_MS);
    return () => clearTimeout(gone);
  });

  let hideBar = 0;
  function showBar() {
    bar = true;
    now = Date.now();
    clearTimeout(hideBar);
    hideBar = window.setTimeout(() => (bar = false), BAR_MS);
  }

  function toggle() {
    if (!told) return;
    showBar();
    film.control({ kind: "pause", value: !paused });
  }

  let seeking = 0;
  let settling = 0;
  function seek(by: number) {
    if (!length) return cue("bump");
    showBar();
    target = Math.min(Math.max(position + by, 0), Math.max(length - 2, 0));
    if (!seeking) {
      seeking = window.setTimeout(() => {
        seeking = 0;
        if (target !== null) film.control({ kind: "seek", value: target });
      }, SEEK_EVERY_MS);
    }
    clearTimeout(settling);
    settling = window.setTimeout(() => (target = null), SEEK_EVERY_MS + SEEK_SETTLES_MS);
  }

  /** Past the titles. */
  function skip() {
    if (titles) seek(titles.to - position);
  }

  let hideLoudness = 0;
  function louder(by: 1 | -1) {
    const level = stepped(volume, by);
    showLoudness();
    if (level === null) return cue("bump");
    setLoudness(level);
  }

  function showLoudness() {
    loudness = true;
    clearTimeout(hideLoudness);
    hideLoudness = window.setTimeout(() => (loudness = false), BAR_MS);
  }

  function setLoudness(level: number) {
    volume = level;
    localStorage.setItem(VOLUME_KEY, String(level));
  }
  $effect(() => {
    film.control({ kind: "volume", value: loud() });
  });

  function chooseSubtitles(id: number) {
    const track = told?.subtitles.all.find((track) => track.id === id);
    wanted = null;
    // One that says no language is no wish for the next film.
    const language = track ? languageOf(track.name) : "";
    if (language !== null) like({ subtitles: language });
    film.control({ kind: "subtitles", value: id });
    if (told) told = { ...told, subtitles: { ...told.subtitles, chosen: id } };
    note = track ? say.film.subtitlesNow(trackName(track.name)) : say.film.subtitlesOff;
  }

  function chooseAudio(id: number) {
    wanted = null;
    const language = languageOf(told?.audio.all.find((track) => track.id === id)?.name ?? "");
    if (language) like({ audio: language });
    film.control({ kind: "audio", value: id });
  }

  /** Y: each of them in turn, then none. */
  function turnSubtitles() {
    if (menu || left || adjusting || covered || !told) return cue("bump");
    const { chosen, all } = told.subtitles;
    if (all.length === 0) {
      note = say.film.noSubtitles;
      return cue("bump");
    }
    cue("move");
    const index = all.findIndex((track) => track.id === chosen);
    chooseSubtitles(all[index + 1]?.id ?? -1);
  }

  $effect(() => {
    if (menu || left || adjusting) return;
    const stops = [onAction(handle), takeTouch(fingers)];
    return () => stops.reverse().forEach((stop) => stop());
  });

  // The hands rest on the pad while a film is watched, so a finger that finds
  // only the film first brings the timeline; what it does counts from the next.
  /** Across the whole touchpad the film goes this far, and the volume from nothing to all of it in this part of it. */
  const SLIDE_S = 120;
  const SLIDE_VOLUME = 0.45;
  /** A finger has to go this far before it is known which way. */
  const HEADS = 0.05;
  let finger: { way: "none" | "along" | "volume" | "nothing"; x: number; y: number; level: number } | null = null;

  const fingers: Pointing = {
    wake() {
      if (!covered && !leaving && coming === null) showBar();
    },
    slide(x, y) {
      if (covered || leaving || coming !== null) return;
      finger ??= { way: barShows ? "none" : "nothing", x: 0, y: 0, level: volume };
      if (finger.way === "nothing") return showBar();
      finger.x += x;
      finger.y += y;
      if (finger.way === "none") {
        if (Math.hypot(finger.x, finger.y) < HEADS) return;
        finger.way = Math.abs(finger.x) > Math.abs(finger.y) ? "along" : "volume";
        return showBar();
      }
      if (finger.way === "along") return seek(x * SLIDE_S);
      showLoudness();
      finger.level = Math.min(Math.max(finger.level - y / SLIDE_VOLUME, 0), 1);
      setLoudness(Math.round(finger.level * 100) / 100);
    },
    scroll() {},
    tap() {
      if (barShows) fingers.press();
      else if (!covered && !leaving) showBar();
    },
    press() {
      if (covered || leaving) return;
      if (coming !== null) return void goTo(at + 1);
      if (skips) skip();
      else toggle();
    },
    lift() {
      finger = null;
    },
  };

  function handle(action: Action) {
    if (action === "back") {
      cue(null);
      return void leave();
    }
    if (coming !== null) {
      if (action !== "confirm") return cue("bump");
      return void goTo(at + 1);
    }
    cue(null);
    if (covered || leaving) return;
    switch (action) {
      case "confirm":
        return skips ? skip() : toggle();
      case "pause":
        return toggle();
      case "left":
      case "right":
        return seek(action === "left" ? -SEEK_S : SEEK_S);
      case "previous":
      case "next":
        return seek(action === "previous" ? -FAR_S : FAR_S);
      case "up":
      case "down":
        return louder(action === "up" ? 1 : -1);
      case "options":
        return openMenu();
    }
  }

  /** The film, as the player in the left menu. */
  const front = $derived.by((): Player | null => {
    if (!told || !showing) return null;
    return {
      id: "front",
      sign: SIGNS.film,
      name: programme!.films.length > 1 ? say.search.series : say.search.film,
      moment: { position, duration: length || null, playing: !paused, at: performance.now() },
      playing: !paused,
      what: { title: showing.title, line: showing.line, pictures: [], wide: true },
      toggle,
      previous: at > 0 ? () => jump(at - 1) : undefined,
      next: next ? () => jump(at + 1) : undefined,
      seek: length ? (to) => seek(to - position) : undefined,
      open: () => {},
      volume: { level: volume, set: setLoudness },
      close: { label: say.film.leave, run: () => void leave() },
    };
  });

  /** Asked by a phone. */
  function asks(asked: Ask) {
    if (covered || leaving) return;
    if (asked.ask === "home") return void leave({ to: "home" });
    if (asked.ask === "next" && coming !== null) return void goTo(at + 1);
    if (coming !== null || askPlayer(front, asked)) return;
    if (asked.ask === "subtitles") chooseSubtitles(asked.id);
    else if (asked.ask === "audio") chooseAudio(asked.id);
    else if (asked.ask === "skip") skip();
  }

  const named = ({ chosen, all }: Tracks) => ({ chosen, all: all.map(({ id, name }) => ({ id, name: trackName(name) })) });
  const forPhone = $derived(
    front && told && { ...playingOf(front), subtitles: named(told.subtitles), audio: named(told.audio), skips: inTitles },
  );

  /** From the left menu, to another episode. */
  function jump(to: number) {
    left = false;
    void goTo(to);
  }

  /** From the left menu: the computer sleeps, and the film waits for it to wake. */
  function sleep() {
    cue("menuClose");
    left = false;
    film.control({ kind: "pause", value: true });
    setTimeout(() => api.sleep().catch((cause) => (note = explain(cause))), duration.scene);
  }

  function openMenu() {
    if (menu || adjusting || covered || leaving || coming !== null) return;
    cue("menuOpen");
    menu = "main";
  }

  const ICONS = {
    subtitles: "M3 5.5h18v13H3zM6.5 12h5M14 12h3.5M6.5 15h3M12 15h5.5",
    audio: "M4 9h4l5-4v14l-5-4H4zM16.5 9a4 4 0 0 1 0 6M19 6.5a7.5 7.5 0 0 1 0 11",
    // Sliders.
    adjust: "M3 8h9M16 8h5M12 5.5h4v5h-4zM3 16h3M10 16h11M6 13.5h4v5H6z",
    next: "M5 5l10.5 7L5 19zM19 5v14",
    anew: "M4 5v5h5M4.5 10a8 8 0 1 1-.5 4",
    leave: "M5 5l14 14M19 5L5 19",
    chosen: "M4 12.5l5 5L20 6.5",
    none: "M5 12h14",
  };

  function closeMenu() {
    cue("menuClose");
    menu = null;
  }

  /** From the menu, which closes first. */
  const then = (task: () => void) => () => {
    closeMenu();
    task();
  };

  // The panel: what it changes is seen and heard at once.

  /** One of several, gone through with left and right. */
  function several<T>(name: string, values: T[], now: T, called: (value: T) => string, set: (value: T) => void): Choice {
    return {
      name,
      value: called(now),
      turn: (by) => {
        const next = values[values.indexOf(now) + by];
        if (next === undefined) return false;
        set(next);
        return true;
      },
    };
  }

  /** How much later something comes, or earlier. */
  function shifted(name: string, now: number, step: number, set: (seconds: number) => void): Choice {
    const value = now === 0 ? say.film.onTime : (now > 0 ? say.film.later : say.film.earlier)(String(Math.abs(now)));
    return { name, value, turn: (by) => (set(Math.round((now + by * step) * 100) / 100), true) };
  }

  const adjustments = $derived.by((): Choice[] => [
    several(
      say.film.speed,
      SPEEDS,
      speed,
      (times) => (times === 1 ? say.film.normal : `${times}×`),
      (times) => film.control({ kind: "speed", value: (speed = times) }),
    ),
    several(
      say.film.picture,
      PICTURES,
      likes.picture,
      (picture) => PICTURE_NAMES[picture],
      (picture) => {
        like({ picture });
        film.control({ kind: "picture", value: picture });
      },
    ),
    ...(subtitled
      ? [
          several(
            say.film.subtitleSize,
            TEXT_SIZES.map((_, i) => i),
            likes.text,
            (i) => TEXT_SIZE_NAMES[i],
            (text) => {
              like({ text });
              makeAgain();
            },
          ),
          {
            name: say.film.onDark,
            on: likes.ground,
            flip: () => {
              like({ ground: !likes.ground });
              makeAgain();
            },
          },
          shifted(say.film.subtitlesCome, subtitlesLater, SUBTITLE_STEP_S, (value) => film.control({ kind: "subtitleDelay", value: (subtitlesLater = value) })),
        ]
      : []),
    shifted(say.film.soundComes, soundLater, SOUND_STEP_S, (value) => film.control({ kind: "audioDelay", value: (soundLater = value) })),
    ...(programme && programme.films.length > 1
      ? [{ name: say.film.goesOn, on: likes.goesOn, flip: () => like({ goesOn: !likes.goesOn }) }]
      : []),
  ]);

  const options = $derived.by((): MenuOption[] => [
    ...(told && told.subtitles.all.length > 0 ? [{ label: say.film.subtitles, icon: ICONS.subtitles, run: () => (menu = "subtitles") }] : []),
    ...(told && told.audio.all.length > 1 ? [{ label: say.film.language, icon: ICONS.audio, run: () => (menu = "audio") }] : []),
    { label: say.film.pictureAndSound, icon: ICONS.adjust, run: () => ((menu = null), (adjusting = true)) },
    ...(next ? [{ label: say.film.nextEpisode, icon: ICONS.next, run: then(() => goTo(at + 1)) }] : []),
    {
      label: say.film.startOver,
      icon: ICONS.anew,
      run: then(() => {
        film.control({ kind: "seek", value: 0 });
        film.control({ kind: "pause", value: false });
        showBar();
      }),
    },
    { label: say.film.leave, icon: ICONS.leave, run: then(() => leave()) },
  ]);

  const tracks = ({ chosen, all }: Tracks, choose: (id: number) => void): MenuOption[] =>
    all.map(({ id, name }) => ({ label: trackName(name), icon: id === chosen ? ICONS.chosen : ICONS.none, run: then(() => choose(id)) }));

  const subtitleOptions = (all: Tracks): MenuOption[] => [
    { label: say.common.off, icon: all.chosen === -1 ? ICONS.chosen : ICONS.none, run: then(() => chooseSubtitles(-1)) },
    ...tracks(all, chooseSubtitles),
  ];

  $effect(() => setMasterVolume(settings.volume));
  $effect(() => setVolumes(settings.sounds, 0));

  onMount(() => {
    // Seen through, down to the film.
    document.documentElement.style.background = "transparent";
    document.body.style.background = "transparent";
    const asked = async () => {
      const programme = await film.asked();
      if (programme) open(programme);
    };
    const heard = [listen("film-open", asked), listen<FilmState>("film-state", ({ payload }) => hear(payload))];
    // A window just made was not there to hear it.
    Promise.all(heard).then(asked);
    const closing = getCurrentWindow().onCloseRequested((event) => {
      event.preventDefault();
      leave();
    });
    const toggleMenu = () => {
      left = false;
      if (menu) closeMenu();
      else if (adjusting) adjusting = false;
      else openMenu();
    };
    const toggleLeft = () => {
      if (covered) return;
      cue(left ? "menuClose" : "menuOpen");
      left = !left;
    };
    const stops = [startInput(), sharePhone(() => ({ playing: forPhone }), asks), onMenu(toggleMenu), onMedia(toggleLeft), onContinue(turnSubtitles)];
    return () => {
      stops.forEach((stop) => stop());
      for (const listening of [...heard, closing]) listening.then((stop) => stop());
    };
  });
</script>

{#if showing}
  <!-- Both stay in the page and only fade: nothing is built while the film plays. -->
  <div class="bar" class:shown={barShows}>
    <header>
      <div>
        <h1>{showing.title}</h1>
        <p>{showing.line}</p>
      </div>
      <span class="clock">{clockOf(new Date(now), settings.clock24)}</span>
    </header>
    <footer>
      <div class="line"><div class="played" style:transform="scaleX({length ? position / length : 0})"></div></div>
      <div class="times">
        <svg viewBox="0 0 24 24" aria-label={paused ? say.film.paused : say.film.playing}>
          <path d={paused ? "M6.5 4.5h4v15h-4zM13.5 4.5h4v15h-4z" : "M7 4l13 8-13 8z"} />
        </svg>
        <span>{clock(position)}</span>
        {#if length > 0}
          <span class="dim">{clock(length)}</span>
          <span class="dim">{say.time.endsAt(clockOf(new Date(now + ((length - position) / speed) * 1000), settings.clock24))}</span>
        {/if}
        <div class="hints">
          <Hints
            hints={[
              { button: "confirm", label: skips ? say.film.skipIntro : paused ? say.film.play : say.film.pause },
              { button: "move", label: say.film.seek },
              { button: "continue", label: say.film.subtitles },
              { button: "options", label: say.common.menu },
              { button: "back", label: say.film.leave },
            ]}
          />
        </div>
      </div>
    </footer>
  </div>
{/if}

<div class="skip framed pane focused" class:shown={skips} aria-hidden={!skips}>
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 5l10.5 7L5 19zM19 5v14" /></svg>
  {say.film.skipIntro}
</div>

<!-- The volume, as in the music player: a line filled as loud as it is. -->
<div class="volume" class:shown={loudness && !covered} aria-label={say.common.volume}>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" />
    {#if volume > 0}
      <path d="M15.5 9a4 4 0 0 1 0 6" />
      {#if volume > 0.5}<path d="M18 6.5a7.5 7.5 0 0 1 0 11" />{/if}
    {:else}
      <path d="M15.5 9.5l5 5M20.5 9.5l-5 5" />
    {/if}
  </svg>
  <div class="level"><div class="fill" style:transform="scaleX({volume})"></div></div>
</div>

{#if menu === "main"}
  <Menu title={showing?.title} {options} onClose={closeMenu} />
{:else if menu === "audio" && told}
  <Menu
    title={say.film.language}
    options={tracks(told.audio, chooseAudio)}
    start={Math.max(told.audio.all.findIndex(({ id }) => id === told?.audio.chosen), 0)}
    onClose={closeMenu}
  />
{:else if menu === "subtitles" && told}
  <Menu
    title={say.film.subtitles}
    options={subtitleOptions(told.subtitles)}
    start={told.subtitles.all.findIndex(({ id }) => id === told?.subtitles.chosen) + 1}
    onClose={closeMenu}
  />
{/if}

{#if left}
  <ViewMenu
    games={new Map()}
    onTravel={(to) => leave({ to })}
    onVisit={(visit) => leave({ visit })}
    onPower={(next) => leave({ next })}
    onSleep={sleep}
    {front}
    onClose={() => (left = false)}
  />
{/if}

{#if adjusting}
  <ViewPanel title={say.film.pictureAndSound} choices={adjustments} onClose={() => (adjusting = false)} />
{/if}

{#if coming !== null && next}
  <div class="next" transition:fade={{ duration: duration.element }}>
    <p>{likes.goesOn ? say.film.nextIn(coming) : say.film.next}</p>
    <h2>{next.title}</h2>
    <p>{next.line}</p>
    <Hints
      hints={[
        { button: "confirm", label: say.film.playNow },
        { button: "back", label: say.film.leave },
      ]}
    />
  </div>
{/if}

<Pointer />

{#if covered}
  <div class="cover" transition:fade={{ duration: duration.screen, easing: cubicOut }}>
    {#if !leaving && showing}
      <h2>{showing.title}</h2>
      <p>{showing.line}</p>
      <div class="coming"></div>
    {/if}
  </div>
{/if}

{#if note}
  <p class="note" transition:fade={{ duration: duration.micro }}>{note}</p>
{/if}

<style>
  .bar {
    position: fixed;
    inset: 0;
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .bar.shown,
  .skip.shown,
  .volume.shown {
    opacity: 1;
  }

  header,
  footer {
    position: absolute;
    left: 0;
    right: 0;
    padding: 0 var(--edge);
  }

  header {
    top: 0;
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    padding-top: 6vh;
    padding-bottom: 8vh;
    background: linear-gradient(rgb(0 0 0 / 0.75), transparent);
  }

  footer {
    bottom: 0;
    padding-top: 12vh;
    padding-bottom: 5vh;
    background: linear-gradient(transparent, rgb(0 0 0 / 0.85));
  }

  h1,
  h2,
  p {
    margin: 0;
  }

  h1 {
    font-size: 3.6vh;
    font-weight: 600;
  }

  header p {
    margin-top: 0.6vh;
    font-size: 2vh;
    font-weight: 500;
    opacity: 0.75;
  }

  .clock {
    font-size: 2.6vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .line {
    height: 0.6vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.25);
  }

  .played,
  .fill {
    width: 100%;
    height: 100%;
    background: var(--accent);
    transform-origin: 0 50%;
  }

  .times {
    display: flex;
    align-items: center;
    gap: 2vh;
    margin-top: 2vh;
    font-size: 2vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .times svg {
    width: 2.6vh;
    height: 2.6vh;
    fill: var(--text);
  }

  .dim {
    font-weight: 500;
    opacity: 0.7;
  }

  .hints {
    margin-left: auto;
  }

  /* Over the timeline, and chosen: A is it. */
  .skip {
    position: fixed;
    right: var(--edge);
    bottom: 19vh;
    display: flex;
    align-items: center;
    gap: 1.4vh;
    padding: 1.7vh 2.6vh;
    background: rgb(9 12 24 / 0.92);
    font-size: 2.2vh;
    font-weight: 600;
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .skip svg {
    width: 2.6vh;
    height: 2.6vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.6;
  }

  .volume {
    position: fixed;
    top: 50%;
    right: var(--edge);
    display: flex;
    align-items: center;
    gap: 1.4vh;
    padding: 1.6vh 2.2vh;
    translate: 0 -50%;
    background: rgb(9 12 24 / 0.85);
    opacity: 0;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .volume svg {
    width: 3vh;
    height: 3vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.6;
  }

  .level {
    width: 20vh;
    height: 0.5vh;
    background: rgb(255 255 255 / 0.2);
  }

  .fill {
    transition: transform var(--motion-micro) var(--ease-out);
  }

  .next,
  .cover {
    position: fixed;
    inset: 0;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 1.6vh;
    background: radial-gradient(circle at 50% 42%, #18203c, #070911 70%);
    text-align: center;
  }

  .next p,
  .cover p {
    font-size: 2.2vh;
    font-weight: 500;
    color: var(--text-dim);
    font-variant-numeric: tabular-nums;
  }

  .next h2,
  .cover h2 {
    max-width: 80vw;
    font-size: 4.4vh;
    font-weight: 600;
  }

  .next :global(.hints) {
    margin-top: 3vh;
  }

  /* A light going along a line while the film comes. */
  .coming {
    width: 34vh;
    height: 0.2vh;
    margin-top: 2vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.12);
  }

  .coming::after {
    content: "";
    display: block;
    width: 35%;
    height: 100%;
    background: linear-gradient(to right, transparent, var(--accent), transparent);
    animation: along 1.5s var(--ease-in-out) infinite;
  }

  @keyframes along {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(290%);
    }
  }

  .note {
    position: fixed;
    bottom: 16vh;
    left: 50%;
    padding: 1.4vh 2.6vh;
    translate: -50% 0;
    background: rgb(9 12 24 / 0.94);
    font-size: 2vh;
    font-weight: 600;
  }
</style>
