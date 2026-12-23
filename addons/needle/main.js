// Needle: while a game is chosen on avalon's home row, its music plays.
//
// Every game has a folder in `music`, named after the game as avalon shows it
// (case, spaces and punctuation do not matter), with three folders inside:
//
//   music/Grand Theft Auto San Andreas/theme/         the game's theme songs
//   music/Grand Theft Auto San Andreas/soundtrack/    the rest of its music
//   music/Grand Theft Auto San Andreas/user tracks/   the player's own songs
//
// Every installed game gets its folder, with the three inside, by itself.
// Choosing a game plays its themes first, then its soundtrack, then the user
// tracks, and round again. The addon's options in avalon have Theme,
// Soundtrack and User tracks (each on: those songs play) and Shuffle (all of
// them mixed). FLAC, MP3, OGG, OPUS, WAV and M4A all play.
//
// Music fades in when its game is chosen and out when another one is, and goes
// quiet while a game runs or avalon is not in front, carrying on where it was
// when avalon is back. Songs follow each other back to back: many files open
// or close with silence, so each song is measured and plays from its first
// sound to its last.
//
// avalon's music player (View, M) shows what plays and how far; a theme
// shows as "Theme song". Y continues it: its game's music plays on whatever
// game is chosen, until it is paused and another game with music is chosen.
// In the player X pauses, the bumpers skip, left and right seek.

const ROOT = "music";
const THEME_SONG = { sr: "Tema igre" }[avalon.language] ?? "Theme song";
/** The three folders in each game's folder, in playing order, by what they hold. */
const PARTS = { themes: "theme", soundtrack: "soundtrack", users: "user tracks" };
/** Full volume; the player's volume (0 to 1, from avalon, which starts at 0.3) is a share of it. */
const VOLUME = 0.4;
let level = 0.3;
const loud = () => VOLUME * level;
const FADE_IN_MS = 1500;
const FADE_OUT_MS = 1000;
/** A skip, or a song picked in the player: quick, it answers a press. */
const SKIP_MS = 300;
/**
 * A skip in avalon's player: the song playing fades away as the arm lifts,
 * and the next one comes in as the needle lands on it (avalon says when).
 */
const CHANGE_OUT_MS = 450;
const CHANGE_IN_MS = 500;
/** Back within this far into a song starts it again; further, the song before. */
const RESTART_S = 3;
const AUDIO = /\.(mp3|flac|ogg|oga|opus|wav|m4a|aac|webm)$/i;

/** Quieter than this (-50 dBFS) counts as silence. */
const SILENCE = 10 ** (-50 / 20);
/** Kept before the first sound, so its attack is never clipped (s). */
const LEAD_IN = 0.04;
/** Songs are measured at this rate: plenty to find silence, little memory. */
const MEASURE_RATE = 8000;
/** How much of a file is read to find its first sound: some 20 s of a song, decoded in a moment. */
const HEAD_BYTES = 512 * 1024;
/** Where a song's sound ends is looked for once it has played this long, not while games are only passed by. */
const SETTLED_MS = 2500;
/** Longer files (a whole radio station) play as they are, never decoded (s). */
const MEASURE_LIMIT = 15 * 60;
/** Played from start to end, as it is. */
const WHOLE = { start: 0, end: Infinity };

/** Lowercase letters and digits only: what is left of a name for matching. */
const simplify = (name) => name.toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");
const url = (path) => path.split("/").map(encodeURIComponent).join("/");

/** Each game's music by its simplified folder name: { themes, soundtrack, users } (paths). */
let library = new Map();
/** avalon's game ids -> their music's simplified folder names. */
let ids = new Map();
/** Which of the three play (the Theme, Soundtrack and User tracks settings), and Shuffle. */
let playing = { themes: true, soundtrack: true, users: true };
let shuffle = false;
let game = null;
let active = true;
/**
 * The music playing: its game (`key` of the library, `game` id), the
 * `queue` of paths and where it is (`at`), the `voice` playing and the
 * `next` one already loading. `pinned`: picked in the player; `held`:
 * paused there.
 */
let session = null;

async function loadLibrary() {
  const games = await avalon.folders(ROOT);
  const entries = await Promise.all(
    games.map(async (name) => {
      const parts = Object.entries(PARTS).map(async ([part, folder]) => [part, await songsIn(`${ROOT}/${name}/${folder}`)]);
      return [simplify(name), Object.fromEntries(await Promise.all(parts))];
    }),
  );
  const count = (entry) => Object.keys(PARTS).reduce((sum, part) => sum + entry[part].length, 0);
  library = new Map(entries.filter(([, entry]) => count(entry) > 0));
  await offerAlbums();
}

