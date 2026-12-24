// The cubes of the View menu: which there are and in what order is the user's.
// They are avalon's places, the browser's apps, and sites the user kept there.
// Kept on this computer; avalon's windows share them.

import { APPS, apps } from "./browser/apps";
import { hostOf, kept, type Site } from "./browser/sites.svelte";

const PLACES = ["home", "library", "browser", "media", "wishlist", "trophies", "downloads", "settings", "store"] as const;

/** A place of avalon's the menu leads to. */
export type MenuPlace = (typeof PLACES)[number];

export type MenuCube = { kind: "place"; id: MenuPlace } | { kind: "app"; id: string } | { kind: "site"; site: Site };

const KEY = "avalon.menu";
/** Before anything is changed: all the places but the store. */
const USUAL: MenuCube[] = PLACES.filter((id) => id !== "store").map((id) => ({ kind: "place", id }));

export const cubeKey = (cube: MenuCube) => `${cube.kind} ${cube.kind === "site" ? cube.site.url : cube.id}`;
const same = (one: MenuCube, other: MenuCube) => cubeKey(one) === cubeKey(other);

let all = $state.raw<MenuCube[]>(load());

function load(): MenuCube[] {
  try {
    const read: MenuCube[] = JSON.parse(localStorage.getItem(KEY) ?? "null") ?? USUAL;
    return read.filter((cube) => (cube.kind === "place" ? PLACES.includes(cube.id) : cube.kind === "app" ? APPS.some(({ id }) => id === cube.id) : cube.kind === "site"));
  } catch {
    return USUAL;
  }
}

function save(cubes: MenuCube[]): void {
  all = cubes;
  localStorage.setItem(KEY, JSON.stringify(cubes));
}

// Another window changed them.
window.addEventListener("storage", (event) => {
  if (event.key === KEY) all = load();
});

/** An app that is off in Settings waits. */
const there = (cube: MenuCube) => cube.kind !== "app" || apps().some(({ id }) => id === cube.id);

/** Those in the menu, in order. */
export const menuCubes = () => all.filter(there);

export const inMenu = (cube: MenuCube) => all.some((one) => same(one, cube));

/** All that can be in it: places, apps, then the user's sites that are no app, and those in it that are no longer among them. */
export function menuOffers(): MenuCube[] {
  const offered = [
    ...PLACES.map((id): MenuCube => ({ kind: "place", id })),
    ...apps().map(({ id }): MenuCube => ({ kind: "app", id })),
    ...kept.sites.filter(({ url }) => !APPS.some((app) => app.url === url)).map((site): MenuCube => ({ kind: "site", site: { ...site } })),
  ];
  return [...offered, ...menuCubes().filter((cube) => !offered.some((one) => same(one, cube)))];
}

/** Puts one in, after `after` or at the end. */
export function addCube(cube: MenuCube, after?: MenuCube): void {
  const at = after ? all.findIndex((one) => same(one, after)) + 1 : 0;
  putCube(cube, at > 0 ? at : all.length);
}

/** Puts one in where one was. */
export const putCube = (cube: MenuCube, at: number) => save(all.toSpliced(at, 0, cube));

/** Takes one out; returns where it was. */
export function removeCube(cube: MenuCube): number {
  const at = all.findIndex((one) => same(one, cube));
  save(all.toSpliced(at, 1));
  return at;
}

/** Moves one by so many among those shown (down into a shorter row: to its end); false when there is no place there. */
export function moveCube(cube: MenuCube, by: number): boolean {
  const shown = menuCubes();
  const at = shown.findIndex((one) => same(one, cube));
  const last = shown.length - 1;
  const rowBelow = by > 1 && Math.floor(at / by) < Math.floor(last / by);
  const target = shown[rowBelow ? Math.min(at + by, last) : at + by];
  if (!target || target === shown[at]) return false;
  const rest = all.filter((one) => !same(one, cube));
  save(rest.toSpliced(rest.findIndex((one) => same(one, target)) + (by > 0 ? 1 : 0), 0, cube));
  return true;
}

export const isUsual = () => all.length === USUAL.length && all.every((cube, i) => same(cube, USUAL[i]));
export const usualCubes = () => save(USUAL);

/** Where an app or a site is. */
export const urlOf = (cube: Exclude<MenuCube, { kind: "place" }>) => (cube.kind === "app" ? APPS.find(({ id }) => id === cube.id)!.url : cube.site.url);

/** What stands under it. */
export const titleOf = (cube: Exclude<MenuCube, { kind: "place" }>) =>
  cube.kind === "app" ? APPS.find(({ id }) => id === cube.id)!.name : cube.site.title || hostOf(cube.site.url);
