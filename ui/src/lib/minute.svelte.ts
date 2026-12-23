import { settings } from "./settings.svelte";

/**
 * The time as avalon shows it: the clock, and AM or PM beside it where that is
 * wanted. To be made while a component is; it ticks on the minute, not every
 * second: nothing else on the screen moves for it.
 */
export function minuteClock(): { readonly clock: string; readonly period: string } {
  let now = $state(new Date());
  $effect(() => {
    let timer: ReturnType<typeof setTimeout>;
    const tick = () => {
      now = new Date();
      timer = setTimeout(tick, 60_000 - (Date.now() % 60_000) + 50);
    };
    tick();
    return () => clearTimeout(timer);
  });
  const time = $derived.by(() => {
    const hours = now.getHours();
    const minutes = String(now.getMinutes()).padStart(2, "0");
    if (settings.clock24) return { clock: `${String(hours).padStart(2, "0")}:${minutes}`, period: "" };
    return { clock: `${hours % 12 || 12}:${minutes}`, period: hours < 12 ? "AM" : "PM" };
  });
  return {
    get clock() {
      return time.clock;
    },
    get period() {
      return time.period;
    },
  };
}
