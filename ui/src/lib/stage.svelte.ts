// What the views tell the theme about the screen, so its lights can use all
// the room that is free and stay clear of what is on top.

export interface ShelfArea {
  /** Top edge of the home row (title included), in px from the top of the screen. */
  top: number;
  /** Right end of the row's last tile, in px from the left of the screen. */
  right: number;
}

export const stage = $state<{
  shelf: ShelfArea | null;
  /** The row has stepped down to show the lights' names and hours. */
  exploring: boolean;
}>({ shelf: null, exploring: false });
