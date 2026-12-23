<script lang="ts">
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import { cue } from "../audio";
  import Field from "../browser/Field.svelte";
  import Keyboard from "../browser/Keyboard.svelte";
  import { erased, line, moved, typed } from "../browser/line";
  import SiteIcon from "../browser/SiteIcon.svelte";
  import { addressOf, directly, hostOf, suggestions, type Site } from "../browser/sites.svelte";
  import { hoursOf } from "../format";
  import { say } from "../lang";
  import { KIND } from "../media/kinds";
  import { library, nameOf, readAgain } from "../media/library.svelte";
  import Picture from "../media/Picture.svelte";
  import { duration, textRise } from "../motion";
  import { find, prepare, type Thing } from "../search";
  import type { Game, Image } from "../types";

  // One field for everything: the user's games, films, series, music and
  // videos, the pages they know, and at the end the web itself. It opens over
  // wherever they are; Enter opens the first of what was found, and the D-pad
  // goes through the others.
  interface Props {
    games: Game[];
    onChoose: (thing: Thing) => void;
    onWeb: (url: string) => void;
    onClose: () => void;
  }

  let { games, onChoose, onWeb, onClose }: Props = $props();

  /** Rows under the field: as many as there is room for over the keyboard. */
  const MOST = 5;

  interface Row {
    key: string;
    title: string;
    line: string;
    thing?: Thing;
    url?: string;
    site?: Site;
    images?: Image[];
    file?: string | null;
    icon?: string;
  }

  // Media reads what it knows only once it is asked for.
  if (untrack(() => !library.all)) readAgain().catch(() => {});

  const entries = $derived(prepare(games, library.all));

  let written = $state(line());
  /** Which row is chosen; -1: none, and Enter opens the first. */
  let index = $state(-1);

  const rows = $derived.by((): Row[] => {
    const text = written.text.trim();
    if (!text) return [];
    const own = find(entries, text, MOST).map(rowOf);
    const sites = suggestions(text).slice(0, Math.max(MOST - own.length, own.length > 0 ? 1 : 0));
    const address = directly(text);
    const web: Row = { key: "web", url: addressOf(text), title: address ? say.search.openSite(hostOf(address)) : say.search.web(text), line: say.search.onWeb, icon: address ? GLOBE : LENS };
    const found = [...own.slice(0, MOST - sites.length), ...sites.map((site) => ({ key: site.url, url: site.url, site, title: site.title || hostOf(site.url), line: hostOf(site.url) }))];
    // An address is meant as one.
    return address ? [web, ...found] : [...found, web];
  });

  const LENS = "M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.3 15.3L21 21";
  const GLOBE = "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c-5 5.5-5 12.5 0 18M12 3c5 5.5 5 12.5 0 18";

  function rowOf(thing: Thing): Row {
    switch (thing.kind) {
      case "game": {
        const { id, title, playtime, artwork } = thing.game;
        const hours = playtime ? ` · ${hoursOf(playtime)}` : "";
        return { key: id, thing, title, line: `${say.search.game}${hours}`, images: artwork.cover };
      }
      case "film": {
        const { id, year, about, poster } = thing.film;
        const years = about?.years || year;
        return { key: id, thing, title: nameOf(thing.film), line: `${say.search.film}${years ? ` · ${years}` : ""}`, images: poster, icon: KIND.films.icon };
      }
      case "series": {
        const { id, year, about, poster } = thing.series;
        const years = about?.years || year;
        return { key: id, thing, title: nameOf(thing.series), line: `${say.search.series}${years ? ` · ${years}` : ""}`, images: poster, icon: KIND.series.icon };
      }
      case "album":
        return { key: thing.album.id, thing, title: thing.album.title, line: `${say.search.album} · ${thing.album.artist}`, file: thing.album.cover, icon: KIND.music.icon };
      case "song":
        return { key: thing.song.path, thing, title: thing.song.title, line: `${say.search.song} · ${thing.song.artist ?? thing.album.artist}`, file: thing.song.cover ?? thing.album.cover, icon: KIND.music.icon };
      case "video":
        return { key: thing.clip.path, thing, title: thing.clip.title, line: `${say.search.video} · ${thing.clip.folder}`, file: thing.clip.path, icon: KIND.videos.icon };
    }
  }

  function write(next: typeof written) {
    written = next;
    index = -1;
  }

  /** Through the rows, and at either end back to what is written. */
  function step(by: 1 | -1) {
    const next = index === -1 && by < 0 ? rows.length - 1 : index + by;
    index = next < rows.length ? next : -1;
    return index === -1 ? "nothing" : "suggestion";
  }

  function go() {
    const row = rows[Math.max(index, 0)];
    if (!row) return cue("bump");
    if (row.thing) onChoose(row.thing);
    else onWeb(row.url!);
  }
