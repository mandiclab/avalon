<script lang="ts">
  import { say } from "../lang";
  import { settings } from "../settings.svelte";
  import { clock, dayOf } from "../format";
  import type { Ticket } from "./library.svelte";
  import Picture from "./Picture.svelte";

  // A cinema ticket: the film's poster, its name and the evening it was seen,
  // and where the stub was torn off. While `tearing` the stub is still on it,
  // and comes off.
  interface Props {
    ticket: Ticket;
    /** How many are in front of it: of one behind another only its upper edge is seen, and that says which it is. */
    behind: number;
    tearing?: boolean;
  }

  let { ticket, behind, tearing = false }: Props = $props();

  const over = $derived(new Date(ticket.at * 1000));
  const number = $derived(String(ticket.number).padStart(4, "0"));

  /** Every ticket is torn in its own way: teeth of paper, no two alike, always the same for the same one. */
  const TEETH = 26;
  const torn = $derived.by(() => {
    let dice = ticket.number * 7919 + 17;
    const roll = () => (dice = (dice * 48271) % 2147483647) / 2147483647;
    return Array.from({ length: TEETH + 1 }, (_, i) => ({ x: roll() * 1.5 + Math.sin(i * 0.55 + ticket.number) * 0.5 + 0.5, y: (i / TEETH) * 100 }));
  });
  const left = $derived(`polygon(0 0, ${torn.map(({ x, y }) => `calc(100% - ${x.toFixed(2)}vh) ${y.toFixed(1)}%`).join(", ")}, 0 100%)`);
  const right = $derived(`polygon(100% 0, ${torn.map(({ x, y }) => `${(2.5 - x).toFixed(2)}vh ${y.toFixed(1)}%`).join(", ")}, 100% 100%)`);
</script>

<div class="ticket">
  <div class="body" style:clip-path={left}>
    <div class="poster"><Picture images={ticket.poster} title="" icon="M4 5h16v14H4zM4 9h16M8 5v4M12 5v4M16 5v4" /></div>
    <div class="words">
      <p class="small"><span class="edge">{behind ? ticket.title : "avalon"}</span><span>{behind ? dayOf(over) : say.tickets.admit}</span></p>
      <h2>{ticket.title}</h2>
      <p class="year">{ticket.year ?? ""}</p>
      <dl>
        <div><dt>{say.tickets.date}</dt><dd>{dayOf(over)}</dd></div>
        <div><dt>{say.tickets.over}</dt><dd>{clock(over, settings.clock24)}</dd></div>
        <div><dt>{say.tickets.number}</dt><dd>{number}</dd></div>
      </dl>
    </div>
    <div class="dim" style:opacity={Math.min(behind * 0.16, 0.8)}></div>
  </div>
  {#if tearing}
    <div class="stub" style:clip-path={right}>
      <p>{say.tickets.admit}</p>
      <strong>{number}</strong>
    </div>
  {/if}
</div>

<style>
  .ticket {
    position: relative;
    width: 84vh;
    height: 34vh;
    color: #17161a;
  }

  .body {
    position: absolute;
    inset: 0;
    display: flex;
    background: #ebe5d6;
  }

  /* Further back it is darker. */
  .dim {
    position: absolute;
    inset: 0;
    background: #070911;
    transition: opacity var(--motion-element) var(--ease-out);
  }

  .poster {
    flex: none;
    width: 22.67vh;
    height: 100%;
    overflow: hidden;
    background: #17161a;
    color: #ebe5d6;
  }

  .words {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    padding: 1.4vh 5vh 4.4vh 3vh;
  }

  p,
  h2,
  dl,
  dd {
    margin: 0;
  }

  .small {
    display: flex;
    justify-content: space-between;
    gap: 2vh;
    padding-bottom: 1.1vh;
    border-bottom: 0.2vh solid #17161a;
    font-size: 1.8vh;
    font-weight: 700;
    white-space: nowrap;
  }

  .edge {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  h2 {
    display: -webkit-box;
    overflow: hidden;
    margin-top: 2vh;
    font-size: 4vh;
    font-weight: 700;
    line-height: 1.12;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .year {
    margin-top: 0.8vh;
    font-size: 2vh;
    font-weight: 600;
    opacity: 0.65;
  }

  dl {
    display: flex;
    gap: 4vh;
    margin-top: auto;
  }

  dt {
    font-size: 1.5vh;
    font-weight: 600;
    opacity: 0.65;
  }

  dd {
    margin-top: 0.3vh;
    font-size: 2.3vh;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .stub {
    position: absolute;
    top: 0;
    bottom: 0;
    left: calc(100% - 2.5vh);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 1vh;
    width: 18vh;
    background: #ebe5d6;
    font-size: 1.8vh;
    font-weight: 700;
    transform-origin: 0 100%;
    animation: off var(--motion-soften) var(--ease-leave) var(--motion-scene) forwards;
  }

  .stub strong {
    font-size: 3.4vh;
    font-variant-numeric: tabular-nums;
  }

  /* The hand that takes it pulls it down and away. */
  @keyframes off {
    30% {
      opacity: 1;
      transform: translate(1.2vh, 0.4vh) rotate(5deg);
    }
    to {
      opacity: 0;
      transform: translate(16vh, 12vh) rotate(24deg);
    }
  }
</style>
