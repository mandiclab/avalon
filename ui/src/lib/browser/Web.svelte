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
  import ViewMenu, { type Destination } from "../components/ViewMenu.svelte";
  import { sendErrand, type Errand } from "../errand";
  import { curve, input, onAction, onMedia, onMenu, startInput, STICK_DEAD_ZONE, takePad, type PadButton, type Stick } from "../input";
  import { explain, say } from "../lang";
  import { positionNow } from "../media.svelte";
  import { duration } from "../motion";
  import { settings } from "../settings.svelte";
  import Address from "./Address.svelte";
  import { isMusic, MUSIC_HOSTS } from "./apps";
  import Bar from "./Bar.svelte";
  import Choices from "./Choices.svelte";
  import Cursor from "./Cursor.svelte";
  import Keyboard, { KEYBOARD_VH } from "./Keyboard.svelte";
  import { gainOf } from "../loudness";
  import { page, type Choice, type Leave, type NamedKey, type PageState, type Target, type Told } from "./page";
  import { askPlayer, playingOf, sharePhone } from "../phone.svelte";
  import type { Ask } from "../phoneTalk";
  import { followMusic, toldByPage, type Player } from "../players.svelte";
  import { readFront, turned, watchFront, watchWeb, type WebPlaying } from "./playing.svelte";
  import { remote } from "./remote";
  import { hostOf, isKept, kept, setZoom, toggleSite, visited } from "./sites.svelte";
  import { Swipe } from "./swipe";

  // avalon's window over the web pages (src-tauri/src/browser): the bar on top,
  // the cursor, the keyboard, the menu; everything between is seen through, down
  // to the page. It has the focus, and the page feels only what it is sent.
  //
  // The left stick (or a finger on the touchpad) moves the cursor and A, that
  // stick pressed or a tap clicks (held, it drags); the right stick (or two fingers) scrolls, and
  // two fingers across go back and forward (swipe.ts); the D-pad is the arrow keys, which go through films and
  // volumes by themselves. X pauses a film, the bumpers go ten seconds back and
  // on, the triggers make the page smaller and larger while Y is held. Y: the search of the site itself. B: back,
  // and from the first page out, to the browser's own. Pressing the right stick
  // gives a film the whole screen.
  //
  // A page made for a television has all of the screen, no cursor, and the
  // controller for a remote (remote.ts).

  const BAR_VH = 7;
  /** A page is laid out as wide as this at its usual size: large enough to be read from the couch. */
  const PAGE_WIDTH = 1440;
  const ZOOM_STEP = 0.1;
  const [SMALLEST, LARGEST] = [0.5, 3];
  const SEEK_S = 10;
  /** A page slow to finish shows this long after it has its name. */
  const SHOW_AFTER_MS = 500;
  /** And one that says nothing at all, after this. */
  const SHOW_ANYWAY_MS = 8000;
  const NOTE_MS = 3500;
  /** How a page for a television is left stands over it this long. */
  const TV_HINT_MS = 7000;
  const CURSOR_REST_MS = 3500;

  /** The window covers everything: going in, and going out. */
  let covered = $state(false);
  let leaving = $state(false);
  /** Which opening this is: what is left of an earlier one does nothing. */
  let opening = 0;
  let site = $state("");
  let shown = $state.raw<PageState | null>(null);
  let shield = $state(true);
  /** Where to go is being written; "here": what to search this site for. */
  let addressing = $state<"anywhere" | "here" | null>(null);
  /** The keyboard writes into the page. */
  let typing = $state<{ lines: boolean } | null>(null);
  /** Something in the page is chosen to be written into, though the keyboard may be gone. */
  let inField = false;
  let menu = $state(false);
  /** avalon's left menu, over whatever else is open. */
  let left = $state(false);
  let list = $state.raw<{ options: Choice[]; chosen: number } | null>(null);
  let question = $state.raw<{ message: string; choice: boolean } | null>(null);
  let note = $state<string | null>(null);
  let now = $state(Date.now());

  const open_ = $derived(shown !== null);
  const full = $derived(shown?.fullscreen ?? false);
  const tv = $derived(shown?.tv ?? false);
  /** The page has all of the screen. */
  const whole = $derived(full || tv);
  /** There is a page to point at: neither before the first one, nor once it is being left. */
  const pointing = $derived(open_ && !leaving && !tv);
  const over = $derived(menu || left || addressing !== null || list !== null || question !== null || covered);

  const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
  /** The page is given its place in the screen's own pixels. */
  const pixels = (css: number) => Math.round(css * devicePixelRatio);
  const barHeight = () => (innerHeight * BAR_VH) / 100;

  // The page has what the bar and the keyboard leave it. The keyboard comes over
  // the page first and the page makes room then, unseen; going, the other way round.
  $effect(() => {
    if (!open_) return;
    const top = pixels(whole ? 0 : barHeight());
    if (!typing || input.device === "keyboard") {
      page.layout(top, pixels(innerHeight));
      return;
    }
    const bottom = pixels(innerHeight * (1 - KEYBOARD_VH / 100));
    const room = setTimeout(async () => {
      await page.layout(top, bottom);
      page.tell({ task: "reveal" });
    }, duration.scene);
    return () => clearTimeout(room);
  });

  $effect(() => {
    // A page for a television fits itself to any screen, and shows films as sharp as that screen: it is told the real one.
    if (open_) page.zoom(tv ? 1 / devicePixelRatio : (innerWidth / PAGE_WIDTH) * kept.zoom);
  });

  async function open(target: Target) {
    const mine = ++opening;
    leaving = false;
    shown = null;
    close();
    site = hostOf(target.url);
    covered = true;
    await wait(duration.screen);
    if (mine !== opening) return;
    try {
      shield = await page.begin(target, pixels(barHeight()));
    } catch (cause) {
      note = explain(cause);
      leave();
      return;
    }
    setTimeout(() => mine === opening && (covered = false), SHOW_ANYWAY_MS);
  }

  function close() {
    menu = left = false;
    addressing = typing = list = question = null;
  }

  /** `errand`: what avalon does then, still unseen. */
  async function leave({ errand, how = "close" }: { errand?: Errand; how?: Leave } = {}) {
    if (leaving) return;
    leaving = true;
    const mine = ++opening;
    cue("leave");
    close();
    covered = true;
    await wait(duration.screen);
    await page.end(how, MUSIC_HOSTS);
    if (errand) sendErrand(errand);
    shown = null;
    covered = false;
    await wait(duration.screen);
    // Asked to open another meanwhile: it stays.
    if (mine === opening) await page.hide();
  }

  /** To another place in avalon, while whatever plays here plays on: it is gone away from, not closed. */
  const goAway = (to: Destination) => leave({ errand: { to }, how: "away" });

  async function forward() {
    cue((await page.go("forward")) ? "enter" : "bump");
  }

  /** Two fingers across: never out of the browser, nor out of a film that has the screen. */
  const swipe = new Swipe(async (way) => {
    if (full) return;
    if (way > 0) return forward();
    cue((await page.go("back")) ? "back" : "bump");
  });

  /** From the bar: to another site, without going out for it. */
  function goTo(url: string) {
    cue("enter");
    page.visit(url);
  }

  /** The page is put among the bookmarks, or taken off. */
  function keep() {
    if (!shown) return;
    const url = shown.url;
    cue(isKept(url) ? "toggleOff" : "toggleOn");
    toggleSite({ url, title: shown.title || hostOf(url), icon: shown.icon });
  }

  async function back() {
    if (inField) {
      // Out of the search, with what it suggests, and no further.
      cue("back");
      unfocus();
    } else if (full) {
      cue("back");
      page.tell({ task: "shrink" });
    } else if (await page.go("back")) cue("back");
    else leave();
  }

  $effect(() => {
    if (!note) return;
    const gone = setTimeout(() => (note = null), NOTE_MS);
    return () => clearTimeout(gone);
  });

  let tvHint = $state(false);
  $effect(() => {
    if (!tv || covered) return;
    tvHint = true;
    const gone = setTimeout(() => (tvHint = false), TV_HINT_MS);
    return () => {
      clearTimeout(gone);
      tvHint = false;
    };
  });

  function changePage(state: PageState) {
    if (leaving || !/^https?:/.test(state.url)) return;
    const mine = opening;
    // Another page: what was being written was for the one before.
    if (shown && shown.url !== state.url) {
      inField = false;
      if (state.loading) typing = list = null;
    }
    shown = state;
    if (covered && (state.failed || state.title)) {
      setTimeout(() => mine === opening && (covered = false), state.loading ? SHOW_AFTER_MS : 0);
    }
    if (!state.tv && !state.loading && !state.failed && state.title) visited({ url: state.url, title: state.title, icon: state.icon });
  }

  function hear(told: Told) {
    if (told.kind === "cursor") return cursor?.look(told.shape);
    if (told.kind === "across") return swipe.told(told.way, told.free);
    if (told.kind === "close") return void (tv && leave());
    if (told.kind === "field" || told.kind === "noField") inField = told.kind === "field";
    if (told.kind === "field" || told.kind === "noSearch") clearTimeout(searching);
    if (over) return;
    if (told.kind === "field") typing = { lines: told.lines };
    else if (told.kind === "noField") typing = null;
    else if (told.kind === "noSearch") addressing = "here";
    else {
      cue("menuOpen");
      list = { options: told.options, chosen: told.chosen };
    }
  }

  function resize(by: number) {
    const zoom = Math.round((kept.zoom + by) * 10) / 10;
    if (zoom < SMALLEST || zoom > LARGEST) return cue("bump");
    cue("move");
    setZoom(zoom);
  }

  // The triggers are pressed without meaning to, so alone they do nothing: Y held
  // first has them make the page smaller and larger. Let go soon and with nothing
  // done, it is a press of its own.
  const HOLDS_MS = 300;
  let holding: { since: number; used: boolean } | null = null;
  let showing: number | undefined;
  /** It says how large the page is. */
  let sizing = $state(false);

  function hold() {
    holding = { since: performance.now(), used: false };
    showing = window.setTimeout(() => (sizing = true), HOLDS_MS);
  }

  function letGo() {
    const pressed = holding !== null && !holding.used && performance.now() - holding.since < HOLDS_MS;
    clearTimeout(showing);
    holding = null;
    sizing = false;
    if (pressed && !over) search();
  }

  /** A page that says nothing (a picture, one that never came) has no search either. */
  const SEARCH_MS = 1800;
  let searching: number | undefined;

  /** The search of the site itself, and its own suggestions; without one, avalon's for that site. */
  function search() {
    cue("menuOpen");
    if (shown?.failed) return void (addressing = "anywhere");
    clearTimeout(searching);
    searching = window.setTimeout(() => over || typing || (addressing = "here"), SEARCH_MS);
    page.tell({ task: "search" });
  }

  function unfocus() {
    typing = null;
    inField = false;
    // What is written into on a television's page is a part of its own keyboard.
    if (!tv) page.tell({ task: "unfocus" });
  }

  // B goes back; held it leaves at once, from however deep, and the page stays as it is, playing or not.
  const LEAVES_MS = 500;
  let away: number | undefined;

  let cursor = $state<ReturnType<typeof Cursor>>();
  /** What of the bar the cursor is on. */
  let pointed = $state.raw<HTMLElement | null>(null);

  const ARROWS: Partial<Record<PadButton, NamedKey>> = { up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight" };

  function press(button: PadButton, again: boolean) {
    const arrow = ARROWS[button];
    if (arrow) return page.key(arrow, true);
    if (again) return;
    switch (button) {
      case "a":
        return cursor?.press();
      // Under the thumb that steers it, a click is there too.
      case "leftStick":
        return cursor?.press("stick");
      case "b":
        away = window.setTimeout(() => {
          away = undefined;
          leave({ how: "keep" });
        }, LEAVES_MS);
        return;
      case "x":
        cue("move");
        return void page.tell({ task: "toggle" });
      case "y":
        return hold();
      case "lb":
      case "rb":
        return seek(button === "lb" ? -1 : 1);
      case "lt":
      case "rt":
        if (!holding) return;
        holding.used = true;
        sizing = true;
        return resize(button === "lt" ? -ZOOM_STEP : ZOOM_STEP);
      case "rightStick":
        cue("move");
        return page.fill();
      case "menu":
        return openMenu();
    }
  }

  function release(button: PadButton) {
    const arrow = ARROWS[button];
    if (arrow) page.key(arrow, false);
    else if (button === "y") letGo();
    else if (button === "b" && away !== undefined) {
      clearTimeout(away);
      away = undefined;
      back();
    }
    else if (button === "a" || button === "leftStick") cursor?.release();
  }

  const seek = (way: 1 | -1) => {
    cue("move");
    page.tell({ task: "seek", by: way * SEEK_S });
  };

  const lean = ({ x, y }: Stick): Stick => {
    const tilt = Math.hypot(x, y);
    const scale = tilt < STICK_DEAD_ZONE ? 0 : curve(tilt) / tilt;
    return { x: x * scale, y: y * scale };
  };

  /** Keys that are avalon's, or do nothing alone. */
  const NOT_PASSED = new Set(["Escape", "Tab", "F5", "F11", "Shift", "Control", "Alt", "AltGraph", "Meta"]);

  function key(event: KeyboardEvent, down: boolean): boolean {
    // avalon's main button, on a keyboard.
    if (event.key === "Home") return false;
    const chord = event.ctrlKey || event.altKey;
    if (tv && event.key === "Escape") {
      if (down && event.repeat) leave({ how: "keep" });
      else if (!down && !leaving) page.tap("Escape");
    } else if (down && event.key === "Escape") back();
    else if (down && event.key === "Tab") openMenu();
    else if (down && event.key === "F11") page.fill();
    else if (down && event.key === "F5") page.go("reload");
    else if (down && event.ctrlKey && event.key.toLowerCase() === "l") write();
    else if (down && chord && event.key === "ArrowLeft") back();
    else if (down && chord && event.key === "ArrowRight") page.go("forward");
    else if (!NOT_PASSED.has(event.key)) page.pass(event, down);
    return true;
  }

  // The page has the controller while nothing of avalon's is open over it.
  // While it is covered, B still leaves.
  $effect(() => {
    if (menu || left || addressing || list || question || typing) return;
    if (covered) return onAction((action) => (action === "back" ? void leave() : cue(null)));
    const stops = [
      onAction(() => {}),
      takePad(
        tv
          ? { ...remote({ leave: () => leave({ how: "keep" }), menu: openMenu, search: write, seek }), key }
          : {
              press,
              release,
              sticks: (left, right, seconds) => cursor?.steer(lean(left), lean(right), seconds),
              touch: {
                wake: () => cursor?.touch.wake(),
                point: (x, y) => cursor?.touch.point(x, y),
                scroll: (x, y) => {
                  cursor?.touch.scroll(x, y);
                  swipe.by(x, y);
                },
                tap: () => cursor?.touch.tap(),
              },
              key,
            },
      ),
    ];
    return () => {
      clearTimeout(away);
      away = undefined;
      stops.reverse().forEach((stop) => stop());
    };
  });

  /** From the left menu: the computer sleeps, and the page is not heard when it wakes. */
  function sleep() {
    cue("menuClose");
    left = false;
    page.tell({ task: "pause" });
    setTimeout(() => api.sleep().catch((cause) => (note = explain(cause))), duration.scene);
  }

  function openMenu() {
    cue("menuOpen");
    menu = true;
  }

  function write() {
    cue("menuOpen");
    addressing = "anywhere";
  }

  const ICONS = {
    search: "M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.3 15.3L21 21",
    reload: "M20 5v5h-5M19.5 10a8 8 0 1 0 .5 4",
    forward: "M4 12h15M13 6l6 6-6 6",
    keep: "M12 5v14M5 12h14",
    drop: "M5 12h14",
    keyboard: "M2.5 6h19v12h-19zM6 10h.01M10 10h.01M14 10h.01M18 10h.01M7.5 14.5h9",
    full: "M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5",
    size: "M4 9V4h5M20 15v5h-5M4 4l6 6M20 20l-6-6",
    leave: "M5 5l14 14M19 5L5 19",
    // A page behind another.
    keepOpen: "M3.5 8.5h13v11h-13zM7.5 8.5v-4h13v11h-4",
    playsOn: "M4 9.5h3.5L12 5.5v13l-4.5-4H4zM15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11",
    yes: "M4 12.5l5 5L20 6.5",
  };

  /** From the menu, which closes first. */
  const then = (task: () => void) => () => {
    cue("menuClose");
    menu = false;
    task();
  };

  /** What the page in front plays, as the player in the left menu. */
  let plays = $state.raw<WebPlaying | null>(null);
  const front = $derived.by((): Player | null => {
    if (!plays) return null;
    return {
      id: "front",
      ...toldByPage(plays),
      toggle: () => page.tell({ task: "toggle" }),
      previous: plays.canPrevious ? () => page.tell({ task: "previous" }) : undefined,
      next: plays.canNext ? () => page.tell({ task: "next" }) : undefined,
      seek: plays.duration
        ? (to) => {
            if (!plays) return;
            page.tell({ task: "seek", by: to - positionNow(plays) });
            plays = { ...plays, position: to, at: performance.now() };
          }
        : undefined,
      volume: {
        level: plays.volume,
        set: (level) => {
          if (plays) plays = turned(plays, level);
          page.tell({ task: "volume", level: gainOf(level) });
        },
      },
      open: () => {},
    };
  });
  /** Asked by a phone. */
  function asked(asks: Ask) {
    if (covered || leaving) return;
    if (askPlayer(front, asks)) return;
    switch (asks.ask) {
      case "home":
        return void goAway("home");
      case "back":
        return void back();
      case "forward":
        return void forward();
      case "reload":
        return void page.go("reload");
      case "search":
        return write();
      case "keyboard":
        // Nothing in the page waits to be written into: where to go is.
        if (inField) typing ??= { lines: false };
        else write();
    }
  }

  // It may be another page by now, or have said nothing since it came to the front.
  $effect(() => {
    if (left || menu) void readFront().then((now) => (plays = now));
  });

  /** Out of the browser, with the page kept: the same as B held. */
  const keeping = $derived<MenuOption>({
    ...(plays?.playing ? { label: say.browser.leavePlaying, icon: ICONS.playsOn } : { label: say.browser.keepOpen, icon: ICONS.keepOpen }),
    run: then(() => leave({ how: "keep" })),
  });
  const options = $derived.by((): MenuOption[] => {
    const mine = shown !== null && isKept(shown.url);
    return [
      { label: say.browser.address, icon: ICONS.search, run: then(() => (addressing = "anywhere")) },
      ...(tv ? [] : [{ label: full ? say.browser.leaveFull : say.browser.full, icon: ICONS.full, run: then(page.fill) }]),
      { label: say.keyboard.name, icon: ICONS.keyboard, run: then(() => (typing = { lines: false })) },
      { label: say.browser.reload, icon: ICONS.reload, run: then(() => page.go("reload")) },
      ...(shown?.canGoForward ? [{ label: say.browser.forward, icon: ICONS.forward, run: then(forward) }] : []),
      ...(shown && !tv ? [{ label: mine ? say.browser.removeSite : say.browser.addSite, icon: mine ? ICONS.drop : ICONS.keep, run: then(keep) }] : []),
      ...(kept.zoom !== 1 && !tv ? [{ label: say.browser.usualSize, icon: ICONS.size, run: then(() => setZoom(1)) }] : []),
      ...(shown && !shown.failed && !(plays?.playing && isMusic(hostOf(plays.url))) ? [keeping] : []),
      { label: say.browser.leave, icon: ICONS.leave, run: then(() => leave()) },
    ];
  });

  function answer(yes: boolean) {
    cue(yes ? "confirm" : "menuClose");
    question = null;
    page.answer(yes);
  }

  // A real mouse works too: it moves the same cursor.
  function move(event: PointerEvent) {
    if (!over && !tv && (event.movementX || event.movementY)) cursor?.put(event.clientX, event.clientY);
  }

  $effect(() => setMasterVolume(settings.volume));
  $effect(() => setVolumes(settings.sounds, 0));

  onMount(() => {
    // Seen through, down to the page.
    document.documentElement.style.background = "transparent";
    document.body.style.background = "transparent";
    const wanted = async () => {
      const target = await page.asked();
      if (target) open(target);
    };
    const heard = [
      listen("browser-open", wanted),
      listen<PageState>("browser-page", ({ payload }) => changePage(payload)),
      listen<Told>("browser-told", ({ payload }) => hear(payload)),
      listen<boolean>("browser-shield", ({ payload }) => (shield = payload)),
      listen<{ message: string; choice: boolean }>("browser-question", ({ payload }) => {
        cue("menuOpen");
        close();
        question = payload;
      }),
      listen("browser-no-download", () => (note = say.browser.noDownload)),
      listen("browser-gone", () => leave()),
    ];
    // A window just made was not there to hear it.
    Promise.all(heard).then(wanted);
    const closing = getCurrentWindow().onCloseRequested((event) => {
      event.preventDefault();
      leave();
    });
    const stops = [
      watchWeb(),
      watchFront((now) => (plays = now)),
      followMusic(() => page.tell({ task: "pause" })),
      startInput(),
      sharePhone(
        () => ({
          site: shown && {
            host: hostOf(shown.url),
            safe: shown.url.startsWith("https:"),
            back: shown.canGoBack,
            forward: shown.canGoForward,
            tv: shown.tv,
          },
          playing: front && playingOf(front),
        }),
        asked,
      ),
      onMenu(() => {
        if (covered || question || addressing || list) return;
        left = false;
        cue(menu ? "menuClose" : "menuOpen");
        menu = !menu;
      }),
      onMedia(() => {
        if (covered) return;
        menu = false;
        cue(left ? "menuClose" : "menuOpen");
        left = !left;
      }),
    ];
    const ticking = setInterval(() => (now = Date.now()), 15_000);
    return () => {
      clearInterval(ticking);
      stops.forEach((stop) => stop());
      for (const listening of [...heard, closing]) listening.then((stop) => stop());
    };
  });
</script>

<svelte:window
  onpointermove={move}
  onpointerdown={(event) => !over && !tv && event.button === 0 && cursor?.press("mouse")}
  onpointerup={(event) => event.button === 0 && cursor?.release()}
  onwheel={(event) => !over && !tv && cursor?.scroll(event.deltaX, event.deltaY)}
/>

{#if shown && !whole}
  <Bar
    page={shown}
    height={BAR_VH}
    {shield}
    {now}
    quiet={typing !== null}
    {pointed}
    onBack={() => (shown?.canGoBack ? back() : cue("bump"))}
    onForward={() => forward()}
    onHome={() => goAway("home")}
    onBrowser={() => goAway("browser")}
    onAddress={write}
    onKeep={keep}
    onGo={goTo}
  />
{/if}

{#if shown?.failed && !shown.loading}
  <div class="failed" style:top="{BAR_VH}vh" transition:fade={{ duration: duration.element }}>
    <h2>{say.browser.failed(hostOf(shown.url))}</h2>
    <p>{say.browser.failedLine}</p>
  </div>
{/if}

<Cursor bind:this={cursor} bar={whole ? 0 : BAR_VH} bind:pointed hidden={over || !pointing || typing !== null} rest={CURSOR_REST_MS} />

{#if typing}
  <Keyboard
    enter={typing.lines ? say.keyboard.newLine : say.keyboard.enter}
    suggests={!typing.lines && !tv}
    what={shown ? hostOf(shown.url) : ""}
    typist={{
      type: page.type,
      erase: () => page.tap("Backspace"),
      // A page for a television has a keyboard of its own up: Enter would press what is chosen on it.
      enter: () => (tv ? (typing = null) : page.tap("Enter")),
      move: (by) => page.tap(by < 0 ? "ArrowLeft" : "ArrowRight"),
      step: (by) => {
        page.tap(by < 0 ? "ArrowUp" : "ArrowDown");
        return typing?.lines || tv ? "text" : "suggestion";
      },
      close: unfocus,
    }}
  />
{/if}

{#if addressing}
  <Address
    within={addressing === "here" ? shown?.url : undefined}
    current={shown?.url}
    onGo={(url) => {
      cue("enter");
      addressing = null;
      page.visit(url);
    }}
    onClose={() => (addressing = null)}
  />
{/if}

{#if list}
  <Choices
    {...list}
    onChoose={(index) => {
      cue("confirm");
      list = null;
      page.tell({ task: "pick", index });
    }}
    onClose={() => {
      cue("menuClose");
      list = null;
    }}
  />
{/if}

{#if menu}
  <Menu {options} onClose={then(() => {})} />
{/if}

{#if question}
  <Menu
    title={question.message || say.browser.asks(site)}
    options={[
      { label: say.browser.ok, icon: ICONS.yes, run: () => answer(true) },
      ...(question.choice ? [{ label: say.common.cancel, icon: ICONS.leave, run: () => answer(false) }] : []),
    ]}
    onClose={() => answer(!question?.choice)}
  />
{/if}

{#if left}
  <ViewMenu
    games={new Map()}
    onTravel={goAway}
    onVisit={(url) => {
      left = false;
      goTo(url);
    }}
    onPower={(next) => leave({ errand: { next }, how: "keep" })}
    onSleep={sleep}
    {front}
    onClose={() => (left = false)}
  />
{/if}

{#if tvHint && !over}
  <div class="tv-hint" transition:fade={{ duration: duration.element }}>
    <Hints
      hints={[
        { button: "back", label: say.browser.holdToLeave },
        { button: "options", label: say.common.menu },
      ]}
    />
  </div>
{/if}

{#if sizing}
  <div class="note" transition:fade={{ duration: duration.micro }}>
    <Hints hints={[{ button: "zoom", label: `${Math.round(kept.zoom * 100)}%` }]} />
  </div>
{:else if note}
  <p class="note" transition:fade={{ duration: duration.micro }}>{note}</p>
{/if}

<Pointer />

{#if covered}
  <div class="cover" transition:fade={{ duration: duration.screen, easing: cubicOut }}>
    {#if !leaving}
      <span>{site}</span>
      <div class="line"></div>
    {/if}
  </div>
{/if}

<style>
  .failed {
    position: fixed;
    right: 0;
    bottom: 0;
    left: 0;
    display: grid;
    place-content: center;
    gap: 1.6vh;
    background: #090c16;
    text-align: center;
  }

  h2 {
    margin: 0;
    font-size: 3.4vh;
    font-weight: 600;
  }

  .failed p {
    margin: 0;
    font-size: 2vh;
    font-weight: 500;
    color: var(--text-dim);
  }

  .note {
    position: fixed;
    bottom: 5vh;
    left: 50%;
    margin: 0;
    padding: 1.4vh 2.6vh;
    translate: -50% 0;
    background: rgb(9 12 24 / 0.94);
    font-size: 2vh;
    font-weight: 600;
  }

  .tv-hint {
    position: fixed;
    right: 3vh;
    bottom: 3vh;
    padding: 1.4vh 2vh;
    background: rgb(9 12 24 / 0.94);
  }

  .cover {
    position: fixed;
    inset: 0;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 3vh;
    background: radial-gradient(circle at 50% 42%, #18203c, #070911 70%);
    font-size: 3vh;
    font-weight: 300;
    letter-spacing: 0.12em;
  }

  .line {
    width: 34vh;
    height: 0.2vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.12);
  }

  .line::after {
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
</style>
