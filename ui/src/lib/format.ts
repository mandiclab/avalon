// Times, dates and sizes the way avalon writes them.

import { say } from "./lang";
import { en } from "./lang/en";

const DAY_MS = 86_400_000;
const STEAM_MONTHS = en.time.months;

/** Time played, for a large number with its unit beside it: minutes under an hour, then whole hours. */
export function played(minutes: number): { value: string; unit: string } {
  return minutes < 60
    ? { value: String(minutes), unit: "min" }
    : { value: say.number(Math.round(minutes / 60)), unit: "h" };
}

/** The same in a line: "45 min", "1,337 h". */
export function hoursOf(minutes: number): string {
  const { value, unit } = played(minutes);
  return `${value} ${unit}`;
}

/** A time of day: "21:40", or "9:40 PM". */
export function clock(date: Date, hours24: boolean): string {
  const hours = date.getHours();
  const minutes = String(date.getMinutes()).padStart(2, "0");
  return hours24 ? `${String(hours).padStart(2, "0")}:${minutes}` : `${hours % 12 || 12}:${minutes} ${hours < 12 ? "AM" : "PM"}`;
}

/** How long something has been going on: "12 min", "1 h 05 min". */
export function lasting(seconds: number): string {
  const minutes = Math.max(0, Math.floor(seconds / 60));
  return minutes < 60 ? `${minutes} min` : `${Math.floor(minutes / 60)} h ${String(minutes % 60).padStart(2, "0")} min`;
}

/** A day, from Unix seconds: "2 Dec 2026". */
export function day(seconds: number): string {
  return dayOf(new Date(seconds * 1000));
}

/** A day: "2 Dec 2026". */
export function dayOf(date: Date): string {
  return say.time.day(date.getDate(), say.time.months[date.getMonth()], date.getFullYear());
}

/** A day as Steam's store writes it ("2 Dec, 2026"), as avalon does; anything else stays as it is. */
export function dayWritten(text: string): string {
  const [, day, month, year] = text.match(/^(\d{1,2}) ([A-Z][a-z]{2}),? (\d{4})$/) ?? [];
  const at = STEAM_MONTHS.indexOf(month);
  return at < 0 ? text : say.time.day(Number(day), say.time.months[at], Number(year));
}

/** Its day and month alone: "2 Dec". */
export function dayInYear(date: Date): string {
  return say.time.day(date.getDate(), say.time.months[date.getMonth()]);
}

/** A time to come, only as closely as it is known: "5 Mar 2027", "Mar 2027", "Q1 2027", "2027". */
export function within(seconds: number, known: "day" | "month" | "quarter" | "year"): string {
  const date = new Date(seconds * 1000);
  const year = date.getFullYear();
  switch (known) {
    case "day":
      return dayOf(date);
    case "month":
      return say.time.month(say.time.months[date.getMonth()], year);
    case "quarter":
      return say.time.quarter(Math.floor(date.getMonth() / 3) + 1, year);
    case "year":
      return say.time.year(year);
  }
}

/** When something ends: "Ends today at 19:00", "Ends tomorrow", "Ends 5 Jan". */
export function ending(seconds: number, hours24: boolean): string {
  const end = new Date(seconds * 1000);
  const days = Math.round((startOfDay(end) - startOfDay(new Date())) / DAY_MS);
  if (days <= 0) return say.time.endsToday(clock(end, hours24));
  if (days === 1) return say.time.endsTomorrow;
  return say.time.ends(dayInYear(end));
}

/** How long ago a day was, the way people say it: "today", "3 days ago", then the day itself. */
export function ago(seconds: number): string {
  const days = daysSince(seconds);
  if (days <= 0) return say.time.today;
  if (days === 1) return say.time.yesterday;
  if (days < 7) return say.time.daysAgo(days);
  if (days < 14) return say.time.weekAgo;
  if (days < 30) return say.time.weeksAgo(Math.floor(days / 7));
  return day(seconds);
}

/** Days since then, as the calendar counts them: 0 is today. */
export function daysSince(seconds: number): number {
  return Math.round((startOfDay(new Date()) - startOfDay(new Date(seconds * 1000))) / DAY_MS);
}

function startOfDay(date: Date): number {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}

/** A size on disk, as Steam counts it (1024 at a time): "22.6 GB". */
export function size(bytes: number): string {
  const gigabytes = bytes / 1024 ** 3;
  if (gigabytes >= 1000) return `${say.decimal(gigabytes / 1024, 2)} TB`;
  if (gigabytes >= 100) return `${Math.round(gigabytes)} GB`;
  if (gigabytes >= 1) return `${say.decimal(gigabytes, 1)} GB`;
  return `${Math.max(1, Math.round(bytes / 1024 ** 2))} MB`;
}

const two = (n: number) => String(n).padStart(2, "0");

/** A time as it is put in a file's name: 2026-12-23 01-05. */
export function forFileName(at: Date): string {
  return `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())} ${two(at.getHours())}-${two(at.getMinutes())}`;
}