/** Tells avalon's player every game's songs, in playing order (all of them, whatever is switched off). */
async function offerAlbums() {
  ids = new Map();
  const albums = [];
  for (const game of await avalon.games()) {
    const key = simplify(game.title);
    const entry = library.get(key);
    if (!entry) continue;
    ids.set(game.id, key);
    albums.push({ game: game.id, files: Object.keys(PARTS).flatMap((part) => entry[part]) });
  }
  await avalon.media.albums(albums);
}

async function songsIn(dir) {
  const names = await avalon.files(dir);
  return names.filter((name) => AUDIO.test(name)).map((name) => `${dir}/${name}`);
}

/** A game's title as a folder name: without what Windows does not allow in one. */
const folderName = (title) =>
  title
    .replace(/[<>:"/\\|?*\u0000-\u001f]/g, "")
    .replace(/[. ]+$/, "")
    .trim();

/**
 * Every installed game gets its folder with the three inside, ready to be
 * filled. A game that has a folder already (under any spelling) keeps it.
 */
async function layOutFolders() {
  const existing = new Map((await avalon.folders(ROOT)).map((name) => [simplify(name), name]));
  for (const game of await avalon.games()) {
    if (!game.installed || !simplify(game.title)) continue;
    const name = existing.get(simplify(game.title)) ?? folderName(game.title);
    await Promise.all(Object.values(PARTS).map((folder) => avalon.makeFolder(`${ROOT}/${name}/${folder}`)));
  }
}

// ---------------------------------------------------------------- the order

/** Mixed into a random order. */
function mixed(list) {
  const out = [...list];
  for (let i = out.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [out[i], out[j]] = [out[j], out[i]];
  }
  return out;
}

/** What may play of a game's music: the parts that are switched on, in playing order. */
const playable = (entry) => Object.keys(PARTS).flatMap((part) => (playing[part] ? entry[part] : []));

/**
 * `paths` (songs of `entry`) in playing order: themes, the soundtrack, the
 * user tracks; shuffled, all of them mixed (a new pick each time a game is chosen).
 */
function arrange(entry, paths) {
  const keep = new Set(paths);
  const ordered = Object.keys(PARTS).flatMap((part) => entry[part].filter((path) => keep.has(path)));
  return shuffle ? mixed(ordered) : ordered;
}

/** One round of a game's music; a shuffled round never opens with the song just played. */
function round(entry, last = null) {
  const queue = arrange(entry, playable(entry));
  const themed = (path) => entry.themes.includes(path);
  if (queue.length > 1 && queue[0] === last && themed(queue[0]) === themed(queue[1])) {
    [queue[0], queue[1]] = [queue[1], queue[0]];
  }
  return queue;
}

// ---------------------------------------------------------------- measuring

// Where each song's sound starts, and where it starts and ends, in seconds:
// path -> Promise<number>, path -> Promise<{ start, end }>.
const starts = new Map();
const spans = new Map();

/** Where a song's first sound is: read from the top of its file alone, so a song never waits to start. */
function startOf(path) {
  if (!starts.has(path)) starts.set(path, measureStart(path));
  return starts.get(path);
}

/** Where a song's sound starts and ends (decodes the whole song, once). */
function spanOf(path) {
  if (!spans.has(path)) spans.set(path, measure(path));
  return spans.get(path);
}

async function measureStart(path) {
  try {
    const head = await fetch(url(path), { headers: { Range: `bytes=0-${HEAD_BYTES - 1}` } });
    const span = audibleSpan(await decoded(await head.arrayBuffer()));
    if (span !== WHOLE) return span.start;
  } catch {
    // A kind of file that cannot be read in part.
  }
  return (await spanOf(path)).start;
}

async function measure(path) {
  try {
    if (!((await durationOf(path)) <= MEASURE_LIMIT)) return WHOLE;
    return audibleSpan(await decoded(await (await fetch(url(path))).arrayBuffer()));
  } catch {
    return WHOLE; // unreadable: played as it is
  }
}

const decoded = (bytes) => new OfflineAudioContext(1, 1, MEASURE_RATE).decodeAudioData(bytes);

/** The song's length in seconds, from its header only (NaN if unreadable). */
function durationOf(path) {
  return new Promise((resolve) => {
    const audio = new Audio();
    audio.preload = "metadata";
    const done = (seconds) => {
      resolve(seconds);
      audio.removeAttribute("src");
      audio.load();
    };
    audio.onloadedmetadata = () => done(audio.duration);
    audio.onerror = () => done(NaN);
    audio.src = url(path);
  });
}

function audibleSpan(buffer) {
  const channels = Array.from({ length: buffer.numberOfChannels }, (_, i) => buffer.getChannelData(i));
  const loud = (i) => channels.some((data) => Math.abs(data[i]) > SILENCE);
  let first = 0;
  while (first < buffer.length && !loud(first)) first++;
  if (first >= buffer.length) return WHOLE; // all silent
  let last = buffer.length - 1;
  while (last > first && !loud(last)) last--;
  return {
    start: Math.max(0, first / buffer.sampleRate - LEAD_IN),
    end: Math.min(buffer.duration, last / buffer.sampleRate + LEAD_IN),
  };
}

// ---------------------------------------------------------------- voices

/** One song, loading or playing. `ended` is called once when it is over. */
function voiceOf(path) {
  const audio = new Audio(url(path));
  audio.preload = "auto";
  audio.volume = 0;
  const voice = { path, audio, frame: 0, timer: 0, settling: 0, span: null, ended: null };
  const finish = () => {
    const ended = voice.ended;
    voice.ended = null;
    ended?.();
  };
  // The song's last sound is met on a timer set for it, so the next song
  // follows at once (the player's own time updates come only every 250 ms).
  const watch = () => {
    clearTimeout(voice.timer);
    const end = voice.span?.end ?? Infinity;
    if (!Number.isFinite(end)) return;
    const left = end - audio.currentTime;
    if (left <= 0.01) finish();
    else voice.timer = setTimeout(watch, left * 1000);
  };
  // Where its sound ends is found while it plays.
  const settle = async () => {
    const { end } = await spanOf(path);
    if (!voice.span || voice.span.end === end) return;
    voice.span.end = end;
    if (!audio.paused) watch();
    tell(voice);
  };
  audio.addEventListener("playing", () => {
    watch();
    tell(voice);
    clearTimeout(voice.settling);
    voice.settling = setTimeout(settle, SETTLED_MS);
  });
  // A song that loops is sent back while still playing, without a new "playing".
  audio.addEventListener("seeked", () => {
    if (!audio.paused) watch();
    tell(voice);
  });
  audio.addEventListener("pause", () => {
    clearTimeout(voice.timer);
    clearTimeout(voice.settling);
    tell(voice);
  });
  audio.addEventListener("ended", finish);
  audio.addEventListener("error", finish);
  return voice;
}

/** Lets go of a song at once (it is silent, or no longer wanted). */
function release(voice) {
  clearInterval(voice.frame);
  clearTimeout(voice.timer);
  clearTimeout(voice.settling);
  voice.ended = null;
  voice.audio.pause();
  voice.audio.removeAttribute("src");
  voice.audio.load();
}

// The addon's page is never seen, so animation frames are not to be counted
// on: the volume is stepped on a timer instead.
const FADE_STEP_MS = 16;

/** Eases the volume to `target`; once silent, pauses (or lets go with `releasing`). */
function fade(voice, target, ms, releasing = false) {
  clearInterval(voice.frame);
  const from = voice.audio.volume;
  const begin = performance.now();
  voice.frame = setInterval(() => {
    const t = Math.min((performance.now() - begin) / ms, 1);
    const eased = t < 0.5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2;
    voice.audio.volume = from + (target - from) * eased;
    if (t < 1) return;
    clearInterval(voice.frame);
    if (target > 0) return;
    if (releasing) release(voice);
    else voice.audio.pause();
  }, FADE_STEP_MS);
}

/** Plays a voice that is ready, fading in over `fadeIn` ms (0: straight at full volume). */
function sound(voice, fadeIn) {
  if (!fadeIn) {
    clearInterval(voice.frame);
    voice.audio.volume = loud();
  }
  voice.audio.play().catch(() => {});
  if (fadeIn) fade(voice, loud(), fadeIn);
}

// ---------------------------------------------------------------- the player

/** Tells avalon's player what is playing (if `voice` is given: only if it is what plays). */
function tell(voice) {
  const s = session;
  if (voice && s?.voice !== voice) return;
  if (!s?.voice) return avalon.media.playing(null);
  // A song still being measured is told once it starts.
  if (!s.voice.span) return;
  const { audio, span, path } = s.voice;
  const end = Number.isFinite(span.end) ? span.end : audio.duration;
  // A theme is just that, whatever its file is called.
  const theme = library.get(s.key)?.themes.includes(path);
  avalon.media.playing({
    file: path,
    title: theme ? THEME_SONG : null,
    game: s.game,
    position: Math.max(0, audio.currentTime - span.start),
    duration: Number.isFinite(end) ? end - span.start : null,
    playing: !audio.paused && !s.held && active,
    pinned: s.pinned,
  });
}

/** A song picked in the player: its game's music, from that song on, pinned. */
function pick(gameId, path) {
  const key = ids.get(gameId);
  const entry = key && library.get(key);
  if (!entry) return;
  if (session?.voice?.path === path) {
    session.pinned = true;
    resume(session);
    return;
  }
  const all = Object.keys(PARTS).flatMap((part) => entry[part]);
  const at = all.indexOf(path);
  if (at === -1) return;
  const ordered = [...all.slice(at), ...all.slice(0, at)];
  const queue = shuffle ? [path, ...mixed(ordered.slice(1))] : ordered;
  if (session) stop(session, SKIP_MS);
  session = { key, game: gameId, queue, at: 0, voice: null, next: null, failures: 0, pinned: true, held: false };
  play(session, SKIP_MS);
}

function hold(s) {
  if (!s.voice || s.held) return;
  s.held = true;
  fade(s.voice, 0, SKIP_MS);
  tell();
}

function resume(s) {
  if (!s.voice) return;
  s.held = false;
  if (active && s.voice.span) sound(s.voice, SKIP_MS);
  tell();
}

/** The player's volume: what plays follows it at once. */
function setLevel(value) {
  if (!Number.isFinite(value)) return;
  level = Math.min(Math.max(value, 0), 1);
  const voice = session?.voice;
  // Set straight (silent is still playing); a fade under way is cut short.
  if (voice && !session.held && active && !voice.audio.paused) {
    clearInterval(voice.frame);
    voice.audio.volume = loud();
  }
}

/** To `position` seconds into the song playing. */
function seek(s, position) {
  const voice = s.voice;
  if (!voice?.span || !Number.isFinite(position)) return;
  const end = Number.isFinite(voice.span.end) ? voice.span.end : voice.audio.duration;
  voice.audio.currentTime = Math.min(Math.max(voice.span.start + position, voice.span.start), end - 0.05);
}

/** On to the song after (`step` 1) or back to the one before (-1); the next starts `lands` ms after it is told. */
function skip(s, step, lands) {
  if (!s.voice) return;
  s.held = false;
  if (step < 0 && (s.voice.audio.currentTime - (s.voice.span?.start ?? 0) > RESTART_S || s.at === 0)) {
    s.voice.audio.currentTime = s.voice.span?.start ?? 0;
    if (active) sound(s.voice, 0);
    return;
  }
  if (s.at + step >= s.queue.length) return;
  const old = s.voice;
  s.voice = null;
  const waits = Number.isFinite(lands) && lands > 0;
  fade(old, 0, waits ? CHANGE_OUT_MS : SKIP_MS, true);
  s.at += step;
  if (waits) play(s, CHANGE_IN_MS, Math.min(lands, 10_000));
  else play(s, SKIP_MS);
}

avalon.on("media", (asked) => {
  if (asked?.action === "play") return pick(asked.game, asked.file);
  if (asked?.action === "volume") return setLevel(asked.level);
  if (!session) return;
  if (asked?.action === "continue") {
    session.pinned = true;
    resume(session);
  } else if (asked?.action === "seek") seek(session, asked.position);
  else if (asked?.action === "pause") hold(session);
  else if (asked?.action === "resume") resume(session);
  else if (asked?.action === "next") skip(session, 1, asked.lands);
  else if (asked?.action === "previous") skip(session, -1, asked.lands);
});

// ---------------------------------------------------------------- playing

/**
 * Follows the chosen game: its music starts, or the old one fades away.
 * Pinned music plays on, unless it was paused and a game with music is chosen.
 */
function choose() {
  const key = game ? simplify(game.title) : null;
  if (session?.pinned && (!session.held || !library.has(key))) return;
  if (key === session?.key && !session.pinned) return;
  if (session) stop(session);
  session = null;
  const entry = key && library.get(key);
  const queue = entry ? round(entry) : [];
  if (queue.length === 0) return tell();
  session = { key, game: game.id, queue, at: 0, voice: null, next: null, failures: 0, pinned: false, held: false };
  play(session, FADE_IN_MS);
}

function stop(s, ms = FADE_OUT_MS) {
  if (s.voice) fade(s.voice, 0, ms, true);
  if (s.next) release(s.next);
  s.voice = s.next = null;
}

/**
 * Plays the song at `s.at`, fading in over `fadeIn` ms (0: straight on),
 * `startIn` ms after avalon is told it is next (0: at once).
 */
async function play(s, fadeIn, startIn = 0) {
  const path = s.queue[s.at];
  const previous = s.voice;
  const voice = previous?.path === path ? previous : s.next?.path === path ? s.next : voiceOf(path);
  if (s.next && s.next !== voice) release(s.next);
  if (previous && previous !== voice) release(previous);
  s.voice = voice;
  s.next = null;
  voice.span ??= { start: await startOf(path), end: Infinity };
  // Another game may have been chosen while the song was measured.
  if (session !== s || s.voice !== voice) return;
  voice.audio.currentTime = voice.span.start;
  voice.audio.addEventListener("playing", () => (s.failures = 0), { once: true });
  voice.ended = () => advance(s);
  const start = () => {
    // Skipped again or another game chosen meanwhile: it is no longer this one's turn.
    if (session !== s || s.voice !== voice) return;
    if (active && !s.held && (startIn === 0 || voice.audio.paused)) sound(voice, fadeIn);
    tell();
  };
  // Waiting, avalon already shows it as the next song (not playing yet).
  if (startIn > 0) {
    tell();
    setTimeout(start, startIn);
  } else start();
  // The next round is lined up before this one ends, so its first song can load.
  const entry = library.get(s.key);
  if (s.at === s.queue.length - 1 && entry) {
    s.queue = [...s.queue.slice(s.at), ...round(entry, path)];
    s.at = 0;
  }
  prepare(s);
}

/** Starts loading (and finding the start of) the song after the current one. */
function prepare(s) {
  const path = s.queue[s.at + 1];
  if (!path || path === s.voice?.path) return;
  s.next = voiceOf(path);
  startOf(path);
}

/** The song is over: on to the next one. */
function advance(s) {
  if (session !== s) return;
  // Unreadable files are skipped; if none can be read, the music stops.
  if (s.voice?.audio.error && ++s.failures >= s.queue.length) {
    stop(s);
    session = null;
    return tell();
  }
  // Nothing left that may play (the user tracks were switched off): it ends.
  if (s.at + 1 >= s.queue.length) {
    stop(s);
    session = null;
    return tell();
  }
  s.at += 1;
  play(s, 0);
}

/**
 * A setting changed: the songs still to come are put in the new order, the
 * parts switched off left out and those switched on taken in (the song
 * playing finishes either way).
 */
function rearrange(s) {
  const entry = library.get(s.key);
  if (!entry) return;
  const allowed = playable(entry);
  const coming = s.queue.slice(s.at + 1).filter((path) => allowed.includes(path));
  coming.push(...allowed.filter((path) => !coming.includes(path) && path !== s.queue[s.at]));
  s.queue = [...s.queue.slice(0, s.at + 1), ...arrange(entry, coming)];
  if (s.next) release(s.next);
  s.next = null;
  prepare(s);
}

avalon.on("settings", (values) => {
  // Corner player: the small player avalon shows in the corner, or only the one in the View menu.
  avalon.media.corner?.(values.corner !== false);
  const next = { themes: values.theme !== false, soundtrack: values.soundtrack !== false, users: values["user-tracks"] !== false };
  const changed = shuffle !== (values.shuffle === true) || Object.keys(PARTS).some((part) => playing[part] !== next[part]);
  playing = next;
  shuffle = values.shuffle === true;
  if (!changed) return;
  if (session) rearrange(session);
  // A game with nothing playing may have something to play now.
  if (!session?.voice) choose();
});

avalon.on("game", (chosen) => {
  game = chosen;
  choose();
});

avalon.on("active", async (isActive) => {
  if (isActive === active) return;
  active = isActive;
  if (!active) {
    if (session?.voice) fade(session.voice, 0, FADE_OUT_MS);
    tell();
    return;
  }
  // Back in avalon: the music carries on at once.
  if (session?.voice?.span && !session.held) sound(session.voice, FADE_IN_MS);
  tell();
  // Some may have been added meanwhile.
  await loadLibrary();
  if (active && !session?.voice) choose();
});

loadLibrary().then(choose);
// Afterwards, so the music is never kept waiting for it.
layOutFolders().catch((error) => console.error(error));
