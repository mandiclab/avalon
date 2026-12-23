import type { Pad } from "./pads";

// Which controller the user is holding, so on-screen hints show its real
// buttons. Follows the last device that was actually used.

export type Device = "keyboard" | "xbox" | "playstation";

// Avalon is made for the couch: until something is pressed, assume a gamepad.
export const input = $state<{ device: Device }>({ device: "xbox" });

export function usedDevice(device: Device): void {
  if (input.device !== device) input.device = device;
}

/** The buttons shown for a controller. */
export function padDevice(pad: Pad): Device {
  return pad.family === "playstation" ? "playstation" : "xbox";
}
