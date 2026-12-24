// One song of a game, loading or playing, and how it comes and goes.

import { spanOf, startOf, type Span } from "./span";

/** Where a song's sound ends is looked for once it has played this long, not while games are only passed by. */
const SETTLED_MS = 2500;
/** The volume is stepped on a timer: it goes on also when nothing is drawn. */
const FADE_STEP_MS = 16;

export class Voice {
  readonly audio: HTMLAudioElement;
  /** Known once `ready`; its end only after it has played a little. */
  span: Span | null = null;
  /** Called once, when it is over (or cannot be played). */
  ended: (() => void) | null = null;
  #fading = 0;
  #ending = 0;
  #settling = 0;

  /** `changed` is called whenever what is told of it does: it plays, stops, is elsewhere, or its end is known. */
  constructor(
    readonly file: string,
    readonly url: string,
    readonly changed: (voice: Voice) => void,
  ) {
    const audio = (this.audio = new Audio(url));
    audio.preload = "auto";
    audio.volume = 0;
    audio.addEventListener("playing", () => {
      this.#watch();
      changed(this);
      clearTimeout(this.#settling);
      this.#settling = window.setTimeout(() => this.#settle(), SETTLED_MS);
    });
    audio.addEventListener("seeked", () => {
      if (!audio.paused) this.#watch();
      changed(this);
    });
    audio.addEventListener("pause", () => {
      clearTimeout(this.#ending);
      clearTimeout(this.#settling);
      changed(this);
    });
    audio.addEventListener("ended", () => this.#finish());
    audio.addEventListener("error", () => this.#finish());
  }

  /** Finds where its sound begins. */
  async ready(): Promise<void> {
    this.span ??= { start: await startOf(this.url), end: Infinity };
  }

  /** Where its sound ends, as far as is known; NaN before its file is. */
  get end(): number {
    return this.span && Number.isFinite(this.span.end) ? this.span.end : this.audio.duration;
  }

  /** Seconds since its first sound. */
  get position(): number {
    return Math.max(0, this.audio.currentTime - (this.span?.start ?? 0));
  }

  /** To `position` seconds after its first sound. */
  seek(position: number): void {
    const start = this.span?.start ?? 0;
    const to = Math.max(start + position, start);
    this.audio.currentTime = Number.isFinite(this.end) ? Math.min(to, this.end - 0.05) : to;
  }

  /** Plays, coming in to `volume` over `ms` (0: at once). */
  play(volume: number, ms: number): void {
    if (!ms) this.setVolume(volume);
    this.audio.play().catch(() => {});
    if (ms) this.fade(volume, ms);
  }

  /** At once; a fade under way is cut short. */
  setVolume(volume: number): void {
    clearInterval(this.#fading);
    this.audio.volume = volume;
  }

  /** Eases the volume to `target`; once silent it pauses, or is let go of with `releasing`. */
  fade(target: number, ms: number, releasing = false): void {
    clearInterval(this.#fading);
    const from = this.audio.volume;
    const begin = performance.now();
    this.#fading = window.setInterval(() => {
      const t = Math.min((performance.now() - begin) / ms, 1);
      const eased = t < 0.5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2;
      this.audio.volume = from + (target - from) * eased;
      if (t < 1) return;
      clearInterval(this.#fading);
      if (target > 0) return;
      if (releasing) this.release();
      else this.audio.pause();
    }, FADE_STEP_MS);
  }

  /** Lets go of it at once: it is silent, or no longer wanted. */
  release(): void {
    clearInterval(this.#fading);
    clearTimeout(this.#ending);
    clearTimeout(this.#settling);
    this.ended = null;
    this.audio.pause();
    this.audio.removeAttribute("src");
    this.audio.load();
  }

  #finish(): void {
    const ended = this.ended;
    this.ended = null;
    ended?.();
  }

  // Its last sound is met on a timer set for it, so the next song follows at
  // once (the player's own time updates come only every 250 ms).
  #watch(): void {
    clearTimeout(this.#ending);
    const end = this.span?.end ?? Infinity;
    if (!Number.isFinite(end)) return;
    const left = end - this.audio.currentTime;
    if (left <= 0.01) this.#finish();
    else this.#ending = window.setTimeout(() => this.#watch(), left * 1000);
  }

  async #settle(): Promise<void> {
    const { end } = await spanOf(this.url);
    if (!this.span || this.span.end === end) return;
    this.span.end = end;
    if (!this.audio.paused) this.#watch();
    this.changed(this);
  }
}
