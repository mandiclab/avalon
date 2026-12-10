// How light the day is, for the theme: lightest at one in the afternoon,
// darkest at one at night, changing so slowly it is never seen to move.

/** The hour of the lightest day (13:00); the darkest night is twelve hours away. */
const NOON_HOUR = 13;
const CHECK_EVERY_MS = 60_000;

/** How light the day is at `time`: 1 at one in the afternoon, 0 at one at night, a smooth wave between. */
function daylightAt(time: Date): number {
  const hours = time.getHours() + time.getMinutes() / 60;
  return 0.5 + 0.5 * Math.cos(((hours - NOON_HOUR) / 24) * 2 * Math.PI);
}

/** How light the day is now (0 to 1), checked every minute. */
export const daylight = $state({ value: daylightAt(new Date()) });
setInterval(() => (daylight.value = daylightAt(new Date())), CHECK_EVERY_MS);
