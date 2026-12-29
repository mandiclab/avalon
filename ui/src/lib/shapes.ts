// Shapes drawn in more than one place, on a 24 grid.

/** The trophy of a perfect game: a cup on its foot, a handle at each side. */
export const TROPHY =
  "M6.4 3H17.6V8C17.6 11.6 15.8 14 13.2 14.8C13.2 17 13.9 18.1 15.2 18.6H17.2V21H6.8V18.6H8.8C10.1 18.1 10.8 17 10.8 14.8C8.2 14 6.4 11.6 6.4 8z" +
  "M6.4 6.2H4C4.2 8.5 5.2 9.8 7.4 10.5L8.4 12.2C4.3 11.5 2.4 8.9 2.4 4.6H6.4z" +
  "M17.6 4.6H21.6C21.6 8.9 19.7 11.5 15.6 12.2L16.6 10.5C18.8 9.8 19.8 8.5 20 6.2H17.6z";

/** Leaving avalon: a door frame and an arrow out of it. */
export const EXIT = "M10 4H4v16h6M14.5 8l4 4-4 4M18.5 12H9";

/** The computer asleep: the moon. */
export const SLEEP = "M19.5 14.5A8.5 8.5 0 0 1 9.5 4.5a8.5 8.5 0 1 0 10 10z";

/** The computer off and on again: once around. */
export const RESTART = "M20 12a8 8 0 1 1-2.6-5.9M20 3.5v4h-4";

/** Shutting the computer down: the power symbol. */
export const POWER = "M12 3v8.5M6.5 6.5a8 8 0 1 0 11 0";

/** Out of sight: an eye struck through. */
export const HIDE = "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M4 20L20 4";
export const SHOW = "M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5";

/** The house of the Home tile. Its walls go round the same way as its roof, so it can be filled too. */
export const HOUSE = "M2 11.5L12 3l10 8.5M18.5 8.5v12h-13v-12";

/** It with a plus or a minus in it: onto Home, off it. */
export const TO_HOME = `${HOUSE}M9 14.5h6M12 11.5v6`;
export const OFF_HOME = `${HOUSE}M9 14.5h6`;

/** The buttons of a player, filled. */
export const PREVIOUS = "M5 5h2.5v14H5zM19 5v14L8.5 12z";
export const NEXT = "M16.5 5H19v14h-2.5zM5 5v14l10.5-7z";
export const PLAY = "M7 4l13 8-13 8z";
export const PAUSE = "M6.5 4.5h4v15h-4zM13.5 4.5h4v15h-4z";
