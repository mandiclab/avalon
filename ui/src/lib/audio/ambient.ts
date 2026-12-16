// The theme's ambient: a slow, quiet bed of sound made in code, part of the
// avalon theme. Soft chords drift from one to the next under a breathing
// filter, with an occasional far-away bell. It plays everywhere in avalon,
// the theme in view or a game's art, and fades out for any other music.
// Agreed in dogovori.md ("Zvuk").

import { audioEngine } from "./engine";
import { note } from "./synth";

/** Overall loudness of the ambient bed, 0 to 1. */
const LEVEL = 0.55;
/** How long it takes to come in and go out (time constants, s). */
const FADE_IN = 2.2;
const FADE_OUT = 0.6;
/** Faded out for this long (ms), it can no longer be heard: the whole bed goes, so silence costs the processor nothing. */
const GONE_MS = FADE_OUT * 8 * 1000;

// Emaj9, C#m11, Amaj9, Bsus2: open voicings, no thirds stacked low (MIDI notes).
const CHORDS = [
  [40, 47, 51, 56, 66],
  [37, 44, 47, 52, 54],
  [45, 52, 56, 59, 61],
  [47, 54, 59, 61, 66],
];
/** Each chord lasts this long and overlaps the next by `CROSSFADE`. */
const CHORD_SECONDS = 17;
const CROSSFADE = 7;
const VOICE_GAIN = 0.045;

// Bells high up, from the E major pentatonic, every 6 to 14 s.
const BELL_NOTES = [76, 78, 80, 83, 85, 88];
const BELL_GAP: [number, number] = [6, 14];
const BELL_GAIN = 0.016;

// The filter breathes open and closed very slowly.
const FILTER_HZ = 750;
const FILTER_SWING_HZ = 300;
const FILTER_BREATH_HZ = 0.04;

/** The bed as it plays: what it is made of, and what it does next. */
interface Bed {
  level: GainNode;
  stop: () => void;
}
let bed: Bed | null = null;
let active = false;
let going = 0;
/** It has played before: coming back it is at once what it was, not a first chord slowly coming in. */
let played = false;

/** Turns the ambient on or off (it fades either way). */
export function setAmbient(on: boolean): void {
  if (on === active) return;
  active = on;
  clearTimeout(going);
  if (on) bed ??= start();
  if (!bed) return;
  const { gain } = bed.level;
  const { ctx } = audioEngine();
  gain.cancelScheduledValues(ctx.currentTime);
  gain.setTargetAtTime(on ? LEVEL : 0, ctx.currentTime, on ? FADE_IN : FADE_OUT);
  if (on) return;
  going = window.setTimeout(() => {
    bed?.stop();
    bed = null;
  }, GONE_MS);
}

let chord = 0;

function start(): Bed {
  const { ctx, ambient } = audioEngine();

  const level = ctx.createGain();
  level.gain.value = 0;
  level.connect(ambient);

  const filter = ctx.createBiquadFilter();
  filter.type = "lowpass";
  filter.frequency.value = FILTER_HZ;
  filter.Q.value = 0.4;
  filter.connect(level);
  const breath = ctx.createOscillator();
  breath.frequency.value = FILTER_BREATH_HZ;
  const swing = ctx.createGain();
  swing.gain.value = FILTER_SWING_HZ;
  breath.connect(swing).connect(filter.frequency);
  breath.start();

  const voices = new Set<OscillatorNode>();
  let chordTimer = 0;
  let bellTimer = 0;
  /** The next chord comes in over the one before it; `since`: how long ago it began (s). */
  const nextChord = (since = 0) => {
    playChord(ctx, filter, CHORDS[chord], ctx.currentTime + 0.05 - since, voices);
    chord = (chord + 1) % CHORDS.length;
    chordTimer = window.setTimeout(nextChord, (CHORD_SECONDS - CROSSFADE - since) * 1000);
  };
  nextChord(played ? Math.min(CROSSFADE, ctx.currentTime) : 0);
  played = true;

  const nextBell = () => {
    if (active) playBell(ctx, level, ctx.currentTime + 0.05);
    const [min, max] = BELL_GAP;
    bellTimer = window.setTimeout(nextBell, (min + Math.random() * (max - min)) * 1000);
  };
  bellTimer = window.setTimeout(nextBell, BELL_GAP[0] * 1000);

  return {
    level,
    stop: () => {
      clearTimeout(chordTimer);
      clearTimeout(bellTimer);
      voices.forEach((voice) => voice.stop());
      breath.onended = () => level.disconnect();
      breath.stop();
    },
  };
}

/** Plays a chord from `at`; `voices` holds what still sounds of it. */
function playChord(ctx: AudioContext, out: AudioNode, notes: number[], at: number, voices: Set<OscillatorNode>) {
  const end = at + CHORD_SECONDS;
  notes.forEach((midi, i) => {
    const envelope = ctx.createGain();
    // Lower notes carry the bed; higher ones are only a colour.
    const gain = VOICE_GAIN * (i === 0 ? 1.2 : 1 - i * 0.12);
    envelope.gain.setValueAtTime(0, at);
    envelope.gain.linearRampToValueAtTime(gain, at + CROSSFADE);
    envelope.gain.setValueAtTime(gain, end - CROSSFADE);
    envelope.gain.linearRampToValueAtTime(0, end);
    const pan = ctx.createStereoPanner();
    pan.pan.value = (i / (notes.length - 1)) * 0.7 - 0.35;
    envelope.connect(pan).connect(out);
    for (const [type, cents] of [
      ["triangle", -4],
      ["sine", 5],
    ] as const) {
      const osc = ctx.createOscillator();
      osc.type = type;
      osc.frequency.value = note(midi);
      osc.detune.value = cents;
      osc.connect(envelope);
      osc.start(at);
      osc.stop(end + 0.05);
      voices.add(osc);
      osc.onended = () => voices.delete(osc);
    }
  });
}

function playBell(ctx: AudioContext, out: AudioNode, at: number) {
  const midi = BELL_NOTES[Math.floor(Math.random() * BELL_NOTES.length)];
  const pan = ctx.createStereoPanner();
  pan.pan.value = Math.random() * 1.2 - 0.6;
  pan.connect(out);
  for (const [ratio, share, decay] of [
    [1, 1, 3.2],
    [2, 0.25, 1.6],
    [3.01, 0.08, 0.9],
  ]) {
    const envelope = ctx.createGain();
    envelope.gain.setValueAtTime(0, at);
    envelope.gain.linearRampToValueAtTime(BELL_GAIN * share, at + 0.006);
    envelope.gain.exponentialRampToValueAtTime(0.0001, at + decay);
    envelope.connect(pan);
    const osc = ctx.createOscillator();
    osc.frequency.value = note(midi) * ratio;
    osc.connect(envelope);
    osc.start(at);
    osc.stop(at + decay + 0.05);
  }
}
