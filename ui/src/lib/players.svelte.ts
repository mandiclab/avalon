// Everything that is open to be heard, each as a player of the one card in the
// View menu: the user's songs, the music of the games, a site out of sight, the
// page or the film in front. One is heard at a time: what begins pauses the rest.

import { convertFileSrc } from "@tauri-apps/api/core";
import { emitTo, listen } from "@tauri-apps/api/event";
import { closeWeb, nextWeb, openWeb, pauseWeb, previousWeb, toggleWeb, web, type WebPlaying } from "./browser/playing.svelte";
import type { Site } from "./browser/sites.svelte";
import { say } from "./lang";
import { gameSongs, isTheme, playGameSong } from "./gameMusic/index.svelte";
import { command, heard, media, positionNow, songName, tagsOf, waiting, type Format, type Moment, type NowPlaying, type Source } from "./media.svelte";
import { parkSongs, playAt, resumeSongs, setRepeat, setShuffled, songs, songSource, type Repeat } from "./media/songs.svelte";
import { KIND } from "./media/kinds";
import { setSetting, settings } from "./settings.svelte";

/** Something a song is not: it says itself what it is. */
export interface Told {
  title: string;
  line: string;
  /** Candidate URLs, best first. */
  pictures: string[];
  /** Its picture is a film's. */
  wide: boolean;
  /** Its sign stands for a missing picture. */
  site?: Site;
}

/** A song of a list; what is null is in its tags. */
export interface Listed {
  file: string;
  title: string | null;
  artist: string | null;
  duration: number | null;
  format: Format | null;
}

/** What it goes through. */
export interface List {
  name: string;
  /** The game whose songs they are. */
  game?: string;
  count: number;
  /** The one on now; -1: it is not of the list. */
  at: number;
  song: (i: number) => Listed;
  play: (i: number) => void;
}

export interface Player {
  id: "music" | "games" | "web" | "front";
  /** On a 24 grid. */
  sign: string;
  name: string;
  moment: Moment;
  playing: boolean;
  what: { song: NowPlaying; source: Source } | Told;
  toggle: () => void;
  /** Not there: there is nothing to go to. */
  previous?: () => void;
  next?: () => void;
  /** To where it is seen whole. */
  open?: () => void;
  /** There is a full player for it, with a list. */
  list?: List;
  /** It does not end with the game that is chosen. */
  keep?: () => void;
  seek?: (to: number) => void;
  shuffle?: { on: boolean; set: (on: boolean) => void };
  repeat?: { how: Repeat; set: (how: Repeat) => void };
  close?: { label: string; run: () => void };
}

export const SIGNS = {
  music: KIND.music.icon,
  // A game's case.
  games: "M4 3.5h16v17H4zM8 3.5v17M11 8h6M11 11.5h4",
  video: "M2.5 5.5h19v13h-19zM10 9v6l5-3z",
  film: KIND.films.icon,
};

/** The user's songs, once some were played. */
function music(): Player | null {
  const song = songs.now;
  if (!song) return null;
  const playing = media.own && heard(media.now);
  const go = (action: "previous" | "next") => () => {
    if (!media.own) resumeSongs();
    command({ action });
  };
  return {
    id: "music",
    sign: SIGNS.music,
    name: songSource.name,
    moment: song,
    playing,
    what: { song, source: songSource },
    toggle: () => (playing ? command({ action: "pause" }) : resumeSongs()),
    previous: go("previous"),
    next: go("next"),
    list: {
      name: songs.name,
      count: songs.list.length,
      at: songs.at,
      song: (i) => {
        const { path: file, title, artist, duration, format } = songs.list[i];
        return { file, title, artist, duration, format };
      },
      play: playAt,
    },
    seek: (position) => {
      if (!media.own) resumeSongs();
      command({ action: "seek", position });
    },
    shuffle: { on: songs.shuffled, set: setShuffled },
    repeat: { how: songs.repeat, set: setRepeat },
  };
}

