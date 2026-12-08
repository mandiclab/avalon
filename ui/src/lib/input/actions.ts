// Every input device is translated into these few actions. Views only ever
// react to actions, so they work the same with a gamepad, keyboard or remote.

export type Direction = "up" | "down" | "left" | "right";
export type Action = Direction | "confirm" | "back";

export function isDirection(action: Action): action is Direction {
  return action === "up" || action === "down" || action === "left" || action === "right";
}

type Handler = (action: Action) => void;

const handlers = new Set<Handler>();

/** Subscribes to actions; returns the unsubscribe function. */
export function onAction(handler: Handler): () => void {
  handlers.add(handler);
  return () => handlers.delete(handler);
}

export function emit(action: Action): void {
  for (const handler of handlers) handler(action);
}
