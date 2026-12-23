<script lang="ts">
  import { onMount } from "svelte";
  import { cubicInOut } from "svelte/easing";
  import { imageSources } from "../api";
  import { atBeats } from "../drift";
  import { dayOf } from "../format";
  import { firstDecoded } from "../images";
  import { minuteClock } from "../minute.svelte";
  import { duration } from "../motion";
  import { picturesByChance } from "../quiet.svelte";
  import type { Game, GameId } from "../types";

  // The quiet screen, over the scene that travels: the clock on one side, on
  // the other the player's own pictures, one after another. Both float slowly
  // and change sides now and then, so nothing stays where it was. All of it
  // moves at the scene's own beat, thirty times a second.
  let { games }: { games: Map<GameId, Game> } = $props();

  const time = minuteClock();

  /** A picture is there this long (ms), coming and going within it, and there is none for a while after. */
  const SHOWN_MS = 20_000;
  const FADE_MS = 2200;
  const BETWEEN_MS = 2600;
  const TURN_MS = SHOWN_MS + BETWEEN_MS;
  /** Every so many pictures the clock and they change sides. */
  const SIDES_AFTER = 4;
  /** Beats of the scene (engine.ts). */
  const BEATS = 2;

  /** Where the clock and the pictures are, from the middle of the screen (shares of its width). */
  const CLOCK_ACROSS = 25;
  const PICTURE_ACROSS = -20;
  /** How far the clock floats round there (vw, vh), and how long it takes (ms). */
  const FLOAT = { x: 4, y: 21, xMs: 97_000, yMs: 151_000 };
  /** A picture floats this far on its way (vw, vh), and comes this much nearer. */
  const PASSING = { x: 3, y: 2.5, nearer: 0.05 };

  interface Shown {
    src: string;
    title: string;
    day: string | null;
    /** Where it is up and down from the middle (vh), and which way it floats. */
    height: number;
    way: 1 | -1;
  }

  let clock: HTMLElement;
  let frame = $state<HTMLElement>();
  let shown = $state.raw<Shown | null>(null);

  onMount(() => {
    let gone = false;
    let next: Promise<Shown | null> = Promise.resolve(null);
    let take: Awaited<ReturnType<typeof picturesByChance>> | null = null;
    /** The next picture, made ready while there is time. */
    const prepare = async (): Promise<Shown | null> => {
      const picture = take?.();
      if (!picture) return null;
      const src = await firstDecoded(imageSources([picture.shot.image]));
      if (!src) return null;
      const title = games.get(picture.game)?.title ?? "";
      const { taken } = picture.shot;
      return { src, title, day: taken ? dayOf(new Date(taken)) : null, height: (Math.random() - 0.5) * 24, way: Math.random() < 0.5 ? 1 : -1 };
    };
    picturesByChance()
      .then((taking) => {
        take = taking;
        next = prepare();
      })
      .catch(() => {});

    // The clock comes once everything else has gone.
    let at = -duration.sleep;
    let turn = -1;
    const start = Math.random() * FLOAT.yMs;
    const fading = (passed: number, whole: number) => cubicInOut(Math.max(0, Math.min(1, passed / FADE_MS, (whole - passed) / FADE_MS)));
    const draw = (passed: number) => {
      at += passed;
      const now = Math.floor(at / TURN_MS);
      if (at >= 0 && now !== turn) {
        turn = now;
        const coming = next;
        coming.then((picture) => {
          if (gone) return;
          shown = picture;
          next = prepare();
        });
      }
      const [round, within] = [SIDES_AFTER * TURN_MS, Math.max(at, 0)];
      const side = Math.floor(within / round) % 2 === 0 ? 1 : -1;
      const float = start + at;
      const x = side * CLOCK_ACROSS + FLOAT.x * Math.sin((float / FLOAT.xMs) * Math.PI * 2);
      const y = FLOAT.y * Math.sin((float / FLOAT.yMs) * Math.PI * 2);
      clock.style.transform = `translate(-50%, -50%) translate(${x}vw, ${y}vh)`;
      clock.style.opacity = at < 0 ? "0" : String(fading(within % round, round));
      if (!frame || !shown) return;
      const passing = within % TURN_MS;
      const share = passing / SHOWN_MS - 0.5;
      frame.style.transform = `translate(-50%, -50%) translate(${side * PICTURE_ACROSS + shown.way * PASSING.x * share}vw, ${shown.height - PASSING.y * share}vh) scale(${1 + PASSING.nearer * share})`;
      frame.style.opacity = String(fading(passing, SHOWN_MS));
    };
    draw(0);
    const stop = atBeats(BEATS, draw);
    return () => {
      gone = true;
      stop();
    };
  });
</script>

<div class="quiet" aria-hidden="true">
  {#if shown}
    {#key shown}
      <figure bind:this={frame}>
        <img src={shown.src} alt="" />
        <figcaption>{shown.title}{#if shown.day}<span>{shown.day}</span>{/if}</figcaption>
      </figure>
    {/key}
  {/if}
  <div class="clock" bind:this={clock}>{time.clock}{#if time.period}<span>{time.period}</span>{/if}</div>
</div>

<style>
  .quiet {
    position: fixed;
    inset: 0;
    overflow: hidden;
  }

  .clock,
  figure {
    position: absolute;
    top: 50%;
    left: 50%;
    margin: 0;
    opacity: 0;
    will-change: transform, opacity;
  }

  .clock {
    font-size: 13vh;
    font-weight: 300;
    line-height: 1;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
    text-shadow: 0 0.4vh 3vh rgb(0 0 0 / 0.5);
  }

  .clock span {
    margin-left: 1.2vh;
    font-size: 4vh;
    font-weight: 500;
  }

  /* As large as there is room for beside the clock, whatever its shape; a hairline edge, so a dark one reads as a picture. */
  img {
    max-width: 44vw;
    max-height: 56vh;
    outline: 0.12vh solid rgb(255 255 255 / 0.28);
    outline-offset: -0.12vh;
    box-shadow: 0 1.6vh 6vh rgb(0 0 0 / 0.55);
  }

  figcaption {
    margin-top: 1.8vh;
    font-size: 1.9vh;
    font-weight: 600;
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
  }

  figcaption span {
    margin-left: 1.4vh;
    font-weight: 500;
    opacity: 0.66;
  }
</style>
