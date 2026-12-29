// avalon's audio graph: one context, two buses (sounds and ambient) sharing a
// soft room reverb, a gentle limiter, and a master that goes quiet whenever
// avalon is not in front (a game is running, another window has focus).
//
//   sfx ─────┬───────────────────────┐
//            └─ send ─┐              ├─ master ─ limiter ─ speakers
//   ambient ─┬────────┼─ reverb ─────┤
//            └─ send ─┘              │

import { DESIGNED_VOLUME, gainOf } from "../loudness";

/** Loudness of everything, 0 to 1. */
const MASTER_LEVEL = 0.9;
/** How much of each bus goes into the room. */
const SFX_REVERB_SEND = 0.22;
const AMBIENT_REVERB_SEND = 0.65;
const REVERB_SECONDS = 3.2;
/** How fast the master leaves and returns when avalon loses or gets focus (time constants, s). */
const AWAY_FADE = 0.15;
const BACK_FADE = 0.45;
/** Away for this long (ms), the fade is over and the sound itself rests: silence takes the processor's time too. */
const REST_MS = 2000;
/** How fast it follows the user's volume. */
const STEP_FADE = 0.03;

export interface Engine {
  ctx: AudioContext;
  sfx: GainNode;
  ambient: GainNode;
}

let engine: Engine | null = null;
let master: GainNode;
let present = true;
let poweredDown = false;

/** The audio graph, built on first use. */
export function audioEngine(): Engine {
  if (engine) return engine;
  const ctx = new AudioContext({ latencyHint: "interactive" });

  const limiter = ctx.createDynamicsCompressor();
  limiter.threshold.value = -10;
  limiter.knee.value = 8;
  limiter.ratio.value = 6;
  limiter.attack.value = 0.003;
  limiter.release.value = 0.25;
  limiter.connect(ctx.destination);

  master = ctx.createGain();
  master.gain.value = 0;
  master.connect(limiter);

  const reverb = ctx.createConvolver();
  reverb.buffer = roomImpulse(ctx, REVERB_SECONDS);
  reverb.connect(master);

  const bus = (send: number) => {
    const gain = ctx.createGain();
    gain.connect(master);
    const toRoom = ctx.createGain();
    toRoom.gain.value = send;
    gain.connect(toRoom).connect(reverb);
    return gain;
  };

  engine = { ctx, sfx: bus(SFX_REVERB_SEND), ambient: bus(AMBIENT_REVERB_SEND) };
  engine.sfx.gain.value = volumes.sfx;
  engine.ambient.gain.value = volumes.ambient;
  watchPresence();
  applyMaster(BACK_FADE);
  return engine;
}

const asMade = (volume: number) => gainOf(volume) / gainOf(DESIGNED_VOLUME);

// The user's volumes as gains (1: the level the sounds were made for); `all` is over both.
const volumes = { all: 1, sfx: 1, ambient: 1 };

/** Sets the volume of the interface sounds and of the ambient (loudness.ts). */
export function setVolumes(sfx: number, ambient: number): void {
  volumes.sfx = asMade(sfx);
  volumes.ambient = asMade(ambient);
  if (!engine) return;
  const now = engine.ctx.currentTime;
  engine.sfx.gain.setTargetAtTime(volumes.sfx, now, 0.03);
  engine.ambient.gain.setTargetAtTime(volumes.ambient, now, 0.08);
}

/** Sets the volume of everything avalon plays (1: whole). */
export function setMasterVolume(all: number): void {
  volumes.all = gainOf(all);
  applyMaster(STEP_FADE);
}

/** Everything fades to silence over `seconds` (leaving avalon). */
export function powerDown(seconds: number): void {
  poweredDown = true;
  const { ctx } = audioEngine();
  master.gain.cancelScheduledValues(ctx.currentTime);
  master.gain.setValueAtTime(master.gain.value, ctx.currentTime);
  master.gain.linearRampToValueAtTime(0, ctx.currentTime + seconds);
}

/** Back on after a power-down that did not happen (shutting down failed). */
export function powerUp(): void {
  poweredDown = false;
  applyMaster(BACK_FADE);
}

function applyMaster(timeConstant: number) {
  if (!engine) return;
  const { ctx } = engine;
  const target = present && !poweredDown ? MASTER_LEVEL * volumes.all : 0;
  master.gain.cancelScheduledValues(ctx.currentTime);
  master.gain.setTargetAtTime(target, ctx.currentTime, timeConstant);
}

/** avalon has stepped aside for a game: nothing sounds, whatever the window says of itself. */
let aside = false;
export function setAside(value: boolean): void {
  aside = value;
  updatePresence();
}

let updatePresence = () => {};
let resting = 0;

function watchPresence() {
  let front = present;
  const update = (now: boolean) => {
    front = now;
    const next = front && !aside;
    if (next === present) return;
    present = next;
    clearTimeout(resting);
    if (present) void engine?.ctx.resume();
    else resting = window.setTimeout(() => void engine?.ctx.suspend(), REST_MS);
    applyMaster(present ? BACK_FADE : AWAY_FADE);
  };
  updatePresence = () => update(front);
  window.addEventListener("blur", () => update(false));
  window.addEventListener("focus", () => update(true));
  document.addEventListener("visibilitychange", () => update(!document.hidden && document.hasFocus()));
}

/**
 * A small, soft room: stereo noise that dies away, getting darker as it goes
 * (high frequencies fade first, like a real space).
 */
function roomImpulse(ctx: BaseAudioContext, seconds: number): AudioBuffer {
  const rate = ctx.sampleRate;
  const length = Math.floor(rate * seconds);
  const impulse = ctx.createBuffer(2, length, rate);
  for (let channel = 0; channel < 2; channel++) {
    const data = impulse.getChannelData(channel);
    let low = 0;
    for (let i = 0; i < length; i++) {
      const t = i / rate;
      // One-pole low-pass whose cutoff falls with time.
      const darkness = Math.min(0.97, 0.25 + t * 0.35);
      low = low * darkness + (Math.random() * 2 - 1) * (1 - darkness);
      // Short fade-in avoids an early click; then an exponential tail.
      const envelope = Math.min(1, t / 0.012) * Math.exp(-t / (seconds * 0.28));
      data[i] = low * envelope * 2.2;
    }
  }
  return impulse;
}
