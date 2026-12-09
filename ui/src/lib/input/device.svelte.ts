// Which controller the user is holding, so on-screen hints show its real
// buttons. Follows the last device that was actually used.

export type Device = "keyboard" | "xbox" | "playstation";

// Avalon is made for the couch: until something is pressed, assume a gamepad.
export const input = $state<{ device: Device }>({ device: "xbox" });

export function usedDevice(device: Device): void {
  if (input.device !== device) input.device = device;
}

// Sony's USB vendor id, or the names its pads report (DualSense, DualShock).
const PLAYSTATION = /054c|dualsense|dualshock|playstation|wireless controller/i;

/** The button family of a gamepad, from the id the browser reports for it. */
export function padFamily(pad: Gamepad): Device {
  return PLAYSTATION.test(pad.id) ? "playstation" : "xbox";
}
