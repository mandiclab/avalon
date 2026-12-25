<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import type { MenuOption } from "../components/Menu.svelte";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { duration } from "../motion";
  import { go, Steps, takeSpots } from "../pointer.svelte";
  import { readTickets, throwTicketAway, type Ticket as OneTicket } from "./library.svelte";
  import Ticket from "./Ticket.svelte";

  // The box with the tickets of every film seen to its end, one behind the
  // other as they were put in: the last one in front. Left and right go through
  // them; one gone past drops into the box. Straight from a film (`fresh`) its
  // ticket is torn first, and then stands in the box with the others.
  interface Props {
    fresh: boolean;
    covered: boolean;
    /** How many there are, once that is known. */
    count: number;
    onMenu: (title: string, options: MenuOption[]) => void;
    run: (task: () => Promise<unknown>) => Promise<void>;
    onBack: () => void;
  }

  let { fresh, covered, count = $bindable(), onMenu, run, onBack }: Props = $props();

  let tickets = $state.raw<OneTicket[] | null>(null);
  let at = $state(0);
  /** Those behind the chosen one that are seen. */
  const BEHIND = 6;
  /** The new one is on its own until its stub is off. */
  let alone = $state(untrack(() => fresh));
  $effect(() => {
    if (!alone || !tickets) return;
    cue("add");
    const joined = setTimeout(() => (alone = false), duration.scene + duration.soften + duration.element);
    return () => clearTimeout(joined);
  });

  untrack(() => run(async () => void (tickets = await readTickets())));

  $effect(() => {
    count = tickets?.length ?? 0;
  });

  $effect(() => {
    if (covered) return;
    const stops = [onAction(handle), takeSpots({ drag: (x) => through.by(-x), scroll: (x) => through.by(x) })];
    return () => stops.reverse().forEach((stop) => stop());
  });
  /** The fingers leaf through them. */
  const through = new Steps((by) => (by > 0 ? at + 1 < count : at > 0) && go(by > 0 ? "right" : "left"));

  function handle(action: Action) {
    switch (action) {
      case "right":
      case "up":
        return at + 1 < count ? void (at += 1) : cue("bump");
      case "left":
      case "down":
        return at > 0 ? void (at -= 1) : cue("bump");
      case "options":
        return options();
      case "back":
        return onBack();
      default:
        cue("bump");
    }
  }

  function options() {
    const ticket = tickets?.[at];
    if (!ticket) return cue("bump");
    onMenu(ticket.title, [
      {
        label: say.tickets.throwAway,
        icon: "M5 7h14M9.5 7V4.5h5V7M7 7l1 13h8l1-13",
        run: () =>
          run(async () => {
            cue("remove");
            await throwTicketAway(ticket.number);
            tickets = await readTickets();
            at = Math.max(Math.min(at, tickets.length - 1), 0);
          }),
      },
    ]);
  }

  /** Where one stands: the chosen one risen out of the box, those behind it further and further, those gone past down in it. */
  function place(from: number): string {
    if (from < 0) return "transform: translateY(46vh); opacity: 0";
    if (alone && from > 0) return "transform: translateY(20vh) scale(0.9); opacity: 0";
    return `transform: translateY(${-from * 4.6}vh) scale(${(1 - from * 0.045).toFixed(3)}); opacity: ${from >= BEHIND ? 0 : 1}`;
  }
</script>

<div class="tickets" transition:fade={{ duration: duration.screen, easing: cubicOut }}>
  {#if tickets && tickets.length === 0}
    <div class="none">
      <h2>{say.tickets.none}</h2>
      <p>{say.tickets.noneLine}</p>
    </div>
  {:else if tickets}
    {#each tickets as ticket, i (ticket.number)}
      {#if i >= at - 1 && i <= at + BEHIND}
        <div class="one" style="z-index: {BEHIND + 1 - (i - at)}; {place(i - at)}">
          <Ticket {ticket} behind={Math.max(i - at, 0)} tearing={fresh && i === 0} />
        </div>
      {/if}
    {/each}
    <div class="box">
      <p>{say.counted.tickets(tickets.length)}</p>
    </div>
  {/if}
</div>

<style>
  .tickets {
    position: absolute;
    z-index: 2;
    inset: 0;
    overflow: hidden;
    background: radial-gradient(circle at 50% 46%, #18203c, #070911 72%);
  }

  .one {
    position: absolute;
    top: 42.5vh;
    left: 50%;
    margin-left: -42vh;
    transform-origin: 50% 0;
    transition:
      transform var(--motion-glide) var(--ease-glide),
      opacity var(--motion-element) var(--ease-out);
  }

  /* The box they stand in: its front, and the edge that catches the light. */
  .box {
    position: absolute;
    z-index: 20;
    bottom: 0;
    left: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100vh;
    height: 25vh;
    margin-left: -50vh;
    border-top: 0.5vh solid #39456f;
    background: linear-gradient(#232c4c, #10152a);
  }

  p,
  h2 {
    margin: 0;
  }

  .box p {
    padding: 1.2vh 3vh;
    background: #ebe5d6;
    color: #17161a;
    font-size: 2vh;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .none {
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 1.6vh;
    height: 100%;
    text-align: center;
  }

  .none h2 {
    font-size: 4.4vh;
    font-weight: 600;
  }

  .none p {
    font-size: 2.2vh;
    font-weight: 500;
    color: var(--text-dim);
  }
</style>
