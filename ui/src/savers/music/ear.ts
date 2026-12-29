// What the picture of the music hears. The last few thousand samples of the sound
// become bands (0 to 1, from the deepest note to the highest), a wave to draw
// and how strong it all is. Quiet and loud songs fill the picture alike.

const LONG = 4096;
/** The high notes are read from a shorter piece: they change faster, and this answers sooner. */
const SHORT = 1024;
const LOW_HZ = 42;
const HIGH_HZ = 13_000;
const SPLIT_HZ = 900;
/** What is this much quieter than the loudest is not seen (dB); high notes are lifted, as the ear does. */
const RANGE_DB = 40;
const TILT_DB = 3.6;
/** Quieter than this it is silence (dB). */
const FLOOR_DB = -55;

export const SAMPLES = LONG;
export const BANDS = 144;
export const WAVE = 512;

export interface Ear {
  readonly bands: Float32Array;
  readonly wave: Float32Array;
  bass: number;
  mid: number;
  /** A beat has just struck, 0 to 1. */
  beat: number;
  loud: number;
  /** `samples`: the last SAMPLES of them; `dt`: since the last time (s). */
  hear(samples: Float32Array, dt: number): void;
}

/** Moves `now` to `to`, quicker up than down (time constants, s). */
const ease = (now: number, to: number, dt: number, up: number, down: number) => now + (to - now) * (1 - Math.exp(-dt / (to > now ? up : down)));

export function createEar(rate: number): Ear {
  const long = spectrum(LONG);
  const short = spectrum(SHORT);
  const raw = new Float32Array(BANDS);
  const soft = new Float32Array(LONG);
  let top = -30;
  let before = 0;

  const ear: Ear = {
    bands: new Float32Array(BANDS),
    wave: new Float32Array(WAVE),
    bass: 0,
    mid: 0,
    beat: 0,
    loud: 0,
    hear(samples, dt) {
      const [deep, high] = [long(samples), short(samples)];
      const strength = (hz: number) => {
        const [found, size] = hz < SPLIT_HZ ? [deep, LONG] : [high, SHORT];
        const at = (hz * size) / rate;
        const i = Math.floor(at);
        return found[i] + (found[i + 1] - found[i]) * (at - i);
      };
      const hzOf = (band: number) => LOW_HZ * (HIGH_HZ / LOW_HZ) ** (band / BANDS);
      let most = -90;
      for (let i = 0; i < BANDS; i++) {
        let peak = 0;
        for (let k = 0; k < 4; k++) peak = Math.max(peak, strength(hzOf(i + k / 4)));
        raw[i] = 20 * Math.log10(peak + 1e-6) + TILT_DB * Math.log2(hzOf(i) / 1000);
        most = Math.max(most, raw[i]);
      }
      // A louder part is followed at once, a quieter one slowly, so it still looks quieter.
      top = ease(top, Math.max(most, FLOOR_DB), dt, 0.25, 9);
      let [bass, mid, all] = [0, 0, 0];
      for (let i = 0; i < BANDS; i++) {
        const value = Math.min(1, Math.max(0, (raw[i] - top + RANGE_DB) / RANGE_DB)) ** 1.9;
        ear.bands[i] = ease(ear.bands[i], value, dt, 0.022, 0.2);
        if (i < BANDS * 0.22) bass = Math.max(bass, value);
        else if (i < BANDS * 0.65) mid += value / (0.43 * BANDS);
        all += value / BANDS;
      }
      ear.beat = ease(ear.beat, Math.max(0, bass - before) * 1.8, dt, 0.02, 0.28);
      before = ease(before, bass, dt, 0.12, 0.12);
      ear.bass = ease(ear.bass, bass, dt, 0.05, 0.35);
      ear.mid = ease(ear.mid, mid, dt, 0.06, 0.4);
      ear.loud = ease(ear.loud, all, dt, 0.1, 0.8);

      // The wave, softened, from where it rises through the middle, so it stands calmly.
      let [once, twice] = [0, 0];
      for (let i = 0; i < LONG; i++) {
        once += (samples[samples.length - LONG + i] - once) * 0.11;
        twice += (once - twice) * 0.11;
        soft[i] = twice;
      }
      let start = LONG - WAVE * 4 - 1;
      for (let i = start; i > 600; i--) {
        if (soft[i] > 0 || soft[i + 1] <= 0) continue;
        start = i;
        break;
      }
      const gain = 0.5 / 10 ** ((top + 6) / 20);
      // In silence it does not stop: it settles.
      const follow = 1 - Math.exp(-dt / (all > 0.002 ? 0.03 : 0.45));
      for (let i = 0; i < WAVE; i++) ear.wave[i] += (Math.tanh(soft[start + i * 4] * gain) - ear.wave[i]) * follow;
    },
  };
  return ear;
}

/** How much of each frequency there is in the last `size` samples. */
function spectrum(size: number): (samples: Float32Array) => Float32Array {
  const [re, im, window, found] = [new Float32Array(size), new Float32Array(size), new Float32Array(size), new Float32Array(size / 2 + 1)];
  const [cos, sin, order] = [new Float32Array(size / 2), new Float32Array(size / 2), new Uint32Array(size)];
  const bits = Math.log2(size);
  for (let i = 0; i < size; i++) {
    const turn = (2 * Math.PI * i) / size;
    window[i] = (0.42 - 0.5 * Math.cos(turn) + 0.08 * Math.cos(2 * turn)) / (0.21 * size);
    if (i < size / 2) [cos[i], sin[i]] = [Math.cos(turn), Math.sin(turn)];
    for (let bit = 0; bit < bits; bit++) order[i] |= ((i >> bit) & 1) << (bits - 1 - bit);
  }
  return (samples) => {
    const from = samples.length - size;
    for (let i = 0; i < size; i++) {
      re[order[i]] = samples[from + i] * window[i];
      im[i] = 0;
    }
    for (let length = 2; length <= size; length <<= 1) {
      const half = length >> 1;
      for (let i = 0; i < size; i += length) {
        for (let j = 0, k = 0; j < half; j++, k += size / length) {
          const [a, b] = [i + j, i + j + half];
          const x = re[b] * cos[k] + im[b] * sin[k];
          const y = im[b] * cos[k] - re[b] * sin[k];
          re[b] = re[a] - x;
          im[b] = im[a] - y;
          re[a] += x;
          im[a] += y;
        }
      }
    }
    for (let i = 0; i < size / 2; i++) found[i] = Math.hypot(re[i], im[i]);
    return found;
  };
}
