// One line of text as it is being written: the text, and where in it.

export interface Line {
  text: string;
  at: number;
}

export const line = (text = ""): Line => ({ text, at: text.length });

export const typed = ({ text, at }: Line, more: string): Line => {
  const clean = more.replace(/[\r\n]+/g, " ");
  return { text: text.slice(0, at) + clean + text.slice(at), at: at + clean.length };
};

/** Without the letter before the cursor (a whole one: some are two units long). */
export const erased = ({ text, at }: Line): Line => {
  const before = [...text.slice(0, at)].slice(0, -1).join("");
  return { text: before + text.slice(at), at: before.length };
};

export const moved = ({ text, at }: Line, by: 1 | -1): Line => ({ text, at: Math.min(Math.max(at + by, 0), text.length) });
