// In every page of the browser: tells avalon what is under its cursor and what
// is being typed into, and does the few things only the page itself can do.
// What it says is the page's word and no more: avalon only draws by it.
(() => {
  const host = window.chrome?.webview;
  if (!host) return;
  const say = (message) => host.postMessage(message);

  // The YouTube of televisions asks to be closed when it is gone back from on its
  // first screen, as an app there is; a page may not close itself here.
  if (window === top && location.origin === "https://www.youtube.com" && /^\/tv(\/|$)/.test(location.pathname)) {
    window.close = () => say({ kind: "close" });
  }

  const NOT_TYPED = new Set(["button", "checkbox", "color", "file", "hidden", "image", "radio", "range", "reset", "submit"]);
  const isField = (element) =>
    !!element &&
    (element.isContentEditable ||
      (element.tagName === "TEXTAREA" && !element.readOnly && !element.disabled) ||
      (element.tagName === "INPUT" && !NOT_TYPED.has(element.type) && !element.readOnly && !element.disabled));

  /** What has the focus, inside web components too. */
  const focused = () => {
    let element = document.activeElement;
    while (element?.shadowRoot?.activeElement) element = element.shadowRoot.activeElement;
    return element;
  };

  // A field chosen by a press calls for the keyboard; one a page focuses by itself does not.
  const PRESS_MS = 700;
  let pressed = -Infinity;
  const tellField = () => {
    const field = focused();
    if (isField(field)) say({ kind: "field", lines: field.tagName === "TEXTAREA" || field.isContentEditable });
  };
  addEventListener("pointerdown", (event) => event.isTrusted && (pressed = performance.now()), true);
  addEventListener("click", (event) => event.isTrusted && isField(event.composedPath()[0]?.closest?.("input, textarea, [contenteditable]")) && setTimeout(tellField), true);
  addEventListener("focusin", () => performance.now() - pressed < PRESS_MS && setTimeout(tellField), true);
  // Gone to a page within this one (or out of it), the focus is for that one to tell of.
  const elsewhere = () => !document.hasFocus() || document.activeElement?.tagName === "IFRAME";
  addEventListener("focusout", () => setTimeout(() => !elsewhere() && !isField(focused()) && say({ kind: "noField" }), 60), true);

  // A list to choose from opens as avalon's own, which a controller can go through.
  let list = null;
  addEventListener(
    "mousedown",
    (event) => {
      const select = event.composedPath().find((node) => node.tagName === "SELECT");
      if (!select || select.multiple || select.size > 1 || select.disabled) return;
      event.preventDefault();
      select.focus();
      list = select;
      const options = [...select.options].slice(0, 500).map((option) => ({ label: option.label.trim().slice(0, 120), off: option.disabled || !!option.parentElement.disabled }));
      say({ kind: "list", options, chosen: select.selectedIndex });
    },
    true,
  );

  // The shape of the cursor over what it is on.
  let shape = "";
  addEventListener(
    "mouseover",
    (event) => {
      const element = event.composedPath()[0];
      if (!(element instanceof Element)) return;
      const cursor = getComputedStyle(element).cursor;
      const next = isField(element) || cursor === "text" ? "text" : cursor === "pointer" ? "link" : "arrow";
      if (next !== shape) say({ kind: "cursor", shape: (shape = next) });
    },
    { capture: true, passive: true },
  );

  /** Everything on the page, inside web components too. */
  function* everything(root) {
    for (const element of root.querySelectorAll("*")) {
      yield element;
      if (element.shadowRoot) yield* everything(element.shadowRoot);
    }
  }
  // The page's own search: its field, or what opens it. Pages say it in their own language.
  const SEARCHES = /search|pretra|traži|suche|buscar|cerca|recherch/i;
  const NAMES = ["type", "name", "id", "role", "aria-label", "placeholder", "data-uia", "data-e2e", "href", "title"];
  const isSearch = (element) =>
    NAMES.some((name) => SEARCHES.test(element.getAttribute(name) ?? "")) || element.getAttribute("name") === "q" || !!element.closest("[role=search]");
  const isSeen = (element) => {
    const { width, height, top, bottom } = element.getBoundingClientRect();
    return width > 12 && height > 8 && bottom > 0 && top < innerHeight && element.checkVisibility({ opacityProperty: true, visibilityProperty: true });
  };
  /** The one highest on the page: a page's search is on its top. */
  const topmost = (fits) => {
    const found = [...everything(document)].filter((element) => fits(element) && isSearch(element) && isSeen(element));
    return found.sort((a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top)[0];
  };
  const searchField = () => topmost(isField);
  const wait = (ms) => new Promise((done) => setTimeout(done, ms));

  // What is set by sliding is dragged: scrolling past it, or the thumb on its stick, is not to turn it (YouTube Music's volume).
  const SLIDERS = "input[type=range], [role=slider], tp-yt-paper-slider, .volume, [class*='volume-slider'], [class*='volume-bar']";
  addEventListener("wheel", (event) => event.composedPath().some((node) => node.matches?.(SLIDERS)) && event.stopImmediatePropagation(), { capture: true, passive: true });

  // Two fingers across go to another page where nothing goes across under them: said as each go of theirs begins.
  const PAUSES_MS = 120;
  let acrossAt = -Infinity;
  const goesAcross = (node, way) => {
    if (!(node instanceof Element) || node.scrollWidth <= node.clientWidth + 1) return false;
    const { overflowX, direction } = getComputedStyle(node);
    if (!(overflowX === "auto" || overflowX === "scroll" || (node === document.scrollingElement && overflowX === "visible"))) return false;
    const most = node.scrollWidth - node.clientWidth;
    const at = direction === "rtl" ? most + node.scrollLeft : node.scrollLeft;
    return way > 0 ? at < most - 1 : at > 1;
  };
  addEventListener(
    "wheel",
    (event) => {
      if (Math.abs(event.deltaX) <= Math.abs(event.deltaY)) return;
      const begins = event.timeStamp - acrossAt > PAUSES_MS;
      acrossAt = event.timeStamp;
      const way = Math.sign(event.deltaX);
      if (begins) say({ kind: "across", way, free: !event.defaultPrevented && !event.composedPath().some((node) => goesAcross(node, way)) });
    },
    { passive: true },
  );

  // What plays. Some pages play what is nowhere in them (Spotify), so each is
  // known by its having been played.
  const known = new Set();
  const everyMedia = () => new Set([...document.querySelectorAll("video, audio"), ...known]);
  /** The film or the song that matters: one playing before one that is not, then the biggest. */
  const media = () => {
    const size = (element) => element.clientWidth * element.clientHeight;
    return [...everyMedia()].filter((element) => element.readyState > 0).sort((a, b) => a.paused - b.paused || size(b) - size(a))[0];
  };

  // How loud the page has what it plays is the page's own, and avalon can change
  // it from out of sight. YouTube counts it by itself, apart from how loud the film
  // was made; elsewhere it is the film's.
  const loud = Object.getOwnPropertyDescriptor(HTMLMediaElement.prototype, "volume");
  /** What avalon set, and what the page had before: a page may begin its next song with that again. */
  let asked = null;
  /** avalon turned it all the way down: it is still what plays. */
  let silenced = false;
  Object.defineProperty(HTMLMediaElement.prototype, "volume", {
    ...loud,
    set(value) {
      if (asked && Math.abs(value - asked.was) < 0.005) value = asked.to;
      else asked = null;
      loud.set.call(this, value);
    },
  });
  /** YouTube's player around it, if it is one. */
  const tube = (element) => {
    const player = element.closest?.(".html5-video-player");
    return typeof player?.getVolume === "function" && typeof player.setVolume === "function" ? player : null;
  };
  const volumeOf = (element) => {
    if (element.muted && !silenced) return 0;
    const volume = tube(element)?.getVolume();
    return Number.isFinite(volume) ? volume / 100 : element.volume;
  };

  // avalon shows what is heard, and has it go on out of sight. What is silent (a
  // picture that moves, a trailer without its sound) is not told of.
  const isHeard = (element) => !element.paused && !element.ended && (silenced || (!element.muted && element.volume > 0));
  /** Between two songs nothing plays for a moment: that is no end. */
  const PAUSE_MS = 1500;
  const answers = {};
  let heard = null;
  let telling = 0;
  const tellMedia = (sure) => {
    const now = [...everyMedia()].filter(isHeard).sort((a, b) => (b.duration || 0) - (a.duration || 0))[0];
    if (!now && !heard) return;
    if (!now && !sure && !heard.paused) return later(PAUSE_MS, true);
    // Paused by hand is told at once; ended or emptied, it is waited for the next.
    if (!now && !sure && (heard.ended || heard.readyState === 0)) return later(PAUSE_MS, true);
    heard = now ?? heard;
    const about = navigator.mediaSession?.metadata;
    const pictures = [...(about?.artwork ?? [])].sort((a, b) => parseInt(b.sizes) - parseInt(a.sizes));
    say({
      kind: "media",
      playing: !!now,
      // A player within a page has no name to go by: the page's own is.
      title: (about?.title || (window === top ? document.title : "")).slice(0, 200),
      artist: (about?.artist || "").slice(0, 200),
      picture: /^https:/.test(pictures[0]?.src ?? "") ? pictures[0].src : "",
      position: heard.currentTime || 0,
      duration: Number.isFinite(heard.duration) ? heard.duration : 0,
      volume: volumeOf(heard),
      canNext: !!answers.nexttrack || !!nextButton(),
      canPrevious: !!answers.previoustrack,
    });
  };
  const nextButton = () => {
    const button = document.querySelector(".ytp-next-button");
    return button?.getAttribute("aria-disabled") === "true" ? null : button;
  };
  const later = (ms, sure) => {
    clearTimeout(telling);
    telling = setTimeout(tellMedia, ms, sure);
  };
  const TOLD_ON = ["playing", "pause", "ended", "seeked", "durationchange", "volumechange", "emptied"];
  const follow = (element) => {
    if (known.has(element)) return;
    // Those that are done with are forgotten.
    for (const old of known) if (old.paused && old !== heard && !old.isConnected) known.delete(old);
    known.add(element);
    for (const event of TOLD_ON) element.addEventListener(event, () => later(60, false));
  };
  const play = HTMLMediaElement.prototype.play;
  HTMLMediaElement.prototype.play = function (...args) {
    follow(this);
    return play.apply(this, args);
  };
  addEventListener("playing", ({ target }) => target instanceof HTMLMediaElement && (follow(target), later(60, false)), true);
  // What it is called often comes after it has begun; and only the page knows what is next.
  const session = window.MediaSession?.prototype;
  const named = session && Object.getOwnPropertyDescriptor(session, "metadata");
  if (named?.set) {
    Object.defineProperty(session, "metadata", {
      ...named,
      set(value) {
        named.set.call(this, value);
        if (heard) later(60, false);
      },
    });
    const setActionHandler = session.setActionHandler;
    session.setActionHandler = function (action, handler) {
      setActionHandler.call(this, action, handler);
      answers[action] = handler;
    };
  }

  // Its own button first: the player then knows, and keeps its controls over the film.
  const FILLS = [".ytp-fullscreen-button", "[data-a-target='player-fullscreen-button']", "[data-uia='control-fullscreen-enter']"];
  /** The film with the controls around it: the largest of what is just as big as the film. */
  const player = (film) => {
    let whole = film;
    for (let around = film.parentElement; around && around !== document.body; around = around.parentElement) {
      if (Math.abs(around.clientWidth - film.clientWidth) > 8 || Math.abs(around.clientHeight - film.clientHeight) > 8) break;
      whole = around;
    }
    return whole;
  };

  const tasks = {
    pick({ index }) {
      if (!list) return;
      list.selectedIndex = index;
      list.dispatchEvent(new Event("input", { bubbles: true }));
      list.dispatchEvent(new Event("change", { bubbles: true }));
      list = null;
    },
    /** Into the page's own search, wherever it keeps it. */
    async search() {
      if (window !== top) return;
      if (document.fullscreenElement) await document.exitFullscreen().catch(() => {});
      let field = searchField();
      if (!field) topmost((element) => element.matches("button, a, [role=button], [role=link]"))?.click();
      // It may slide in, or be on a page of its own.
      for (let tries = 0; !field && tries < 12; tries++) {
        await wait(100);
        field = searchField();
      }
      if (!field) return say({ kind: "noSearch" });
      field.focus();
      field.select?.();
      say({ kind: "field", lines: false });
    },
    unfocus() {
      focused()?.blur?.();
    },
    reveal() {
      const field = focused();
      if (isField(field)) field.scrollIntoView({ block: "center", behavior: "smooth" });
    },
    fill() {
      if (document.fullscreenElement) return tasks.shrink();
      const film = media();
      if (!(film instanceof HTMLVideoElement) || !film.clientWidth) return;
      const button = FILLS.map((name) => document.querySelector(name)).find((found) => found?.offsetParent);
      if (button) button.click();
      else player(film).requestFullscreen().catch(() => {});
    },
    shrink() {
      if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
    },
    toggle() {
      const playing = media();
      if (playing?.paused) playing.play().catch(() => {});
      else playing?.pause();
    },
    pause() {
      for (const playing of everyMedia()) if (!playing.paused) playing.pause();
    },
    play() {
      heard?.play().catch(() => {});
    },
    next() {
      if (answers.nexttrack) answers.nexttrack({ action: "nexttrack" });
      else nextButton()?.click();
    },
    previous() {
      answers.previoustrack?.({ action: "previoustrack" });
    },
    seekTo({ position }) {
      if (heard) heard.currentTime = position;
    },
    /** `level`: 0 to 1. */
    volume({ level }) {
      if (!heard) return;
      silenced = level === 0;
      const player = tube(heard);
      if (player) {
        if (level > 0 && player.isMuted?.()) player.unMute();
        player.setVolume(Math.round(level * 100));
        // YouTube Music's own slider does not hear of it.
        for (const slider of document.querySelectorAll("#volume-slider, #expand-volume-slider")) slider.value = Math.round(level * 100);
      } else {
        if (level > 0) heard.muted = false;
        const was = asked?.was ?? heard.volume;
        asked = null;
        heard.volume = level;
        asked = { was, to: level };
      }
      later(60, false);
    },
    seek({ by }) {
      const playing = media();
      if (playing && Number.isFinite(playing.duration)) playing.currentTime = Math.min(Math.max(playing.currentTime + by, 0), playing.duration);
    },
  };
  host.addEventListener("message", ({ data }) => tasks[data?.task]?.(data));
})();
