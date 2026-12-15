<script lang="ts">
  import { writtenWidth } from "../lettering";
  import type { SpineTitle } from "../shelfThemes.svelte";

  // A game's name down the spine of its box, in millimetres like the rest of
  // it (--mm). A long one is written smaller, as on a real spine; only one
  // that would be too small to read is cut.
  let { name, title, depth }: { name: string; title: SpineTitle; depth: number } = $props();

  const SMALLEST = 0.62;

  const font = $derived(title.font ?? "'Montserrat Variable', sans-serif");
  const weight = $derived(title.weight ?? 600);
  const size = $derived.by(() => {
    const full = title.size ?? depth * 0.44;
    const room = title.length / (writtenWidth(name, font, weight) * full);
    return full * Math.max(Math.min(room, 1), SMALLEST);
  });
  const mm = (length: number) => `calc(var(--mm) * ${length})`;
</script>

<span
  style:top={mm(title.top)}
  style:width={mm(title.length)}
  style:font-size={mm(size)}
  style:font-family={font}
  style:font-weight={weight}
  style:color={title.ink}>{name}</span
>

<style>
  span {
    position: absolute;
    left: 50%;
    line-height: 1.25;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    transform-origin: 0 0;
    transform: rotate(90deg) translateY(-50%);
  }
</style>
