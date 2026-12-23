// avalon's addon API, loaded before every addon's script as `window.avalon`.
// An addon runs in its own sandbox; this is its only way to talk to avalon.
// The full reference is ADDONS.md in the avalon repository.
(() => {
  "use strict";
  const listeners = new Map();
  const pending = new Map();
  let lastCall = 0;

  addEventListener("message", (event) => {
    if (event.source !== parent) return;
    const message = event.data;
    if (message?.type === "event") {
      for (const listener of listeners.get(message.name) ?? []) {
        try {
          listener(message.data);
        } catch (error) {
          console.error(error);
        }
      }
    } else if (message?.type === "reply") {
      const call = pending.get(message.id);
      if (!call) return;
      pending.delete(message.id);
      if (message.error) call.reject(new Error(message.error));
      else call.resolve(message.result);
    }
  });

  function call(method, ...args) {
    return new Promise((resolve, reject) => {
      const id = ++lastCall;
      pending.set(id, { resolve, reject });
      parent.postMessage({ type: "call", id, method, args }, "*");
    });
  }

  window.avalon = Object.freeze({
    /** What avalon speaks, for what the addon shows in it: "en", "sr"... The addon starts anew when it changes. */
    language: location.hash.slice(1) || "en",
    /**
     * Listens to something happening in avalon; returns a function that stops.
     * - "game": the game chosen on the home row ({ id, title }), or null when
     *   none is (another tile, another screen). Sent right away, and on change.
     * - "active": true while avalon is in front, false while a game or another
     *   program is. Sent right away, and on change.
     * - "settings": the values of the settings in this addon's addon.json
     *   ({ shuffle: true }). Sent right away, and whenever the user changes one.
     * - "media": what the user asks of the music in avalon's player, for an
     *   addon that gives it music (see `media`): { action: "play", game, file },
     *   { action: "pause" }, { action: "resume" }, { action: "next" } or
     *   { action: "previous" }. Sent only when it happens.
     */
    on(name, listener) {
      if (!listeners.has(name)) listeners.set(name, new Set());
      listeners.get(name).add(listener);
      call("subscribe", name);
      return () => listeners.get(name).delete(listener);
    },
    /** Names of the files in a folder of this addon ("" for its top folder). */
    files: (folder = "") => call("files", folder),
    /** Names of the folders in a folder of this addon ("" for its top folder). */
    folders: (folder = "") => call("folders", folder),
    /** Makes a folder in this addon (and any missing above it); nothing if it is there. */
    makeFolder: (folder) => call("makeFolder", folder),
    /** Every game in the library, hidden ones left out: [{ id, title, installed }]. */
    games: () => call("games"),
    /**
     * Giving music to avalon's player. The addon plays it; avalon shows it
     * (reading each song's title, artist, album and picture from its tags)
     * and passes on what the user asks (the "media" event).
     */
    media: Object.freeze({
      /** The music there is, by game: [{ game: id, files: [paths in this addon] }]. */
      albums: (albums) => call("mediaAlbums", albums),
      /**
       * What is playing now, each time it changes (a new song, a pause, a skip):
       * { file, game, position, duration, playing, pinned }, seconds for the
       * times; or null when nothing is.
       */
      playing: (now) => call("mediaPlaying", now),
      /** Shows (true) or hides (false) the small player in the corner; the View menu's player stays. */
      corner: (shown) => call("mediaCorner", shown),
    }),
  });
})();
