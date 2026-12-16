// avalon's interface sounds. All original, drawn in code (no samples, no
// licences): soft glass bells and rounded ticks in E major, the same key as
// the theme's ambient, so everything sounds like one instrument.
// Agreed in dogovori.md ("Zvuk"); tune the recipes here.

import { touch } from "../input/haptics";
import { settings } from "../settings.svelte";
import { audioEngine } from "./engine";
import { bell, breath, note, pad, render, tick, tone } from "./synth";

// E major, the notes the bells use.
const E5 = note(76);
const GS5 = note(80);
const B5 = note(83);
const E6 = note(88);
const GS6 = note(92);
const B6 = note(95);
const E7 = note(100);

/** Each sound: its length in seconds and how to draw it. */
const RECIPES = {
  /** Cursor steps to the next item. */
  move: [0.12, (ctx, out) => tick(ctx, out, { gain: 0.085 })],

  /** Nowhere further to go: a muted knock. */
  bump: [
    0.2,
    (ctx, out) => {
      tone(ctx, out, { freq: 165, glideTo: 96, glide: 0.09, attack: 0.003, decay: 0.13, gain: 0.26 });
      tick(ctx, out, { freq: 660, gain: 0.03 });
    },
  ],

  /** A: two bells rising a fifth. */
  confirm: [
    1.1,
    (ctx, out) => {
      tick(ctx, out, { gain: 0.04 });
      bell(ctx, out, { freq: E6, decay: 0.7, gain: 0.07, pan: -0.1 });
      bell(ctx, out, { freq: B6, at: 0.055, decay: 0.9, gain: 0.055, pan: 0.1 });
    },
  ],

  /** B: the same bells falling, softer. */
  back: [
    0.9,
    (ctx, out) => {
      bell(ctx, out, { freq: B5, decay: 0.45, gain: 0.06, pan: 0.1 });
      bell(ctx, out, { freq: E5, at: 0.06, decay: 0.6, gain: 0.055, pan: -0.1 });
    },
  ],

  /** Entering a screen (Library, Settings, ...): a low, velvety breath with a warm fifth underneath. No bells. */
  enter: [
    0.9,
    (ctx, out) => {
      breath(ctx, out, { type: "lowpass", from: 260, to: 1100, attack: 0.14, decay: 0.38, gain: 0.05 });
      tone(ctx, out, { freq: note(64), attack: 0.07, decay: 0.55, gain: 0.03, pan: -0.1 });
      tone(ctx, out, { freq: note(71), at: 0.03, attack: 0.07, decay: 0.55, gain: 0.022, pan: 0.1 });
    },
  ],

  /** Leaving a screen: the same breath settling down, a fourth lower. */
  leave: [
    0.8,
    (ctx, out) => {
      breath(ctx, out, { type: "lowpass", from: 1000, to: 240, attack: 0.08, decay: 0.36, gain: 0.045 });
      tone(ctx, out, { freq: note(59), attack: 0.05, decay: 0.45, gain: 0.028, pan: 0.1 });
      tone(ctx, out, { freq: note(52), at: 0.03, attack: 0.05, decay: 0.5, gain: 0.024, pan: -0.1 });
    },
  ],

  /** A sheet of a manual turned over: paper brushing past, then laid down softly. */
  page: [
    0.9,
    (ctx, out) => {
      breath(ctx, out, { type: "bandpass", from: 1500, to: 4200, attack: 0.12, decay: 0.2, gain: 0.05, q: 0.7 });
      breath(ctx, out, { type: "bandpass", at: 0.22, from: 2600, to: 700, attack: 0.1, decay: 0.28, gain: 0.04, q: 0.6 });
      tone(ctx, out, { freq: 150, glideTo: 95, at: 0.36, attack: 0.02, decay: 0.14, gain: 0.03 });
    },
  ],

  /** The system menu opening: air rising and a quiet chord. */
  menuOpen: [
    1.3,
    (ctx, out) => {
      breath(ctx, out, { type: "bandpass", from: 500, to: 2600, attack: 0.16, decay: 0.3, gain: 0.05, q: 0.9 });
      [E5, B5, E6, GS6].forEach((freq, i) =>
        tone(ctx, out, { freq, at: 0.03 * i, attack: 0.07, decay: 1.0, gain: 0.03, pan: i * 0.15 - 0.2 }),
      );
    },
  ],

  /** The system menu closing: air falling. */
  menuClose: [
    0.9,
    (ctx, out) => {
      breath(ctx, out, { type: "bandpass", from: 2600, to: 450, attack: 0.05, decay: 0.32, gain: 0.04, q: 0.9 });
      [B5, E5].forEach((freq, i) => tone(ctx, out, { freq, at: 0.04 * i, attack: 0.03, decay: 0.55, gain: 0.03 }));
    },
  ],

  /** The pill switch turning on: the knob slides, then settles with a bright bell (the motion takes 520 ms). */
  toggleOn: [
    1.0,
    (ctx, out) => {
      breath(ctx, out, { type: "lowpass", from: 700, to: 1600, attack: 0.18, decay: 0.24, gain: 0.018 });
      tick(ctx, out, { at: 0.36, gain: 0.05 });
      bell(ctx, out, { freq: E6, at: 0.36, decay: 0.45, gain: 0.045 });
    },
  ],

  /** The pill switch turning off: the same slide, settling lower. */
  toggleOff: [
    1.0,
    (ctx, out) => {
      breath(ctx, out, { type: "lowpass", from: 1600, to: 700, attack: 0.18, decay: 0.24, gain: 0.018 });
      tick(ctx, out, { at: 0.36, freq: 1318, gain: 0.05 });
      bell(ctx, out, { freq: B5, at: 0.36, decay: 0.4, gain: 0.04 });
    },
  ],

  /** A game joins the library: three bells climbing. */
  add: [
    1.4,
    (ctx, out) =>
      [B5, E6, GS6].forEach((freq, i) =>
        bell(ctx, out, { freq, at: 0.07 * i, decay: 0.8, gain: 0.05, pan: i * 0.12 - 0.12 }),
      ),
  ],

  /** A game leaves the library: two bells settling down. */
  remove: [
    1.0,
    (ctx, out) => {
      tone(ctx, out, { freq: 150, glideTo: 100, attack: 0.004, decay: 0.12, gain: 0.12 });
      [E6, B5].forEach((freq, i) => bell(ctx, out, { freq, at: 0.07 * i, decay: 0.6, gain: 0.045 }));
    },
  ],

  /** Edit mode: a game lifted off the row. */
  pickup: [
    0.7,
    (ctx, out) => {
      tone(ctx, out, { freq: 494, glideTo: 740, glide: 0.1, attack: 0.012, decay: 0.2, gain: 0.06 });
      bell(ctx, out, { freq: E6, at: 0.05, decay: 0.4, gain: 0.03 });
    },
  ],

  /** Edit mode: the game set down in its new place. */
  drop: [
    0.8,
    (ctx, out) => {
      tone(ctx, out, { freq: 180, glideTo: 110, attack: 0.003, decay: 0.12, gain: 0.16 });
      tick(ctx, out, { freq: 1318, gain: 0.04 });
      bell(ctx, out, { freq: B5, at: 0.02, decay: 0.5, gain: 0.04 });
    },
  ],

  /** Starting a game: a shimmering climb over a warm swell. */
  launch: [
    3.2,
    (ctx, out) => {
      [E5, B5, E6, GS6, B6, E7].forEach((freq, i) =>
        bell(ctx, out, { freq, at: 0.07 * i, decay: 1.5, gain: 0.045, pan: i * 0.1 - 0.25 }),
      );
      pad(ctx, out, { notes: [64, 71, 76], attack: 0.45, release: 2.2, gain: 0.02, filter: [[0, 700], [0.5, 2400], [2.6, 900]] });
      breath(ctx, out, { type: "highpass", from: 5000, to: 8000, attack: 0.5, decay: 1.6, gain: 0.008 });
    },
  ],

  /** avalon waking up: a deep warm chord opening, then the signature bells. */
  startup: [
    5.6,
    (ctx, out) => {
      pad(ctx, out, {
        notes: [40, 47, 52, 56, 59, 63],
        attack: 1.6,
        hold: 0.6,
        release: 3.2,
        gain: 0.022,
        filter: [[0, 220], [2.2, 1900], [5.2, 700]],
      });
      tone(ctx, out, { freq: note(40), attack: 1.4, decay: 3.8, gain: 0.07 });
      breath(ctx, out, { type: "highpass", from: 4000, to: 7000, attack: 1.4, decay: 2.6, gain: 0.006 });
      bell(ctx, out, { freq: E6, at: 1.3, decay: 2.4, gain: 0.05, pan: -0.15 });
      bell(ctx, out, { freq: B6, at: 1.46, decay: 2.6, gain: 0.04, pan: 0.15 });
      bell(ctx, out, { freq: E7, at: 1.62, decay: 2.4, gain: 0.022 });
    },
  ],

  /** avalon going to sleep: the chord closing, bells walking down. */
  shutdown: [
    3.6,
    (ctx, out) => {
      pad(ctx, out, { notes: [52, 59, 64, 68], attack: 0.25, hold: 0.3, release: 2.6, gain: 0.02, filter: [[0, 1800], [3, 260]] });
      tone(ctx, out, { freq: note(40), attack: 0.3, decay: 2.8, gain: 0.05 });
      [B5, GS5, E5].forEach((freq, i) => bell(ctx, out, { freq, at: 0.1 + 0.25 * i, decay: 1.8, gain: 0.045 }));
    },
  ],
} satisfies Record<string, [number, (ctx: OfflineAudioContext, out: AudioNode) => void]>;

