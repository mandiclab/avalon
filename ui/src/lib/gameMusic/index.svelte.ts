// Game Music: while a game is chosen its music plays, a source of the music
// player like any other (media.svelte.ts). avalon brings no songs: it makes a
// folder for every installed game, and the user puts theirs in it
// (crates/avalon-media/src/game_music.rs).
//
// Choosing a game plays its theme songs first, then its soundtrack, then the
// user tracks, and round again; shuffled, all of them mixed. The music comes in
// softly with its game and goes out when another one is chosen, and is quiet
// while a game runs or avalon is not in front, carrying on where it was when
// avalon is back. Y continues it: it plays on whatever game is chosen, until it
// is paused and another game with music is.
//
// Agreed in dogovori.md ("Game Music").

import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { untrack } from "svelte";
import { say } from "../lang";
import { corner, report, withdraw, type Command, type Source, type Tags } from "../media.svelte";
import { gamesMayPlay } from "../media/turn";
import { setSetting, settings } from "../settings.svelte";
import { stage } from "../stage.svelte";
import { startOf } from "./span";
import { Voice } from "./voice";

/** What plays at the player's full volume is still behind everything else. */
const VOLUME = 0.4;
const FADE_IN_MS = 1500;
const FADE_OUT_MS = 1000;
/** A pause, or carrying on: quick, it answers a press. */
const PRESS_MS = 300;
/** A skip: the song playing fades away as the next one comes in. */
const CHANGE_OUT_MS = 450;
const CHANGE_IN_MS = 500;
/** Back within this far into a song goes to the one before; further, the song starts again. */
const RESTART_S = 3;

/** A game's songs, as paths in the folder of them all. */
interface GameSongs {
  game: string;
  /** Two games of one name share it. */
  folder: string;
  theme: string[];
  soundtrack: string[];
  userTracks: string[];
}

/** The three folders of a game in playing order, each with the setting that lets it play. */
const PARTS = [
  ["theme", "gameMusicTheme"],
  ["soundtrack", "gameMusicSoundtrack"],
  ["userTracks", "gameMusicUserTracks"],
] as const;

/** The music playing. */
interface Session {
  game: string;
  folder: string;
  queue: string[];
  at: number;
  voice: Voice | null;
  /** The one after it, already loading. */
  next: Voice | null;
  /** Songs in a row that could not be played. */
  failures: number;
  /** Continued with Y. */
  pinned: boolean;
  /** Paused in the player. */
  held: boolean;
}

let root = "";
let library = new Map<string, GameSongs>();
let session: Session | null = null;
/** The songs of the game that is heard, in the order of its folders. */
let shown = $state.raw<{ game: string; files: string[]; at: number } | null>(null);
export const gameSongs = () => shown;
let active = false;
let level = 0;
/** The covers of the songs, once their tags are read. */
const covers = new Map<string, string>();

const urlOf = (file: string) => convertFileSrc(`${root}/${file}`);
const loud = () => VOLUME * level;

const source: Source = {
  id: "game-music",
  name: say.gameMusic.name,
  send,
  tags: async (file) => {
    const { cover, ...tags } = await invoke<Tags & { cover: string | null }>("game_music_song", { file });
    if (cover) covers.set(file, convertFileSrc(cover));
    return { ...tags, picture: cover !== null };
  },
  picture: (file) => covers.get(file) ?? "",
};

/** Plays this one of them now. */
export function playGameSong(file: string): void {
  const s = session;
  if (!s?.voice) return;
  const at = s.queue.indexOf(file, s.at);
  if (at < 0) s.queue.splice(s.at + 1, 0, file);
  if (at !== s.at) return skip(s, s.voice, at < 0 ? 1 : at - s.at);
  s.voice.seek(0);
  resume(s, s.voice);
}

/** Opens the folder of the songs on the computer. */
export const openSongsFolder = () => invoke<void>("game_music_open_folder");

/** Runs it for as long as avalon does, while it is switched on; returns what ends that. */
export function watchGameMusic(): () => void {
  let stop = () => {};
  let ended = false;
  takeOver()
    .catch(() => {})
    .then(() => {
      if (ended) return;
      stop = $effect.root(() => {
        $effect(() => {
          if (settings.gameMusic) return run();
        });
      });
    });
  return () => {
    ended = true;
    stop();
  };
}

