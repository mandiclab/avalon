/**
 * The first of `sources` that loads, fully decoded. Showing an image only once
 * it is decoded keeps large art from being decoded mid-animation, which would
 * drop frames on 60 Hz screens.
 */
export async function firstDecoded(sources: string[]): Promise<string | undefined> {
  for (const src of sources) {
    const image = new Image();
    image.src = src;
    try {
      await image.decode();
      return src;
    } catch {
      // Missing or broken: try the next candidate.
    }
  }
  return undefined;
}
