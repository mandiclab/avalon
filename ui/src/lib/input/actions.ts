// Every input device is translated into these few actions. Views only ever
// react to actions, so they work the same with a gamepad, keyboard or remote.

export type Direction = "up" | "down" | "left" | "right";
export type Action = Direction | "confirm" | "back";

export function isDirection(action: Action): action is Direction {
  return action === "up" || action === "down" || action === "left" || action === "right";
}

type Handler = (action: Action) => void;

// A stack: only the most recently subscribed handler receives actions. A view
// that is still animating out has subscribed earlier, so it can never react
// to input meant for the view that replaced it. Same for future overlays.
const handlers: Handler[] = [];

/** Subscribes to actions; returns the unsubscribe function. */
export function onAction(handler: Handler): () => void {
  handlers.push(handler);
  return () => {
    const index = handlers.lastIndexOf(handler);
    if (index !== -1) handlers.splice(index, 1);
  };
}

export function emit(action: Action): void {
  handlers.at(-1)?.(action);
}
