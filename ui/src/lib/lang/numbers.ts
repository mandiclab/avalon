// Whole numbers as a language writes them: "1,337" or "1.337".

/** Made on the first number asked for: only the language in use makes one. */
export function numbersOf(locale: string): (n: number) => string {
  let format: Intl.NumberFormat | null = null;
  return (n) => (format ??= new Intl.NumberFormat(locale)).format(n);
}
