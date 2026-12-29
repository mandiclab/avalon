// Everything that is open to be heard, each as a player of the one card in the
// View menu: the user's songs, the music of the games, a site out of sight, the
// page or the film in front. One is heard at a time: what begins pauses the rest.

import { convertFileSrc } from "@tauri-apps/api/core";
import { emitTo, listen } from "@tauri-apps/api/event";
import { artistOf, closeWeb, isVideo, nextWeb, openWeb, pauseWeb, previousWeb, sawPicture, seekWeb, setWebVolume, toggleWeb, web, type WebPlaying } from "./browser/playing.svelte";
import type { Site } from "./browser/sites.svelte";
import { say } from "./lang";
import { command, heard, media, positionNow, setVolume, songName, tagsOf, waiting, type Moment, type NowPlaying, type Source } from "./media.svelte";
import { parkSongs, resumeSongs, songs, songSource } from "./media/songs.svelte";
import { KIND } from "./media/kinds";
import { rest, songsShow } from "./quiet.svelte";
import { setSetting, settings } from "./settings.svelte";

/** Something a song is not: it says itself what it is. */
export interface Told {
  title: string;
  line: string;
  /** Candidate URLs, best first. */
  pictures: string[];
  /** Its picture is a film's or a video's; a song has its album's, a square one. */
  wide: boolean;
  /** Told its picture once it is there. */
  onSeen?: (picture: HTMLImageElement) => void;
}

export interface Player {
  id: "music" | "games" | "web" | "front";
  /** On a 24 grid. */
  sign: string;
  /** Its own sign stands for that one. */
  site?: Site;
  name: string;
  moment: Moment;
  playing: boolean;
  what: { song: NowPlaying; source: Source } | Told;
  toggle: () => void;
  /** Not there: there is nothing to go to. */
  previous?: () => void;
  next?: () => void;
  /** To this second of it. Not there: how long it is is not known. */
  seek?: (to: number) => void;
  /** Its own, 0 to 1, apart from the computer's. */
  volume: { level: number; set: (level: number) => void };
  /** To where it is seen whole; not there: to the player. */
  open?: () => void;
  close?: { label: string; run: () => void };
}

/** What pins one to the corner of Home: the music of the games apart from all the rest. */
export const homePin = (id: Player["id"]) => (id === "games" ? "gameMusicOnHome" : "playerOnHome");

export const SIGNS = {
  music: KIND.music.icon,
  // A game's case.
  games: "M4 3.5h16v17H4zM8 3.5v17M11 8h6M11 11.5h4",
  video: "M2.5 5.5h19v13h-19zM10 9v6l5-3z",
  film: KIND.films.icon,
};

/** The user's songs and the music of the games are as loud as each other: the volume of avalon's player. */
const ownVolume = () => ({ level: settings.player, set: setVolume });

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
    // Whoever has the player: they are gone along where they wait, too.
    seek: song.duration ? (position) => songSource.send({ action: "seek", position }) : undefined,
    volume: ownVolume(),
    open: songsShow() ? () => void rest("music") : undefined,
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
  return {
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
    seek: now.duration ? (position) => source.send({ action: "seek", position }) : undefined,
    volume: ownVolume(),
  };
}

/** What a page plays, as it says it. */
export function toldByPage(now: WebPlaying): Pick<Player, "sign" | "site" | "name" | "moment" | "playing" | "what"> {
  return {
    sign: SIGNS.video,
    site: { url: now.url, title: now.page, icon: now.icon },
    name: now.site,
    moment: { position: now.position, duration: now.duration || null, playing: now.playing, at: now.at },
    playing: now.playing,
    what: {
      title: now.title || now.page,
      line: artistOf(now) || now.site,
      pictures: now.picture ? [convertFileSrc(now.picture, "remote")] : [],
      wide: isVideo(now),
      onSeen: (picture) => sawPicture(now.picture, picture),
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
    seek: now.duration ? (to) => void seekWeb(to) : undefined,
    volume: { level: now.volume, set: (level) => void setWebVolume(level) },
    open: () => void openWeb(),
    close: { label: say.browser.close(now.site), run: () => void closeWeb() },
  };
}

/** The songs of avalon's own window, for the one over a page: it only shows them and passes on what is pressed. */
let elsewhere = $state.raw<Omit<Player, "volume"> | null>(null);
const loudElsewhere = () => ({
  level: settings.player,
  set: (level: number) => {
    setSetting("player", level);
    void emitTo("main", "music-volume", level);
  },
});

/** All there is in this window, the user's songs first. */
export const openPlayers = (): Player[] => [music() ?? (elsewhere && { ...elsewhere, volume: loudElsewhere() }), games(), site()].filter((player) => player !== null);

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
    listen<number>("music-seek", ({ payload }) => music()?.seek?.(payload)),
    listen<number>("music-volume", ({ payload }) => setVolume(payload)),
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
      seek: payload.duration ? (to) => void emitTo("main", "music-seek", to) : undefined,
    };
  });
  void listening.then(() => emitTo("main", "music-asked"));
  return () => void listening.then((unlisten) => unlisten());
}