</script>

<div class="veil" transition:fade={{ duration: duration.element, easing: cubicOut }}></div>
<div class="search" transition:fade={{ duration: duration.micro, easing: cubicOut }}>
  <Field {written} chosen={index === -1} hint={say.search.hint} />
  <ul>
    {#each rows as row, i (row.key)}
      <li class:focused={i === index} class:next={i === 0 && index === -1} in:textRise>
        <span class="art" class:sign={!row.thing}>
          {#if row.thing}
            <Picture images={row.images} file={row.file} whole={row.thing.kind !== "video"} title={row.thing.kind === "game" ? "" : row.title} icon={row.icon} />
          {:else if row.site}
            <SiteIcon site={row.site} />
          {:else}
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d={row.icon} /></svg>
          {/if}
        </span>
        <span class="title">{row.title}</span>
        <span class="line">{row.line}</span>
      </li>
    {/each}
  </ul>
</div>

<Keyboard
  enter={say.common.open}
  typist={{
    type: (text) => write(typed(written, text)),
    erase: () => write(erased(written)),
    enter: go,
    move: (by) => (written = moved(written, by)),
    step,
    close: onClose,
  }}
/>

<style>
  .veil {
    position: fixed;
    z-index: 2;
    inset: 0;
    background: rgb(3 5 11 / 0.86);
  }

  .search {
    position: fixed;
    z-index: 2;
    /* The field and six rows, down to the keyboard. */
    top: 3.6vh;
    left: 50%;
    width: 128vh;
    margin-left: -64vh;
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: 0.5vh;
    margin: 1vh 0 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: 2vh;
    height: 6vh;
    padding: 0 2.4vh 0 0;
    background: rgb(22 27 44 / 0.75);
    font-size: 2.7vh;
    font-weight: 600;
    outline: 0.3vh solid transparent;
    outline-offset: -0.3vh;
    transition:
      background-color var(--motion-micro) var(--ease-out),
      outline-color var(--motion-micro) var(--ease-out);
  }

  /* What Enter opens while none is chosen. */
  li.next {
    background: rgb(40 46 66 / 0.9);
  }

  li.focused {
    background: rgb(58 63 80 / 0.9);
    outline-color: var(--accent);
  }

  .art {
    --sign: 3.2vh;
    display: grid;
    flex: none;
    place-items: center;
    width: 6vh;
    height: 6vh;
    overflow: hidden;
  }

  .art.sign > :global(*) {
    width: var(--sign);
    height: var(--sign);
  }

  .art :global(.picture svg) {
    width: 2.8vh;
    height: 2.8vh;
    stroke-width: 1.4;
    opacity: 0.7;
  }

  .art :global(.picture span) {
    padding: 0;
  }

  .art > svg {
    fill: none;
    stroke: var(--text);
    stroke-width: 1.6;
  }

  .title {
    flex: 1;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .line {
    max-width: 40%;
    overflow: hidden;
    font-size: 2.2vh;
    font-weight: 500;
    white-space: nowrap;
    text-overflow: ellipsis;
    opacity: 0.6;
  }
</style>
