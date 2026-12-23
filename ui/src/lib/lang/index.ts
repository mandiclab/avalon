// The language avalon speaks: chosen in Settings, read once as a page starts,
// so its texts are plain constants everywhere and cost nothing while it runs.
// Another language starts the page anew (`speak` in settings.svelte.ts).
//
// A new language: a file beside en.ts with the same texts, and its name here.

import { en, type Texts } from "./en";
import { sr } from "./sr";

/** By the name each calls itself. */
export const LANGUAGES = { en: "English", sr: "Srpski" };
export type Language = keyof typeof LANGUAGES;

const TEXTS: Record<Language, Texts> = { en, sr };

export const isLanguage = (value: unknown): value is Language => typeof value === "string" && Object.hasOwn(LANGUAGES, value);

/** The one saved with the other settings; read here too, as they need the texts themselves. */
export function savedLanguage(): Language {
  try {
    const { language } = JSON.parse(localStorage.getItem("avalon.settings") ?? "{}");
    return isLanguage(language) ? language : "en";
  } catch {
    return "en";
  }
}

export const language = savedLanguage();
/** Everything avalon says, in it. */
export const say: Texts = TEXTS[language];
document.documentElement.lang = language;

/** What went wrong, told by the Rust side in English: the whole of it, or the part before what the system says of it. */
export function explain(cause: unknown): string {
  const message = String(cause);
  const known = say.told[message];
  if (known) return known;
  const [what, ...why] = message.split(": ");
  return say.told[what] && why.length > 0 ? `${say.told[what]}: ${explain(why.join(": "))}` : message;
}