/** It was an addon once: how the user had it set then is told once. */
async function takeOver(): Promise<void> {
  const before = await invoke<{ enabled: boolean; settings: Record<string, unknown> } | null>("game_music_before");
  if (!before) return;
  setSetting("gameMusic", before.enabled);
  const names = {
    theme: "gameMusicTheme",
    soundtrack: "gameMusicSoundtrack",
    "user-tracks": "gameMusicUserTracks",
    shuffle: "gameMusicShuffle",
    corner: "gameMusicCorner",
  } as const;
  for (const [was, is] of Object.entries(names)) {
    const value = before.settings[was];
    if (typeof value === "boolean") setSetting(is, value);
  }
}

/** Switched on, inside an effect: what it follows. Returns what switches it off. */
function run(): () => void {
  let on = true;
  active = untrack(gamesMayPlay);
  const look = async () => {
    const music = await invoke<{ folder: string; games: GameSongs[] }>("game_music_songs");
    if (!on) return;
    root = music.folder;
    library = new Map(music.games.map((songs) => [songs.game, songs]));
    choose();
  };
  // Folders for the new games afterwards, so the music is never kept waiting for them.
  void look().then(() => invoke("game_music_make_folders")).catch(() => {});

  $effect(() => {
    const shown = settings.gameMusicCorner;
    untrack(() => corner(source, shown));
  });
  $effect(() => {
    void stage.game;
    untrack(choose);
  });
  $effect(() => {
    const now = gamesMayPlay();
    untrack(() => {
      if (now === active) return;
      active = now;
      if (!active) {
        session?.voice?.fade(0, FADE_OUT_MS);
        return tell();
      }
      // Back in avalon: the music carries on at once.
      if (session?.voice?.span && !session.held) session.voice.play(loud(), FADE_IN_MS);
      tell();
      // Some may have been added meanwhile.
      look().catch(() => {});
    });
  });
  let first = true;
  $effect(() => {
    for (const [, setting] of PARTS) void settings[setting];
    void settings.gameMusicShuffle;
    if (first) return void (first = false);
    untrack(() => {
      if (session) rearrange(session);
      // A game with nothing playing may have something to play now.
      if (!session) choose();
    });
  });

  return () => {
    on = false;
    if (session) end(session);
    library = new Map();
    withdraw(source.id);
  };
}

// ---------------------------------------------------------------- the order

/** What may play of a game's music: the parts that are switched on, in playing order. */
const playable = (songs: GameSongs): string[] => PARTS.flatMap(([part, setting]) => (settings[setting] ? songs[part] : []));

const arranged = (files: string[]): string[] => (settings.gameMusicShuffle ? mixed(files) : files);

/** In a random order. */
function mixed(files: string[]): string[] {
  const out = [...files];
  for (let i = out.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [out[i], out[j]] = [out[j], out[i]];
  }
  return out;
}

/** One round of a game's music; a shuffled round never opens with the song just played. */
function round(songs: GameSongs, last: string | null = null): string[] {
  const queue = arranged(playable(songs));
  if (settings.gameMusicShuffle && queue.length > 1 && queue[0] === last) [queue[0], queue[1]] = [queue[1], queue[0]];
  return queue;
}

// ---------------------------------------------------------------- the player

/** It is one of the themes of the game that is heard. */
export const isTheme = (file: string): boolean => !!session && !!library.get(session.game)?.theme.includes(file);

/** Tells the player what is playing. */
function tell(): void {
  const voice = session?.voice;
  const songs = session && library.get(session.game);
  if (!session || !voice) {
    shown = null;
    return report(source, null);
  }
  // A song still being measured is told once it starts.
  if (!voice.span) return;
  const files = songs ? playable(songs) : [];
  shown = { game: session.game, files, at: files.indexOf(voice.file) };
  report(source, {
    file: voice.file,
    // A theme is just that, whatever its file is called.
    title: isTheme(voice.file) ? say.gameMusic.theme : null,
    game: session.game,
    position: voice.position,
    duration: Number.isFinite(voice.end) ? voice.end - voice.span.start : null,
    playing: !voice.audio.paused && !session.held && active,
    pinned: session.pinned,
  });
}

const voiceOf = (file: string) => new Voice(file, urlOf(file), (voice) => session?.voice === voice && tell());

function send(order: Command): void {
  if (order.action === "volume") return setLevel(order.level);
  const s = session;
  if (!s?.voice) return;
  switch (order.action) {
    case "pause":
      if (s.held) return;
      s.held = true;
      s.voice.fade(0, PRESS_MS);
      return tell();
    case "continue":
      s.pinned = true;
      return resume(s, s.voice);
    case "keep":
      s.pinned = true;
      return tell();
    case "resume":
      return resume(s, s.voice);
    case "seek":
      return s.voice.seek(order.position);
    case "next":
      return skip(s, s.voice, 1);
    case "previous":
      return skip(s, s.voice, -1);
  }
}

