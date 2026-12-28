// What is chosen stands in the light (.framed, app.css), and once the cursor
// rests on it, that light lives: the lamp above it sways, very slowly, from one
// side to the other. Nothing runs along the edge and nothing passes over the
// picture; the top edge is brighter for a while, then the left one.
//
// The edge is there three times, lit from the top left, as always, from the
// top right and from the bottom left. Only their opacity changes, one giving
// way to another, so there is never more light than there was, and all of it
// stays on the graphics card. An animation without any effect, which app.css
// gives whatever is chosen, says that it has been so for a while: gone through
// quickly, nothing begins to sway.

import { onPace, pace } from "./pace";

/** From one side to the other and back (ms). */
const SWAY_MS = 14_000;
/** It comes in this slowly (ms). */
const COMES_MS = 1600;
/** The animation in app.css that says the cursor rests. */
const RESTS = "rests";
const LIT = ".framed:is(.focused, .chosen)";

/** How strongly the edge is lit from each side on the way there and back. */
const WAY = {
  left: [1, 0.15, 1, 0.15, 1],
  right: [0, 1, 0, 0, 0],
  below: [0, 0, 0, 1, 0],
};

/** All there are, the last one chosen last: only that one moves (a menu over a screen, and what is chosen under it). */
const lamps: Lamp[] = [];
let still = false;

function tend(): void {
  lamps.forEach((lamp, i) => lamp.sway(!still && i === lamps.length - 1));
}

class Lamp extends HTMLElement {
  private swaying: Animation[] = [];
  private unpaced = () => {};

  connectedCallback(): void {
    this.ariaHidden = "true";
    this.swaying = Object.entries(WAY).map(([side, way]) => {
      const edge = document.createElement("i");
      edge.className = side;
      this.append(edge);
      return edge.animate(
        way.map((opacity) => ({ opacity, easing: "ease-in-out" })),
        { duration: SWAY_MS, iterations: Infinity, easing: this.steps() },
      );
    });
    this.unpaced = onPace(() => this.swaying.forEach(({ effect }) => effect?.updateTiming({ easing: this.steps() })));
    this.animate([{ opacity: 0 }, { opacity: 1 }], { duration: COMES_MS, easing: "ease-in-out" });
    // The cursor has gone on, and the light with it (app.css).
    this.addEventListener("transitionend", ({ target }) => {
      if (target === this && !this.parentElement?.matches(LIT)) this.remove();
    });
    lamps.push(this);
    tend();
  }

  disconnectedCallback(): void {
    this.unpaced();
    this.swaying.forEach((animation) => animation.cancel());
    lamps.splice(lamps.indexOf(this), 1);
    tend();
  }

  /** On the beat of all that drifts (drift.ts). */
  private steps = () => `steps(${Math.round(SWAY_MS / pace.beat)})`;

  sway(goes: boolean): void {
    for (const animation of this.swaying) {
      if (!goes) animation.pause();
      else if (animation.playState !== "running") {
        animation.play();
        animation.ready.then(
          () => {
            if (typeof animation.startTime === "number")
              animation.startTime = pace.grid + Math.round((animation.startTime - pace.grid) / pace.beat) * pace.beat;
          },
          () => {}, // Gone before it began.
        );
      }
    }
  }
}

/** Nobody sees it (avalon is away, or only the quiet screen is there): it stands still. */
export function holdLamps(value: boolean): void {
  still = value;
  tend();
}

/** Lights whatever the cursor comes to rest on, from now on. */
export function startLamps(): () => void {
  if (!customElements.get("a-lamp")) customElements.define("a-lamp", Lamp);
  const onRest = ({ animationName, target }: AnimationEvent) => {
    if (animationName !== RESTS || !(target instanceof HTMLElement) || !target.matches(LIT)) return;
    if (!target.querySelector(":scope > a-lamp")) target.append(document.createElement("a-lamp"));
  };
  document.addEventListener("animationstart", onRest);
  return () => document.removeEventListener("animationstart", onRest);
}