export type Sound = keyof typeof RECIPES;

const buffers = new Map<Sound, AudioBuffer>();
let loading: Promise<void> | null = null;
/** Who waits for a sound that is not drawn yet. */
const waiting = new Map<Sound, (() => void)[]>();

/** Draws every sound (the startup sound first). Safe to call more than once. */
export function loadSounds(): Promise<void> {
  loading ??= (async () => {
    const names = Object.keys(RECIPES) as Sound[];
    names.sort((a, b) => (a === "startup" ? -1 : b === "startup" ? 1 : 0));
    for (const name of names) {
      const [seconds, draw] = RECIPES[name];
      buffers.set(name, await render(seconds, draw));
      waiting.get(name)?.forEach((resolve) => resolve());
      waiting.delete(name);
    }
  })();
  return loading;
}

/** Resolves once `sound` is drawn (starting to draw them all if needed), without waiting for the rest. */
export function soundDrawn(sound: Sound): Promise<void> {
  void loadSounds();
  if (buffers.has(sound)) return Promise.resolve();
  return new Promise((resolve) => waiting.set(sound, [...(waiting.get(sound) ?? []), resolve]));
}

// Held keys repeat faster than this: one tick per step would turn into a buzz.
const MOVE_MIN_GAP_MS = 45;
let lastMove = 0;