function resume(s: Session, voice: Voice): void {
  s.held = false;
  if (active && voice.span) voice.play(loud(), PRESS_MS);
  tell();
}

/** The player's volume: what plays follows it at once. */
function setLevel(value: number): void {
  level = value;
  const voice = session?.voice;
  if (voice && !session!.held && active && !voice.audio.paused) voice.setVolume(loud());
}

/** On to the song after (`step` 1) or back to the one before (-1). */
function skip(s: Session, voice: Voice, step: number): void {
  s.held = false;
  if (step < 0 && (voice.position > RESTART_S || s.at === 0)) {
    voice.seek(0);
    if (active) voice.play(loud(), 0);
    return;
  }
  if (s.at + step >= s.queue.length) return;
  s.voice = null;
  voice.fade(0, CHANGE_OUT_MS, true);
  s.at += step;
  void play(s, CHANGE_IN_MS);
}

// ---------------------------------------------------------------- playing

/** Follows the chosen game: its music starts, or the old one fades away. */
function choose(): void {
  const songs = stage.game ? library.get(stage.game.id) : undefined;
  // Continued music plays on, unless it was paused and a game with music is chosen.
  if (session?.pinned && (!session.held || !songs)) return;
  if (session && !session.pinned && songs?.folder === session.folder) return;
  if (session) end(session);
  const queue = songs ? round(songs) : [];
  if (!songs || queue.length === 0) return tell();
  const { game, folder } = songs;
  session = { game, folder, queue, at: 0, voice: null, next: null, failures: 0, pinned: false, held: false };
  void play(session, FADE_IN_MS);
}

/** It goes out, and nothing plays. */
function end(s: Session): void {
  s.voice?.fade(0, FADE_OUT_MS, true);
  s.next?.release();
  s.voice = s.next = session = null;
}

/** Plays the song at `s.at`, coming in over `fadeIn` ms (0: straight on), `startIn` ms after the player is told it is next. */
async function play(s: Session, fadeIn: number): Promise<void> {
  const file = s.queue[s.at];
  const previous = s.voice;
  const voice = [previous, s.next].find((one) => one?.file === file) ?? voiceOf(file);
  for (const other of [previous, s.next]) if (other !== voice) other?.release();
  s.voice = voice;
  s.next = null;
  await voice.ready();
  /** Skipped again or another game chosen meanwhile: it is no longer this one's turn. */
  const passed = () => session !== s || s.voice !== voice;
  if (passed()) return;
  voice.seek(0);
  voice.audio.addEventListener("playing", () => (s.failures = 0), { once: true });
  voice.ended = () => advance(s);
  if (active && !s.held) voice.play(loud(), fadeIn);
  tell();
  // The next round is lined up before this one ends, so its first song can load.
  const songs = library.get(s.game);
  if (s.at === s.queue.length - 1 && songs) {
    s.queue = [...s.queue.slice(s.at), ...round(songs, file)];
    s.at = 0;
  }
  prepare(s);
}

/** Starts loading (and finding the start of) the song after the current one. */
function prepare(s: Session): void {
  const file = s.queue[s.at + 1];
  if (!file || file === s.voice?.file) return;
  s.next = voiceOf(file);
  void startOf(s.next.url);
}

/** The song is over: on to the next one. */
function advance(s: Session): void {
  if (session !== s) return;
  // Unreadable files are skipped. If none can be read, or none may play any more, the music ends.
  const unread = s.voice?.audio.error && ++s.failures >= s.queue.length;
  if (unread || s.at + 1 >= s.queue.length) {
    end(s);
    return tell();
  }
  s.at += 1;
  void play(s, 0);
}

/**
 * A setting changed: the songs still to come are put in the new order, the parts switched
 * off left out and those switched on taken in. The song playing finishes either way.
 */
function rearrange(s: Session): void {
  const songs = library.get(s.game);
  if (!songs) return;
  const now = s.queue[s.at];
  const due = s.queue.slice(s.at + 1);
  const coming = playable(songs).filter((file) => file !== now || due.includes(file));
  s.queue = [...s.queue.slice(0, s.at + 1), ...arranged(coming)];
  s.next?.release();
  s.next = null;
  prepare(s);
}
