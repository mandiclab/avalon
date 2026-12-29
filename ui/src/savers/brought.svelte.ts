// The savers addons bring (src/addons), and which of all there are is shown.

import { say } from "../lib/lang";
import { SAVERS, type OwnSaver, type Saver, type Shown } from "./ids";

export interface BroughtSaver {
  id: Saver;
  name: string;
  /** The page that fills the screen (URL). */
  page: string;
}

/** By the addon's id. */
const brought = $state<Record<string, BroughtSaver[]>>({});

/** An addon's savers, for as long as it is switched on; none takes them back. */
export function bringSavers(source: string, savers: BroughtSaver[]): void {
  if (savers.length > 0) brought[source] = savers;
  else delete brought[source];
}

/** The one with this id, if an addon brings it now. */
export const broughtSaver = (id: Shown | null): BroughtSaver | undefined =>
  Object.values(brought)
    .flat()
    .find((saver) => saver.id === id);

/** Every saver there is now, in the order Settings offers them. */
export const savers = (): Saver[] => [...SAVERS, ...Object.values(brought).flatMap((all) => all.map(({ id }) => id))];

/** The one that was chosen; the space while its addon is off or gone (it comes back with it). */
export const saverThere = (chosen: Saver): Saver => (savers().includes(chosen) ? chosen : "space");

/** What Settings calls it. */
export const saverName = (id: Saver): string => broughtSaver(id)?.name ?? say.settings.saver.names[id as OwnSaver];
