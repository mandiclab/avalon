<script lang="ts" module>
  // How the achievements were last looked at, kept from one game to the next.
  const remembered: { show: Show; sort: Sort } = { show: "all", sort: "recent" };
</script>

<script lang="ts">
  import { fade } from "svelte/transition";
  import { described, inOrder, isRare, shownOf, SHOW_NAMES, SORT_NAMES, sortsFor, type Show, type Sort } from "../achievements";
  import { imageSources } from "../api";
  import { cue } from "../audio";
  import { day, dayWritten, size } from "../format";
  import { onAction, type Action } from "../input";
  import { say } from "../lang";
  import { duration } from "../motion";
  import { listed, padSupport, reachOf } from "../padSupport";
  import { go, Led, Steps, takeSpots } from "../pointer.svelte";
  import type { Achievement, Game, GameDetails, Manual, PatchNotes, Screenshot, StorePage } from "../types";
  import type { PageLevel } from "../views/GamePage.svelte";
  import AchievementMenu from "./AchievementMenu.svelte";
  import FallbackImage from "./FallbackImage.svelte";
  import Hints, { type Hint } from "./Hints.svelte";
  import PatchNotesReader from "./PatchNotesReader.svelte";
  import ScreenshotViewer from "./ScreenshotViewer.svelte";
  import Strip from "./Strip.svelte";

  // The second level of a game's page, over its frosted art: a row each for
  // its achievements, the player's screenshots, its manual and what the
  // game is. Up and down go between the rows, left and right within one; up from the first, or B, goes back to Play.
  type Row = "achievements" | "screenshots" | "manual" | "about";

  interface Props {
    game: Game;
    /** The rows with something in them, in order. */
    rows: Row[];
    achievements: Achievement[];
    details: GameDetails | null;
    store: StorePage | null;
    notes: PatchNotes | null;
    manual: Manual | null;
    level: PageLevel;
    /** Opened to see what is left: only the locked achievements, the nearest to reach first. */
    left?: boolean;
  }

  let { left = false, game, rows, achievements, details, store, notes, manual, level = $bindable() }: Props = $props();

  const shown = $derived(level === "more" || level === "screenshot");

  let row = $state<Row | null>(null);
  const index = $derived(Math.max(0, row === null ? 0 : rows.indexOf(row)));
  const active = $derived(rows[index]);
  /** The cursor's place in each row. */
  const at = $state({ achievements: 0, screenshots: 0 });

  const unlocked = $derived(achievements.filter((a) => a.unlockedAt !== null).length);
  const counts = $derived({ all: achievements.length, unlocked, locked: achievements.length - unlocked });
  // What was picked in their menu, as far as this game has it: one with
  // nothing locked shows all, and locked ones have no newest.
  // svelte-ignore state_referenced_locally
  let wanted = $state(left ? { show: "locked" as Show, sort: "common" as Sort } : { ...remembered });
  const show = $derived<Show>(counts[wanted.show] > 0 ? wanted.show : "all");
  const sort = $derived<Sort>(sortsFor(show).includes(wanted.sort) ? wanted.sort : "common");
  const badges = $derived(inOrder(shownOf(achievements, show), sort));
  /** Said beside the count when it is not simply everything, newest first. */
  const looking = $derived(
    [show === "all" ? null : `${SHOW_NAMES[show]} only`, sort === sortsFor(show)[0] && show !== "locked" ? null : SORT_NAMES[sort]]
      .filter(Boolean)
      .join(" · "),
  );
  /** The menu for it is open, in place of the rows below. */
  let choosing = $state(false);

  function look(next: Partial<{ show: Show; sort: Sort }>) {
    Object.assign(wanted, next);
    Object.assign(remembered, wanted);
    at.achievements = 0;
  }
  const shots = $derived(details?.screenshots ?? []);

  let reading = $state(false);

  // Only while it is shown: then it, not the page, has the buttons.
  $effect(() => {
    if (!shown) return;
    const stops = [
      onAction(handle),
      takeSpots({
        root: () => column,
        here: () => (active === "achievements" || active === "screenshots" ? `${active} ${at[active]}` : active),
        choose: (spot) => {
          const [name, i] = spot.split(" ") as [Row, string | undefined];
          row = name;
          if (name === "achievements" || name === "screenshots") at[name] = Number(i);
        },
        scroll: (x, y) => {
          strips[active]?.led.by(x);
          out.by(y, led.now < 1);
          led.by(y);
        },
        get led() {
          return [led, ...Object.values(strips).flatMap((strip) => strip?.led ?? [])];
        },
      }),
    ];
    return () => stops.reverse().forEach((stop) => stop());
  });
  const strips = $state<Partial<Record<Row, { led: Led }>>>({});
  /** Down from the top leads back to the page. */
  const out = new Steps((by) => by < 0 && go("back"), true);

  function handle(action: Action) {
    switch (action) {
      case "up":
        if (index === 0) leave();
        else row = rows[index - 1];
        break;
      case "down":
        if (index + 1 >= rows.length) return cue("bump");
        row = rows[index + 1];
        break;
      case "left":
      case "right":
        step(action === "left" ? -1 : 1);
        break;
      case "confirm":
        if (active === "screenshots") level = "screenshot";
        else if (active === "manual") level = "manual";
        else if (active === "about" && notes) reading = true;
        else cue("bump");
        break;
      case "options":
        if (active !== "achievements") return cue("bump");
        choosing = true;
        cue("menuOpen");
        break;
      case "back":
        leave();
        break;
      default:
        cue("bump");
    }
  }

  function step(by: 1 | -1) {
    if (active === "about" || active === "manual") return cue("bump");
    const count = { achievements: badges, screenshots: shots }[active].length;
    const next = at[active] + by;
    if (next < 0 || next >= count) return cue("bump");
    at[active] = next;
  }

  /** Back to the first level; next time it opens on its first row. */
  function leave() {
    level = "page";
    row = null;
    led.free();
  }

  // The rows stand from the top; one that would end under the screen's foot
  // slides them all up just enough.
  let column: HTMLElement;
  let room = $state(0);
  let height = $state(0);
  let shift = $state(0);
  /** Two fingers take them anywhere. */
  const led = new Led(() => shift, () => height - room);
  $effect(() => {
    void height;
    const chosen = column.children[index] as HTMLElement | undefined;
    if (!chosen) return;
    shift = Math.min(Math.max(0, chosen.offsetTop + chosen.offsetHeight - room), chosen.offsetTop);
  });

  const chosenBadge = $derived(badges[Math.min(at.achievements, badges.length - 1)]);
  const badgeText = $derived(chosenBadge ? described(chosenBadge) : null);

  const description = $derived(details?.description ?? store?.description ?? null);
  const pads = $derived(listed(store) ? store : null);
  const facts = $derived(
    [
      { name: say.game.developer, value: (details?.developers.length ? details.developers : (store?.developers ?? [])).join(", ") },
      { name: say.game.released, value: store?.released && dayWritten(store.released) },
      { name: say.game.xbox, value: pads && padSupport(pads).xbox },
      { name: "DualSense", value: pads && reachOf(pads.dualsense) },
      { name: "DualShock 4", value: pads && reachOf(pads.dualshock) },
      { name: say.game.onDisk, value: details?.size ? size(details.size) : null },
      { name: say.game.updated, value: details?.updated ? day(details.updated) : null },
    ].filter((fact) => fact.value),
  );

  const hints = $derived<Hint[]>(choosing ? [
    { button: "confirm", label: say.common.choose },
    { button: "back", label: say.common.close },
  ] : [
    ...(active === "screenshots" || active === "manual" ? [{ button: "confirm" as const, label: say.common.open }] : []),
    ...(active === "about" && notes ? [{ button: "confirm" as const, label: say.game.patchNotes }] : []),
    ...(active === "achievements" ? [{ button: "options" as const, label: say.game.showAndSort }] : []),
    { button: "back", label: say.common.back },
  ]);

  const badgeArt = (a: Achievement) =>
    imageSources([a.unlockedAt === null ? a.iconLocked : a.icon, a.icon].filter((image) => image !== null));
