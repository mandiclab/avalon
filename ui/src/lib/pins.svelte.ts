// What the player pinned to Home besides games: apps of the browser, and
// series, each to go on with. They are cubes right beside the Home tile
// (cubes.ts). Kept on this computer.

import { imageSources } from "./api";
import { cue } from "./audio";
import { apps } from "./browser/apps";
import type { MenuOption } from "./components/Menu.svelte";
import type { PinnedCube } from "./cubes";
import { say } from "./lang";
import { library, nameOf, progress, readAgain, seriesProgramme, upNext, type Series } from "./media/library.svelte";
import { OFF_HOME, TO_HOME } from "./shapes";
import type { Programme } from "./film/film";

export interface Pin {
  kind: "app" | "series";
  id: string;
  /** As it was called when it was pinned: a series is read from its folders later. */
  name: string;
}

const KEY = "avalon.pins";
/** There is room for so many cubes; a series takes two. */
const ROOM = 4;
const roomOf = ({ kind }: Pin) => (kind === "series" ? 2 : 1);
const keyOf = ({ kind, id }: Pin) => `${kind} ${id}`;

let all = $state.raw<Pin[]>(load());

function load(): Pin[] {
  try {
    return JSON.parse(localStorage.getItem(KEY) ?? "[]");
  } catch {
    return [];
  }
}

function save(pins: Pin[]): void {
  all = pins;
  localStorage.setItem(KEY, JSON.stringify(pins));
}

const seriesOf = (id: string) => library.all?.series.find((one) => one.id === id);
/** A series not (any more) in the user's folders, or an app that is off in Settings: it waits, and takes no room. */
const gone = ({ kind, id }: Pin) => (kind === "app" ? !apps().some((app) => app.id === id) : library.all !== null && !seriesOf(id));

export const isPinned = (pin: Pin) => all.some((one) => keyOf(one) === keyOf(pin));
const unpin = (pin: Pin) => save(all.filter((one) => keyOf(one) !== keyOf(pin)));

/** Pins it, or takes it off. With no room left, `choose` asks which one makes way for it. */
export function togglePin(pin: Pin, choose: (title: string, options: MenuOption[]) => void): void {
  if (isPinned(pin)) {
    cue("remove");
    return unpin(pin);
  }
  const there = all.filter((one) => !gone(one));
  if (there.reduce((sum, one) => sum + roomOf(one), roomOf(pin)) <= ROOM) {
    cue("add");
    return save([...there, pin]);
  }
  choose(
    say.pins.full,
    there.map((one) => ({
      label: one.name,
      icon: OFF_HOME,
      run: () => {
        unpin(one);
        togglePin(pin, choose);
      },
    })),
  );
}

/** That, as an option in a menu of its own. */
export const pinOption = (pin: Pin, choose: (title: string, options: MenuOption[]) => void): MenuOption => ({
  label: isPinned(pin) ? say.shelves.unpin : say.shelves.pin,
  icon: isPinned(pin) ? OFF_HOME : TO_HOME,
  run: () => togglePin(pin, choose),
});

/** What is known of the pinned series: at the start, and after one was watched. */
export async function readPinned(): Promise<void> {
  // What cannot be read only leaves them as they are.
  if (all.some(({ kind }) => kind === "series")) await readAgain().catch(() => {});
}

/** The episode a series goes on with. */
function next(series: Series) {
  const at = upNext(series);
  const { number, episodes } = series.seasons[at.season];
  return { season: number, episode: episodes[at.episode] };
}

/** What is played from the cube of a series; null while its folders are not known. */
export function pinnedProgramme({ id }: Pin): Programme | null {
  const series = seriesOf(id);
  return series ? seriesProgramme(series, next(series).episode.path) : null;
}

/** The pins as cubes, the series on top. */
export const pinnedCubes = (): PinnedCube[] =>
  all
    .filter((pin) => !gone(pin))
    .sort((a, b) => roomOf(b) - roomOf(a))
    .map((pin) => {
      const cube = { id: `pin ${keyOf(pin)}`, name: pin.name, span: roomOf(pin), pin };
      if (pin.kind === "app") return { ...cube, app: apps().find(({ id }) => id === pin.id) };
      const series = seriesOf(pin.id);
      if (!series) return { ...cube, picture: [] };
      const { season, episode } = next(series);
      return {
        ...cube,
        name: `${nameOf(series)} · ${say.feed.episode(season, episode.number)}`,
        picture: imageSources([...episode.picture, ...series.background, ...series.poster]),
        seen: progress(episode.watched),
      };
    });
