// Where a song's sound is in its file. Many files open or close with silence,
// so each song is measured and plays from its first sound to its last.

/** In seconds. */
export interface Span {
  start: number;
  end: number;
}

/** Quieter than this (-50 dBFS) counts as silence. */
const SILENCE = 10 ** (-50 / 20);
/** Kept before the first sound, so its attack is never clipped (s). */
const LEAD_IN = 0.04;
/** Songs are measured at this rate: plenty to find silence, little memory. */
const MEASURE_RATE = 8000;
/** How much of a file is read to find its first sound: some 20 s of a song, decoded in a moment. */
const HEAD_BYTES = 512 * 1024;
/** Longer files (a whole radio station) play as they are, never decoded (s). */
const MEASURE_LIMIT = 15 * 60;
/** Played from start to end, as it is. */
const WHOLE: Span = { start: 0, end: Infinity };

// By the song's URL.
const starts = new Map<string, Promise<number>>();
const spans = new Map<string, Promise<Span>>();

/** Where a song's first sound is: read from the top of its file alone, so a song never waits to start. */
export function startOf(url: string): Promise<number> {
  let start = starts.get(url);
  if (!start) starts.set(url, (start = measureStart(url)));
  return start;
}

/** Where a song's sound starts and ends (decodes the whole song, once). */
export function spanOf(url: string): Promise<Span> {
  let span = spans.get(url);
  if (!span) spans.set(url, (span = measure(url)));
  return span;
}

async function measureStart(url: string): Promise<number> {
  try {
    const head = await fetch(url, { headers: { Range: `bytes=0-${HEAD_BYTES - 1}` } });
    const span = audible(await decoded(await head.arrayBuffer()));
    if (span !== WHOLE) return span.start;
  } catch {
    // A kind of file that cannot be read in part.
  }
  return (await spanOf(url)).start;
}

async function measure(url: string): Promise<Span> {
  try {
    if (!((await durationOf(url)) <= MEASURE_LIMIT)) return WHOLE;
    return audible(await decoded(await (await fetch(url)).arrayBuffer()));
  } catch {
    return WHOLE; // unreadable: played as it is
  }
}

const decoded = (bytes: ArrayBuffer) => new OfflineAudioContext(1, 1, MEASURE_RATE).decodeAudioData(bytes);

/** The song's length in seconds, from its header only (NaN if unreadable). */
function durationOf(url: string): Promise<number> {
  return new Promise((resolve) => {
    const audio = new Audio();
    audio.preload = "metadata";
    const done = (seconds: number) => {
      audio.onloadedmetadata = audio.onerror = null;
      resolve(seconds);
      audio.removeAttribute("src");
      audio.load();
    };
    audio.onloadedmetadata = () => done(audio.duration);
    audio.onerror = () => done(NaN);
    audio.src = url;
  });
}

function audible(buffer: AudioBuffer): Span {
  const channels = Array.from({ length: buffer.numberOfChannels }, (_, i) => buffer.getChannelData(i));
  const loud = (i: number) => channels.some((data) => Math.abs(data[i]) > SILENCE);
  let first = 0;
  while (first < buffer.length && !loud(first)) first++;
  if (first >= buffer.length) return WHOLE; // all silent
  let last = buffer.length - 1;
  while (last > first && !loud(last)) last--;
  return {
    start: Math.max(0, first / buffer.sampleRate - LEAD_IN),
    end: Math.min(buffer.duration, last / buffer.sampleRate + LEAD_IN),
  };
}