</script>

{#snippet badge(a: Achievement, i: number)}
  <div
    class="badge"
    data-spot="achievements {i}"
    class:locked={a.unlockedAt === null}
    class:rare={isRare(a)}
    class:focused={shown && active === "achievements" && i === at.achievements}
  >
    <FallbackImage sources={badgeArt(a)} alt="" />
  </div>
{/snippet}

{#snippet shot(s: Screenshot, i: number)}
  <!-- The small copy at once, the picture itself over it once read. -->
  <div
    class="shot"
    data-spot="screenshots {i}"
    class:focused={shown && active === "screenshots" && i === at.screenshots}
    style:background-image="url({JSON.stringify(imageSources([s.thumbnail])[0])})"
  >
    <FallbackImage sources={imageSources([s.image, s.thumbnail])} alt="" />
  </div>
{/snippet}

<div class="level" class:shown class:reading class:choosing aria-hidden={!shown}>
  <h1>{game.title}</h1>

  <div class="window">
    <div class="room" bind:clientHeight={room}>
      <div class="rows" class:led={led.at !== null} bind:this={column} bind:clientHeight={height} style:transform="translateY({-led.now}px)">
        {#each rows as name, i (name)}
          <section class:resting={name !== active} style:--order={i}>
            {#if name === "achievements"}
              <h2>{say.common.achievements}<em>{say.game.unlocked(unlocked, achievements.length, Math.floor((100 * unlocked) / achievements.length))}{looking && ` · ${looking}`}</em></h2>
              <!-- Shown or ordered another way, the new row fades in as the old one goes. -->
              <div class="badges">
                {#key `${show} ${sort}`}
                  <div in:fade={{ duration: duration.element }} out:fade={{ duration: duration.micro }}>
                    <Strip bind:this={strips.achievements} items={badges} key={(a) => a.id} at={at.achievements} item={badge} />
                  </div>
                {/key}
              </div>
              <p class="line">
                {#if badgeText}<b>{badgeText.name}</b>{badgeText.line}{/if}
              </p>
              {#if choosing}
                <div class="choices">
                  <AchievementMenu
                    {show}
                    {sort}
                    {counts}
                    onShow={(picked) => look({ show: picked })}
                    onSort={(picked) => look({ sort: picked })}
                    onClose={() => (choosing = false)}
                  />
                </div>
              {/if}
            {:else if name === "screenshots"}
              <h2>{say.common.screenshots}<em>{shots.length}</em></h2>
              <Strip bind:this={strips.screenshots} items={shots} key={(s) => s.image.value} at={at.screenshots} item={shot} />
            {:else if name === "manual"}
              <h2>{say.common.manual}<em>{manual?.own ? say.game.manualOwn : say.game.manualSteam}</em></h2>
              <!-- The booklet, closed, in the game's cover: it lifts its cover when chosen. -->
              <div class="booklet" data-spot="manual" class:focused={shown && active === "manual"}>
                <div class="sheets"></div>
                <div class="front"><FallbackImage sources={imageSources(game.artwork.cover)} alt="" /></div>
              </div>
            {:else}
              <h2>{say.game.about}</h2>
              <div class="about" data-spot="about" class:focused={shown && active === "about"}>
                {#if description}<p class="description">{description}</p>{/if}
                <dl>
                  {#each facts as fact (fact.name)}
                    <div>
                      <dt>{fact.name}</dt>
                      <dd>{fact.value}</dd>
                    </div>
                  {/each}
                  {#if notes}
                    <div>
                      <dt>{say.game.patchNotes}</dt>
                      <dd class="notes">
                        {day(notes.date)}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 5l7 7-7 7" /></svg>
                      </dd>
                    </div>
                  {/if}
                </dl>
              </div>
            {/if}
          </section>
        {/each}
      </div>
    </div>
  </div>

  <div class="hints"><Hints {hints} /></div>
</div>

{#if reading && notes}
  <PatchNotesReader {notes} onClose={() => (reading = false)} />
{/if}

{#if level === "screenshot"}
  <ScreenshotViewer {shots} bind:at={at.screenshots} onClose={() => (level = "more")} />
{/if}

<style>
  .level {
    position: absolute;
    inset: 0;
    opacity: 0;
    visibility: hidden;
    transition:
      opacity var(--motion-element) var(--ease-leave),
      visibility 0s var(--motion-element);
  }

  .level.shown {
    opacity: 1;
    visibility: visible;
    transition:
      opacity var(--motion-level) var(--ease-page),
      visibility 0s;
  }

  /* The patch notes take the rows' place; the name stays. */
  .window,
  .hints {
    transition: opacity var(--motion-element) var(--ease-leave);
  }

  .reading .window,
  .reading .hints {
    opacity: 0;
  }

  /* Beside the small cover in the corner. */
  h1 {
    position: absolute;
    top: 4.5vh;
    left: calc(var(--edge) + 6vh + 2.2vh);
    display: flex;
    align-items: center;
    max-width: 80vh;
    height: 9vh;
    margin: 0;
    font-size: 3vh;
    font-weight: 700;
    line-height: 1.15;
  }

  /* As wide as the screen, so the rows run out at its edges; they fade where they pass its top and foot. */
  .window {
    position: absolute;
    inset: 15vh 0 10vh;
    padding: 2.5vh var(--edge);
    overflow: hidden;
    mask-image: linear-gradient(transparent, #000 2.5vh, #000 calc(100% - 2.5vh), transparent);
  }

  .room {
    height: 100%;
  }

  .rows {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 4.2vh;
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* Two fingers take it along: close behind them, and softly to its end. */
  .rows.led {
    transition-duration: var(--motion-micro);
  }

  /* The rows come up one after another, and go back down together. */
  section {
    position: relative;
    transform: translateY(2.2vh);
    transition:
      opacity var(--motion-element) var(--ease-out),
      transform var(--motion-element) var(--ease-leave);
  }

  .shown section {
    transform: none;
    transition:
      opacity var(--motion-element) var(--ease-out),
      transform var(--motion-level) var(--ease-page) calc(var(--order) * 40ms);
  }

  section.resting {
    opacity: 0.65;
  }

  /* The menu of the achievements stands where the rows below them were. */
  .choosing section.resting {
    opacity: 0;
  }

  .choices {
    position: absolute;
    top: 100%;
    margin-top: 3vh;
  }

  .badges {
    display: grid;
  }

  .badges > div {
    grid-area: 1 / 1;
    min-width: 0;
  }

  h2 {
    display: flex;
    align-items: baseline;
    gap: 1.8vh;
    margin: 0 0 1.6vh;
    font-size: 2.4vh;
    font-weight: 700;
  }

  em {
    font-size: 1.8vh;
    font-style: normal;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    color: rgb(244 244 245 / 0.65);
  }

  .badge,
  .shot,
  .about {
    position: relative;
    background-color: rgb(255 255 255 / 0.07);
    transition: transform var(--motion-element) var(--ease-out);
  }

  /* The cursor: by its opacity, so the motion stays on the GPU (as in Tile). */
  .badge::before,
  .shot::before,
  .booklet::before,
  .about::before {
    content: "";
    position: absolute;
    inset: 0;
    z-index: 1;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    pointer-events: none;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .badge.focused,
  .shot.focused,
  .booklet.focused,
  .about.focused {
    z-index: 1;
  }

  .badge.focused::before,
  .shot.focused::before,
  .booklet.focused::before,
  .about.focused::before {
    opacity: 1;
  }

  .badge {
    width: 9.6vh;
    height: 9.6vh;
  }

  .badge.focused {
    transform: scale(1.06);
  }

  .badge.locked :global(img) {
    opacity: 0.45;
  }

  /* Few players have it: a thin white line inside its edge. */
  .badge.rare::after {
    content: "";
    position: absolute;
    inset: 0;
    box-shadow: inset 0 0 0 0.2vh rgb(255 255 255 / 0.8);
  }

  .badge.rare.locked::after {
    opacity: 0.45;
  }

  .line {
    height: 2.6vh;
    margin: 1.8vh 0 0;
    overflow: hidden;
    font-size: 1.8vh;
    font-weight: 500;
    line-height: 2.6vh;
    white-space: nowrap;
    text-overflow: ellipsis;
    color: rgb(244 244 245 / 0.75);
  }

  .line b {
    margin-right: 1.4vh;
    font-size: 2vh;
    font-weight: 700;
    color: var(--text);
  }

  .shot {
    width: 24.9vh;
    height: 14vh;
    background-size: cover;
    background-position: center;
  }

  .shot.focused {
    transform: scale(1.04);
  }

  .booklet {
    position: relative;
    width: 10vh;
    height: 14vh;
    perspective: 60vh;
  }

  .sheets,
  .front {
    position: absolute;
    inset: 0;
  }

  .sheets {
    background: linear-gradient(to right, rgb(150 148 142), rgb(240 238 232) 14%);
  }

  .front {
    overflow: hidden;
    background: rgb(20 22 26);
    transform-origin: 0 50%;
    transition: transform var(--motion-level) var(--ease-page);
  }

  .booklet.focused .front {
    transform: rotateY(-24deg);
  }

  .front :global(img) {
    object-fit: cover;
  }

  .about {
    display: flex;
    flex-direction: column;
    gap: 2.2vh;
    padding: 2.4vh 2.6vh;
  }

  .description {
    display: -webkit-box;
    max-width: 130vh;
    margin: 0;
    overflow: hidden;
    font-size: 2vh;
    font-weight: 500;
    line-height: 1.5;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
  }

  dl {
    display: flex;
    gap: 1.4vh 5vh;
    margin: 0;
    white-space: nowrap;
  }

  dl div {
    flex: none;
  }

  /* A long list of studios gives way first. */
  dl div:first-child {
    flex: 0 1 auto;
    min-width: 0;
  }

  dt {
    font-size: 1.6vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.6);
  }

  dd {
    margin: 0.5vh 0 0;
    overflow: hidden;
    font-size: 1.9vh;
    font-weight: 600;
    text-overflow: ellipsis;
  }

  .notes {
    display: flex;
    align-items: center;
    gap: 0.5vh;
  }

  .notes svg {
    width: 1.8vh;
    height: 1.8vh;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
  }

  .hints {
    position: absolute;
    right: var(--edge);
    bottom: 5vh;
  }
</style>
