// The user's own songs, for their picture to hear, without a hand on them: the
// sound is copied from the player, so it goes on to the speakers as it always
// did, and the copy is as loud as the song itself, however quiet the player is.
// (The player needs crossOrigin = "anonymous", or there is nothing to copy.)

import { SAMPLES } from "./ear";

type Heard = HTMLAudioElement & { captureStream(): MediaStream };

/** Whether this webview can copy it: Windows' can, WebKit (Linux, macOS) not yet. */
export const canHear = "captureStream" in HTMLMediaElement.prototype;

let player: Heard | null = null;
let context: AudioContext | null = null;
let analyser: AnalyserNode;
let copied: { stream: MediaStream; node: MediaStreamAudioSourceNode } | null = null;

/** Tells who plays them; another song in it is another sound to copy. */
export function hearFrom(audio: HTMLAudioElement): void {
  player = audio as Heard;
  audio.addEventListener("emptied", letGo);
}

/** Begins to listen. Returns how many samples a second there will be. */
export function listen(): number {
  if (!context) {
    context = new AudioContext();
    analyser = new AnalyserNode(context, { fftSize: SAMPLES });
  }
  void context.resume();
  return context.sampleRate;
}

/** The last SAMPLES of what plays, into `into`; silence if nothing does. */
export function samples(into: Float32Array<ArrayBuffer>): void {
  if (!context || !player || player.paused || player.readyState < player.HAVE_CURRENT_DATA) return void into.fill(0);
  if (!copied) {
    const stream = player.captureStream();
    if (stream.getAudioTracks().length === 0) return void into.fill(0);
    const node = context.createMediaStreamSource(stream);
    node.connect(analyser);
    copied = { stream, node };
  }
  analyser.getFloatTimeDomainData(into);
}

function letGo(): void {
  copied?.node.disconnect();
  copied?.stream.getTracks().forEach((track) => track.stop());
  copied = null;
}

/** Listens no more: nothing of it is left running. */
export function stopListening(): void {
  letGo();
  void context?.suspend();
}