/** The music of the chosen game, or an addon's. */
function games(): Player | null {
  const desk = media.own ? waiting() : media;
  const { source, now } = desk ?? {};
  if (!source || !now) return null;
  const playing = !media.own && heard(now);
  /** It has the player to itself. */
  const alone = () => {
    parkSongs();
    if (web.now?.playing) pauseWeb();
  };
  const go = (action: "previous" | "next") => () => {
    alone();
    command({ action });
  };
  const own = source.id === "game-music" ? gameSongs() : null;
  return {
    ...(own && {
      list: {
        name: "",
        game: own.game,
        count: own.files.length,
        at: own.at,
        song: (i) => ({ file: own.files[i], title: isTheme(own.files[i]) ? say.gameMusic.theme : null, artist: null, duration: null, format: null }),
        play: (i) => {
          alone();
          playGameSong(own.files[i]);
        },
      },
      seek: (position) => {
        alone();
        command({ action: "seek", position });
      },
      keep: () => source.send({ action: "keep" }),
      shuffle: { on: settings.gameMusicShuffle, set: (on) => setSetting("gameMusicShuffle", on) },
    }),
    id: "games",
    sign: SIGNS.games,
    name: source.name,
    moment: now,
    playing,
    what: { song: now, source },
    toggle: () => {
      if (playing) return command({ action: "pause" });
      alone();
      command({ action: "resume" });
    },
    previous: go("previous"),
    next: go("next"),
  };
}

/** What a page plays, as it says it. */
export function toldByPage(now: WebPlaying): Pick<Player, "sign" | "name" | "moment" | "playing" | "what"> {
  return {
    sign: SIGNS.video,
    name: now.site,
    moment: { position: now.position, duration: now.duration || null, playing: now.playing, at: now.at },
    playing: now.playing,
    what: {
      title: now.title || now.page,
      line: now.artist || now.site,
      pictures: now.picture ? [convertFileSrc(now.picture, "remote")] : [],
      wide: now.picture !== "",
      site: { url: now.url, title: now.page, icon: now.icon },
    },
  };
}

function site(): Player | null {
  const { now } = web;
  if (!now) return null;
  return {
    id: "web",
    ...toldByPage(now),
    toggle: () => void toggleWeb(),
    previous: now.canPrevious ? () => void previousWeb() : undefined,
    next: now.canNext ? () => void nextWeb() : undefined,
    open: () => void openWeb(),
    close: { label: say.browser.close(now.site), run: () => void closeWeb() },
  };
}

/** The songs of avalon's own window, for the one over a page: it only shows them and passes on what is pressed. */
let elsewhere = $state.raw<Player | null>(null);

/** All there is in this window, the user's songs first. */
export const openPlayers = (): Player[] => [music() ?? elsewhere, games(), site()].filter((player) => player !== null);

const OVER = "browser";
type Sent = Pick<Player, "name" | "playing"> & { told: Told; position: number; duration: number | null };
type Pressed = "toggle" | "previous" | "next";

/** Tells the window over a page what the user's songs are at, and does what is pressed there. */
export function shareMusic(): () => void {
  const send = async () => {
    const player = music();
    if (!player || !("song" in player.what)) return emitTo(OVER, "music", null);
    const { song, source } = player.what;
    const tags = await tagsOf(song.file, source);
    const sent: Sent = {
      name: player.name,
      playing: player.playing,
      told: { title: song.title ?? songName(song.file, tags), line: tags.artist ?? "", pictures: tags.picture ? [source.picture(song.file)] : [], wide: false },
      position: positionNow(song),
      duration: song.duration,
    };
    return emitTo(OVER, "music", sent);
  };
  const stop = $effect.root(() => {
    $effect(() => void send().catch(() => {}));
  });
  const heard = [
    listen("music-asked", () => void send().catch(() => {})),
    listen<Pressed>("music-pressed", ({ payload }) => music()?.[payload]?.()),
  ];
  return () => {
    stop();
    for (const listening of heard) void listening.then((unlisten) => unlisten());
  };
}

/** Those songs, in the window over a page; `quiet` pauses that page once they are to be heard. */
export function followMusic(quiet: () => void): () => void {
  const press = (pressed: Pressed) => () => {
    if (pressed !== "toggle" || !elsewhere?.playing) quiet();
    void emitTo("main", "music-pressed", pressed);
  };
  const listening = listen<Sent | null>("music", ({ payload }) => {
    elsewhere = payload && {
      id: "music",
      sign: SIGNS.music,
      name: payload.name,
      moment: { position: payload.position, duration: payload.duration, playing: payload.playing, at: performance.now() },
      playing: payload.playing,
      what: payload.told,
      toggle: press("toggle"),
      previous: press("previous"),
      next: press("next"),
    };
  });
  void listening.then(() => emitTo("main", "music-asked"));
  return () => void listening.then((unlisten) => unlisten());
}
