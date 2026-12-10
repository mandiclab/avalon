// Small building blocks for avalon's sounds. Every sound is drawn once, at
// startup, into a buffer (OfflineAudioContext), so playing it later is just
// starting a buffer: no latency and no work during animations.

const SAMPLE_RATE = 48_000;
/** Below this an envelope counts as silent (exponential ramps cannot reach 0). */
const SILENT = 0.0001;

/** Frequency of a MIDI note (69 = A4 = 440 Hz). */
export const note = (midi: number) => 440 * 2 ** ((midi - 69) / 12);

type Ctx = OfflineAudioContext;

/** Renders `seconds` of stereo sound drawn by `draw` into `out`. */
export async function render(seconds: number, draw: (ctx: Ctx, out: AudioNode) => void): Promise<AudioBuffer> {
  const ctx = new OfflineAudioContext(2, Math.ceil(SAMPLE_RATE * seconds), SAMPLE_RATE);
  // A very gentle top cut keeps every sound soft and never harsh.
  const soften = ctx.createBiquadFilter();
  soften.type = "lowpass";
  soften.frequency.value = 9000;
  soften.Q.value = 0.5;
  soften.connect(ctx.destination);
  draw(ctx, soften);
  return ctx.startRendering();
}

export interface Tone {
  freq: number;
  /** Start, in seconds. */
  at?: number;
  attack?: number;
  /** Time to fade to silence after the attack. */
  decay: number;
  gain: number;
  type?: OscillatorType;
  /** Slides to this frequency over the attack plus `glide` seconds. */
  glideTo?: number;
  glide?: number;
  /** -1 (left) to 1 (right). */
  pan?: number;
  /** Cents; a second, detuned copy is added for warmth when set. */
  detune?: number;
}

/** One enveloped oscillator (two when detuned). */
export function tone(ctx: Ctx, out: AudioNode, t: Tone): void {
  const at = t.at ?? 0;
  const attack = t.attack ?? 0.004;
  const end = at + attack + t.decay;

  const envelope = ctx.createGain();
  envelope.gain.setValueAtTime(0, at);
  envelope.gain.linearRampToValueAtTime(t.gain, at + attack);
  envelope.gain.exponentialRampToValueAtTime(SILENT, end);
  envelope.connect(panned(ctx, out, t.pan ?? 0));

  const voices = t.detune ? [-t.detune, t.detune] : [0];
  for (const cents of voices) {
    const osc = ctx.createOscillator();
    osc.type = t.type ?? "sine";
    osc.frequency.setValueAtTime(t.freq, at);
    if (t.glideTo) osc.frequency.exponentialRampToValueAtTime(t.glideTo, at + attack + (t.glide ?? 0.08));
    osc.detune.value = cents;
    const share = ctx.createGain();
    share.gain.value = 1 / voices.length;
    osc.connect(share).connect(envelope);
    osc.start(at);
    osc.stop(end + 0.02);
  }
}

// Partials of a small glass bell: slightly stretched overtones that ring
// shorter the higher they are. [ratio, loudness, length]
const BELL_PARTIALS: [number, number, number][] = [
  [1, 1, 1],
  [2.0, 0.32, 0.62],
  [3.01, 0.14, 0.42],
  [4.18, 0.07, 0.28],
  [5.43, 0.035, 0.18],
];

/** A soft glass bell. */
export function bell(ctx: Ctx, out: AudioNode, b: { freq: number; at?: number; decay: number; gain: number; pan?: number }): void {
  for (const [ratio, loudness, length] of BELL_PARTIALS) {
    tone(ctx, out, {
      freq: b.freq * ratio,
      at: b.at,
      attack: 0.003,
      decay: b.decay * length,
      gain: b.gain * loudness,
      pan: b.pan,
    });
  }
}

