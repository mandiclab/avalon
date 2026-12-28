<script lang="ts">
  import { positionNow, type Moment } from "../media.svelte";

  // How far it has played: a thin line, the part played in white, and a
  // dot travelling along it, unless only the line is wanted. Both move on the compositor (one linear
  // animation to its end), restarted only when the source says
  // something new (a new song, a pause, a skip).
  let { now, plain = false }: { now: Moment; plain?: boolean } = $props();

  let played: HTMLElement;
  let dot: HTMLElement;

  $effect(() => {
    const { duration, playing } = now;
    if (!duration) return;
    const from = positionNow(now) / duration;
    const shift = (part: number) => ({ transform: `translateX(${(part - 1) * 100}%)` });
    const carry = (part: number) => ({ transform: `translateX(${part * 100}%)` });
    const left = (duration - positionNow(now)) * 1000;
    const timing: KeyframeAnimationOptions = { duration: playing ? Math.max(left, 1) : 1, fill: "forwards", easing: "linear" };
    const animations = [
      played.animate(playing ? [shift(from), shift(1)] : [shift(from), shift(from)], timing),
      dot.animate(playing ? [carry(from), carry(1)] : [carry(from), carry(from)], timing),
    ];
    return () => animations.forEach((animation) => animation.cancel());
  });
</script>

<div class="progress" class:unknown={!now.duration}>
  <div class="track">
    <div class="played" bind:this={played}></div>
  </div>
  <div class="carrier" bind:this={dot}>{#if !plain}<span class="dot"></span>{/if}</div>
</div>

<style>
  .progress {
    position: relative;
    height: var(--dot, 1vh);
  }

  .unknown {
    visibility: hidden;
  }

  .track {
    position: absolute;
    left: 0;
    right: 0;
    top: 50%;
    height: var(--line, 0.3vh);
    translate: 0 -50%;
    overflow: hidden;
    background: rgb(255 255 255 / 0.25);
  }

  .played {
    width: 100%;
    height: 100%;
    background: var(--accent);
    transform: translateX(-100%);
  }

  /* As wide as the line, so moving it by a share of its own width puts the dot there. */
  .carrier {
    position: absolute;
    inset: 0;
  }

  .dot {
    position: absolute;
    top: 0;
    left: 0;
    width: var(--dot, 1vh);
    height: var(--dot, 1vh);
    margin-left: calc(var(--dot, 1vh) / -2);
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0.8vh rgb(0 0 0 / 0.45);
  }
</style>
