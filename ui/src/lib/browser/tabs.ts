// The browser's tabs from one time avalon runs to the next: what they were, not
// their pages. Nothing of them is loaded until one is opened.

const KEY = "avalon.browser.tabs";

/** What is kept of one: where it is, how it looked, and how far it was. */
export interface KeptTab {
  url: string;
  page: string;
  icon: string;
  title: string;
  artist: string;
  picture: string;
  position: number;
  duration: number;
}

const only = ({ url, page, icon, title, artist, picture, position, duration }: KeptTab): KeptTab => ({ url, page, icon, title, artist, picture, position, duration });

export const keepTabs = (tabs: KeptTab[]) => localStorage.setItem(KEY, JSON.stringify(tabs.map(only)));

export function tabsBefore(): KeptTab[] {
  try {
    return (JSON.parse(localStorage.getItem(KEY) ?? "[]") as KeptTab[]).filter(({ url }) => URL.canParse(url)).map(only);
  } catch {
    return [];
  }
}