/** A tiny, rounded tick: the feel of a well-made button. */
export function tick(ctx: Ctx, out: AudioNode, k: { at?: number; freq?: number; gain: number }): void {
  const freq = k.freq ?? 1976;
  tone(ctx, out, { freq, at: k.at, attack: 0.002, decay: 0.05, gain: k.gain });
  tone(ctx, out, { freq: freq * 2, at: k.at, attack: 0.001, decay: 0.018, gain: k.gain * 0.22 });
}

export interface Breath {
  at?: number;
  attack: number;
  decay: number;
  gain: number;
  type: BiquadFilterType;
  /** Filter frequency at the start and at the end. */
  from: number;
  to: number;
  q?: number;
}

/** Filtered noise: air, a swish, a shimmer. */
export function breath(ctx: Ctx, out: AudioNode, n: Breath): void {
  const at = n.at ?? 0;
  const length = n.attack + n.decay;
  const buffer = ctx.createBuffer(1, Math.ceil(ctx.sampleRate * (length + 0.05)), ctx.sampleRate);
  const data = buffer.getChannelData(0);
  for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;

  const source = ctx.createBufferSource();
  source.buffer = buffer;
  const filter = ctx.createBiquadFilter();
  filter.type = n.type;
  filter.Q.value = n.q ?? 0.7;
  filter.frequency.setValueAtTime(n.from, at);
  filter.frequency.exponentialRampToValueAtTime(n.to, at + length);
  const envelope = ctx.createGain();
  envelope.gain.setValueAtTime(0, at);
  envelope.gain.linearRampToValueAtTime(n.gain, at + n.attack);
  envelope.gain.exponentialRampToValueAtTime(SILENT, at + length);
  source.connect(filter).connect(envelope).connect(out);
  source.start(at);
  source.stop(at + length + 0.05);
}

export interface Pad {
  notes: number[];
  at?: number;
  attack: number;
  /** Held at full level for this long after the attack. */
  hold?: number;
  release: number;
  /** Per note. */
  gain: number;
  /** Low-pass cutoff over time: [seconds from `at`, Hz] points. */
  filter: [number, number][];
}

/** A warm, slightly detuned chord through a moving low-pass filter. */
export function pad(ctx: Ctx, out: AudioNode, p: Pad): void {
  const at = p.at ?? 0;
  const filter = ctx.createBiquadFilter();
  filter.type = "lowpass";
  filter.Q.value = 0.6;
  const [first, ...rest] = p.filter;
  filter.frequency.setValueAtTime(first[1], at + first[0]);
  for (const [time, hz] of rest) filter.frequency.exponentialRampToValueAtTime(hz, at + time);
  filter.connect(out);

  const holdEnd = at + p.attack + (p.hold ?? 0);
  const end = holdEnd + p.release;
  p.notes.forEach((midi, i) => {
    const envelope = ctx.createGain();
    envelope.gain.setValueAtTime(0, at);
    envelope.gain.linearRampToValueAtTime(p.gain, at + p.attack);
    envelope.gain.setValueAtTime(p.gain, holdEnd);
    envelope.gain.exponentialRampToValueAtTime(SILENT, end);
    // Notes spread gently across the stereo field.
    const pan = p.notes.length > 1 ? (i / (p.notes.length - 1)) * 0.6 - 0.3 : 0;
    envelope.connect(panned(ctx, filter, pan));
    for (const [type, cents] of [
      ["sawtooth", -7],
      ["sawtooth", 7],
      ["triangle", 0],
    ] as const) {
      const osc = ctx.createOscillator();
      osc.type = type;
      osc.frequency.value = note(midi);
      osc.detune.value = cents;
      const share = ctx.createGain();
      share.gain.value = type === "triangle" ? 0.5 : 0.25;
      osc.connect(share).connect(envelope);
      osc.start(at);
      osc.stop(end + 0.02);
    }
  });
}

function panned(ctx: Ctx, out: AudioNode, pan: number): AudioNode {
  if (pan === 0) return out;
  const panner = ctx.createStereoPanner();
  panner.pan.value = pan;
  panner.connect(out);
  return panner;
}
