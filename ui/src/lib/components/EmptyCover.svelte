<script lang="ts" module>
  /** Half of a tile of the home row, on the grid of the icon in it (which is a third as wide):
      to the middle of the line that is just past its edge. */
  const TILE: Reach = [35.8, 53.4];
  /** How far from its middle the cover opens out: half its width, half its height. */
  export type Reach = [x: number, y: number];
</script>

<script lang="ts">
  // The plus of Add games (PlaceIcon): a cover still empty, 2:3, with a plus on
  // it. Chosen, the cover opens out to the edges of its tile, where it meets
  // the cursor's white line: the tile itself is the place for the next game.
  // The outline is drawn anew for every frame: scaled, its lines would get thicker.
  import { untrack } from "svelte";
  import { Tween } from "svelte/motion";
  import { living } from "../motion";

  let { active, reach = TILE }: { active: boolean; reach?: Reach } = $props();

  const SMALL: Reach = [6.5, 9.75];
  /** The plus, from its middle to its ends: it grows a little with the cover. */
  const PLUS = [3, 5.4];

  const open = new Tween(untrack(() => (active ? 1 : 0)));
  $effect(() => void open.set(active ? 1 : 0, active ? living.show : living.rest));

  const line = $derived.by(() => {
    const at = (from: number, to: number) => from + (to - from) * open.current;
    const [x, y] = [at(SMALL[0], reach[0]), at(SMALL[1], reach[1])];
    const plus = at(PLUS[0], PLUS[1]);
    return `M${12 - x} ${12 - y}h${2 * x}v${2 * y}h${-2 * x}zM${12 - plus} 12h${2 * plus}M12 ${12 - plus}v${2 * plus}`;
  });
</script>

<path d={line} />