/** Plays a sound now. Sounds not drawn yet are skipped. */
export function play(sound: Sound): void {
  const buffer = buffers.get(sound);
  if (!buffer) return;
  if (sound === "move") {
    const now = performance.now();
    if (now - lastMove < MOVE_MIN_GAP_MS) return;
    lastMove = now;
  }
  touch(sound);
  if (!settings.sounds) return;
  const { ctx, sfx } = audioEngine();
  const source = ctx.createBufferSource();
  source.buffer = buffer;
  // Steps vary a hair in pitch, so moving through a long row never sounds mechanical.
  if (sound === "move") source.playbackRate.value = 0.985 + Math.random() * 0.03;
  source.connect(sfx);
  source.start();
}

// While an input action is handled, the view may replace its default sound
// (`cue`); it plays once the view has decided.
let handling = false;
let pending: Sound | null = null;

/**
 * Sets the sound for what just happened. Inside an action this replaces the
 * action's default (null: silence); anywhere else it plays at once.
 */
export function cue(sound: Sound | null): void {
  if (handling) pending = sound;
  else if (sound) play(sound);
}

/** Runs an action's handler, then plays `sound` or whatever the handler cued instead. */
export function withSound(sound: Sound | null, handle: () => void): void {
  handling = true;
  pending = sound;
  try {
    handle();
  } finally {
    handling = false;
    const chosen = pending;
    pending = null;
    if (chosen) play(chosen);
  }
}
