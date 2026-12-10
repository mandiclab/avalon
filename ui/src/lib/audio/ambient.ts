// The theme's ambient: a slow, quiet bed of sound made in code, part of the
// avalon theme. Soft chords drift from one to the next under a breathing
// filter, with an occasional far-away bell. It plays while the theme is in
// view and fades out when a game's art covers it (room for the Game Music addon).
// Agreed in dogovori.md ("Zvuk").

import { audioEngine } from "./engine";
import { note } from "./synth";

/** Overall loudness of the ambient bed, 0 to 1. */
const LEVEL = 0.55;
/** How long it takes to come in and go out (time constants, s). */
const FADE_IN = 2.2;
const FADE_OUT = 0.9;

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

let level: GainNode | null = null;
let running = false;
let active = false;

/** Turns the ambient on or off (it fades either way). */
export function setAmbient(on: boolean): void {
  if (on === active) return;
  active = on;
  if (on) start();
  if (!level) return;
  const { ctx } = audioEngine();
  level.gain.cancelScheduledValues(ctx.currentTime);
  level.gain.setTargetAtTime(on ? LEVEL : 0, ctx.currentTime, on ? FADE_IN : FADE_OUT);
}

function start() {
  if (running) return;
  running = true;
  const { ctx, ambient } = audioEngine();

  level = ctx.createGain();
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

  let chord = 0;
  const nextChord = () => {
    playChord(ctx, filter, CHORDS[chord], ctx.currentTime + 0.05);
    chord = (chord + 1) % CHORDS.length;
    later(nextChord, (CHORD_SECONDS - CROSSFADE) * 1000);
  };
  nextChord();

  const nextBell = () => {
    if (active) playBell(ctx, level!, ctx.currentTime + 0.05);
    const [min, max] = BELL_GAP;
    later(nextBell, (min + Math.random() * (max - min)) * 1000);
  };
  later(nextBell, BELL_GAP[0] * 1000);
}

// The bed runs for as long as avalon does; it is only ever faded, never stopped.
const later = (run: () => void, ms: number) => window.setTimeout(run, ms);

function playChord(ctx: AudioContext, out: AudioNode, notes: number[], at: number) {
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
