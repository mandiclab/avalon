<script lang="ts" module>
  // On a 24 grid, in the lines of avalon's own.
  const ICONS = {
    back: "M20 12H4M11 5l-7 7 7 7",
    home: "M4 11.500L12 4.500l8 7M6 10v9.500h12V10",
    options: "M4 6.500h16M4 12h16M4 17.500h16",
    search: "M10.500 4a6.500 6.500 0 1 0 0 13 6.500 6.500 0 0 0 0-13zM15.300 15.300L21 21",
    left: "M14.500 5L8 12l6.500 7",
    right: "M9.500 5l6.500 7-6.500 7",
    reload: "M20 5v5h-5M19.500 10a8 8 0 1 0 .5 4",
    keyboard: "M2.500 6h19v12h-19zM5.500 10h1.500M9.500 10H11M13 10h1.500M17 10h1.500M7.500 14.500h9",
    lock: "M6 10.500h12v9H6zM8.500 10.500V7.500a3.500 3.500 0 0 1 7 0v3",
    globe: "M12 3.500a8.500 8.500 0 1 0 0 17 8.500 8.500 0 0 0 0-17zM3.500 12h17M12 3.500c-5 5-5 12 0 17 5-5 5-12 0-17",
    previous: "M5 5h2.500v14H5zM19 5v14L8.500 12z",
    next: "M16.500 5H19v14h-2.500zM5 5v14l10.500-7z",
    subtitles: "M3 5.500h18v13H3zM6.500 12h5M14 12h3.500M6.500 15h3M12 15h5.500",
    audio: "M4 10v4M8 7v10M12 4v16M16 7v10M20 10v4",
    manual: "M12 6.500C10 5 7 4.500 3.500 4.500v13.500c3.500 0 6.500.5 8.500 2 2-1.500 5-2 8.500-2V4.500C17 4.500 14 5 12 6.500zM12 6.500V20",
    erase: "M8.500 5.500H21v13H8.500L3 12zM11.500 9l6 6M17.500 9l-6 6",
    chosen: "M4 12.500l5 5L20 6.500",
    close: "M5 5l14 14M19 5L5 19",
    skip: "M5 5l6.500 7L5 19M12.500 5l6.500 7-6.500 7",
    // What the other thing to be shown is: a pad to swipe over, what plays, a game.
    remote: "M6.500 2.500h11v19h-11zM12 6.500v5M9.500 9h5M10.500 17h3",
    player: "M2.500 5.500h19v13h-19zM10 9v6l5-3z",
    game: "M4 3.500h16v17H4zM8 3.500v17M11 8h6M11 11.500h4",
    along: "M9 8h6c1.800 0 3 1.200 3.300 3l.8 4.600c.2 1.300-.7 2.400-2 2.400-.8 0-1.500-.5-1.800-1.200l-.7-.8H9.400l-.7.8c-.3.7-1 1.200-1.800 1.200-1.300 0-2.200-1.100-2-2.400l.8-4.600C6 9.200 7.200 8 9 8zM8.600 10.900v2.600M7.300 12.200h2.600M15.300 12.200h1",
  } as const;
</script>

<script lang="ts">
  let { name }: { name: keyof typeof ICONS } = $props();
</script>

<svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS[name]} /></svg>

<style>
  svg {
    width: 1.6rem;
    height: 1.6rem;
  }
</style>
