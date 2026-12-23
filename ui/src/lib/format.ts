// Times, dates and sizes the way avalon writes them.

const DAY_MS = 86_400_000;

/** Time played, for a large number with its unit beside it: minutes under an hour, then whole hours. */
export function played(minutes: number): { value: string; unit: string } {
  return minutes < 60
    ? { value: String(minutes), unit: "min" }
    : { value: Math.round(minutes / 60).toLocaleString("en-US"), unit: "h" };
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
  return `${date.getDate()} ${date.toLocaleDateString("en-US", { month: "short" })} ${date.getFullYear()}`;
}

/** A time to come, only as closely as it is known: "5 Mar 2027", "Mar 2027", "Q1 2027", "2027". */
export function within(seconds: number, known: "day" | "month" | "quarter" | "year"): string {
  const date = new Date(seconds * 1000);
  const year = date.getFullYear();
  switch (known) {
    case "day":
      return dayOf(date);
    case "month":
      return `${date.toLocaleDateString("en-US", { month: "short" })} ${year}`;
    case "quarter":
      return `Q${Math.floor(date.getMonth() / 3) + 1} ${year}`;
    case "year":
      return String(year);
  }
}

/** When something ends: "Ends today at 19:00", "Ends tomorrow", "Ends 5 Jan". */
export function ending(seconds: number, hours24: boolean): string {
  const end = new Date(seconds * 1000);
  const days = Math.round((startOfDay(end) - startOfDay(new Date())) / DAY_MS);
  if (days <= 0) return `Ends today at ${clock(end, hours24)}`;
  if (days === 1) return "Ends tomorrow";
  return `Ends ${dayOf(end).replace(/ \d{4}$/, "")}`;
}

/** How long ago a day was, the way people say it: "today", "3 days ago", then the day itself. */
export function ago(seconds: number): string {
  const then = new Date(seconds * 1000);
  const days = Math.round((startOfDay(new Date()) - startOfDay(then)) / DAY_MS);
  if (days <= 0) return "today";
  if (days === 1) return "yesterday";
  if (days < 7) return `${days} days ago`;
  if (days < 14) return "a week ago";
  if (days < 30) return `${Math.floor(days / 7)} weeks ago`;
  return dayOf(then);
}

function startOfDay(date: Date): number {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}

/** A size on disk, as Steam counts it (1024 at a time): "22.6 GB". */
export function size(bytes: number): string {
  const gigabytes = bytes / 1024 ** 3;
  if (gigabytes >= 1000) return `${(gigabytes / 1024).toFixed(2)} TB`;
  if (gigabytes >= 100) return `${Math.round(gigabytes)} GB`;
  if (gigabytes >= 1) return `${gigabytes.toFixed(1)} GB`;
  return `${Math.max(1, Math.round(bytes / 1024 ** 2))} MB`;
}

const two = (n: number) => String(n).padStart(2, "0");

/** A time as it is put in a file's name: 2026-12-23 01-05. */
export function forFileName(at: Date): string {
  return `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())} ${two(at.getHours())}-${two(at.getMinutes())}`;
}
