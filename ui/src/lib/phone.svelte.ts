// The phones that are remotes (src-tauri/src/phone): who is connected, what the
// page in this window is at for them, and what they ask of it. While phones are
// not let in, nothing is told.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Typist } from "./browser/Keyboard.svelte";
import { songName, type Tags } from "./media.svelte";
import type { Ask, Playing, Shown, Writing } from "./phoneTalk";
import type { Player } from "./players.svelte";
import { sound } from "./sound.svelte";
import type { Game } from "./types";
import { imageSources } from "./api";

interface Phone {
  key: string;
  name: string;
  /** It has a cursor of its own. */
  plays: boolean;
}

/** What the screen with the code shows. */
export interface PhoneState {
  on: boolean;
  /** Where the code leads; null: this computer is on no network. */
  address: string | null;
  /** How many squares to a side, and the dark ones as an SVG path. */
  code: [number, string] | null;
  phones: Phone[];
}

export const phones = $state<{ on: boolean; all: Phone[] }>({ on: false, all: [] });

const NOTHING: PhoneState = { on: false, address: null, code: null, phones: [] };
const ask = (command: string) => async () => (await invoke<PhoneState | null>(command)) ?? NOTHING;
export const phoneState = ask("phone_state");
export const letPhonesIn = ask("phone_on");
export const letPhonesGo = ask("phone_off");
/** Another code: every phone has to read it again. */
export const renewCode = ask("phone_renew");

/** The keyboard that is open in this window, if one is. */
let open = $state.raw<{ typist: Typist; told: () => Omit<Writing, "turn">; turn: number } | null>(null);
let turns = 0;

/** A keyboard is open: a phone can write in its place. Returns what ends it. */
export function takeWriting(typist: Typist, told: () => Omit<Writing, "turn">): () => void {
  const mine = { typist, told, turn: ++turns };
  open = mine;
  return () => {
    if (open === mine) open = null;
  };
}

/** Told so late, many changes in a row are one. */
const GATHER_MS = 40;
/** A player this far (seconds) from where it was said to be has jumped. */
const JUMPED_S = 1.2;

/** Tells the phones what `show` gives, whenever that changes, and has `hear` answer them. Returns what ends it. */
export function sharePhone(show: () => Omit<Shown, "writing">, hear: (asked: Ask) => void): () => void {
  let last = "";
  let from: Playing | null = null;
  let telling = 0;

  /** Whether the phone would come to the same place by itself. */
  const goesOn = (now: Playing | null) => {
    if (!now || !from) return now === from;
    const then = from.position + (from.playing ? (now.at - from.at) / 1000 : 0);
    return Math.abs(then - now.position) < JUMPED_S;
  };

  const stop = $effect.root(() => {
    $effect(() => {
      if (!phones.on) return void (last = "");
      const shown: Shown = { writing: open && { turn: open.turn, ...open.told() }, ...show() };
      const without = JSON.stringify({ ...shown, playing: shown.playing && { ...shown.playing, position: 0, at: 0 } });
      if (without === last && goesOn(shown.playing)) return;
      last = without;
      from = shown.playing;
      clearTimeout(telling);
      telling = window.setTimeout(() => void invoke("phone_tell", { shown }).catch(() => {}), GATHER_MS);
    });
  });
  const heard = [
    listen<{ on: boolean; phones: Phone[] }>("phones", ({ payload }) => Object.assign(phones, { on: payload.on, all: payload.phones })),
    listen<Ask>("phone", ({ payload }) => answer(payload, hear)),
  ];
  phoneState().then(
    (now) => Object.assign(phones, { on: now.on, all: now.phones }),
    () => {},
  );
  return () => {
    stop();
    clearTimeout(telling);
    for (const listening of heard) void listening.then((unlisten) => unlisten());
  };
}

function answer(asked: Ask, hear: (asked: Ask) => void): void {
  switch (asked.ask) {
    case "loudness":
      if (sound.volume !== null) sound.volume = asked.level;
      return;
    case "write":
      for (let i = 0; i < asked.erase; i++) open?.typist.erase();
      if (asked.text) open?.typist.type(asked.text);
      return;
    case "enter":
      return open?.typist.enter();
    case "close":
      return open?.typist.close();
    default:
      hear(asked);
  }
}

/** A player as a phone shows it. `tags`: of the song, if it is one. */
export function playingOf(player: Player, seeks: boolean, tags?: Tags, game?: Game): Playing {
  const { what, moment } = player;
  const song = "song" in what ? what : null;
  const told = "song" in what ? null : what;
  return {
    name: player.name,
    title: song ? (song.song.title ?? songName(song.song.file, tags)) : told!.title,
    line: song ? ((song.song.title ? null : tags?.artist) ?? game?.title ?? "") : told!.line,
    picture: { pictures: song ? [...(tags?.picture ? [song.source.picture(song.song.file)] : []), ...imageSources(game?.artwork.cover ?? [])] : told!.pictures },
    wide: told?.wide ?? false,
    position: moment.position,
    duration: moment.duration,
    playing: player.playing,
    at: Math.round(Date.now() - performance.now() + moment.at),
    seeks,
    previous: player.previous !== undefined,
    next: player.next !== undefined,
  };
}

/** What a phone asks of what plays; false: it asked for something else. */
export function askPlayer(player: Player | null | undefined, asked: Ask, seek?: (to: number) => void): boolean {
  if (!player) return false;
  if (asked.ask === "toggle") player.toggle();
  else if (asked.ask === "previous") player.previous?.();
  else if (asked.ask === "next") player.next?.();
  else if (asked.ask === "seek") seek?.(asked.to);
  else return false;
  return true;
}
