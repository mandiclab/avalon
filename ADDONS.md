# Making an avalon addon

An addon is a folder. avalon shows it in the addon manager as a long row with
its banner, icon, name, maker and description, so every addon looks at home
without any design work.

```
my-addon/
  addon.json    what the addon is
  icon.png      square, 512x512 (PNG, JPG, WEBP or SVG)
  banner.png    wide, 1600x400 (4:1), shown behind the addon's row
  main.js       the addon's code
  ...           anything else it needs (pictures, sounds, data)
```

## addon.json

```json
{
  "id": "my-addon",
  "name": "My Addon",
  "version": "1.0.0",
  "author": "Your name",
  "description": "One or two sentences on what it does.",
  "icon": "icon.png",
  "banner": "banner.png",
  "main": "main.js",
  "settings": [{ "id": "shuffle", "name": "Shuffle", "icon": "icons/shuffle.svg", "type": "toggle", "default": false }]
}
```

- `id`: unique, lowercase letters, digits and dashes.
- `icon`, `banner`: optional, paths inside the folder.
- `main`: optional, `main.js` by default.
- `settings`: optional, what the user can set. Each one has an `id` (lowercase
  letters, digits and dashes), the `name` shown, an `icon` (optional) and a
  `type`. For now there is one type, `toggle`: on or off (`default`, off unless
  given). avalon draws the settings at the top of the addon's options menu (the
  three lines) as a row of squares, each with its icon, filled white while on;
  the chosen one's name shows under them. The icon is a picture in the addon's
  folder drawn in one colour from its shape (a line SVG on a 24 grid suits
  best); without one avalon draws two sliders. avalon keeps the values and
  tells the addon (`avalon.on("settings")`).

## The sandbox

`main.js` runs in its own hidden, sandboxed page: it cannot reach avalon, the
disk or the network. It can make folders in its own folder, load files from it by relative path
(`new Audio("songs/theme.flac")`, `<img src="art/logo.png">`) and read their
bytes (`await fetch("songs/theme.flac")`), never another addon's, and talks to
avalon through `window.avalon`:

```js
// The game chosen on the home row ({ id, title }), or null. Called right away
// and on every change.
avalon.on("game", (game) => { ... });

// true while avalon is in front, false while a game or another program is.
// Called right away and on every change.
avalon.on("active", (active) => { ... });

// The values of the addon's settings ({ shuffle: false }). Called right away
// and whenever the user changes one.
avalon.on("settings", (values) => { ... });

// Names of the files, or of the folders, in a folder of the addon ("" for its
// top folder).
const songs = await avalon.files("songs");
const albums = await avalon.folders("albums");

// Makes a folder in the addon (and any missing above it); nothing if it is there.
await avalon.makeFolder("albums/New album");

// Every game in the library, hidden ones left out.
const games = await avalon.games(); // [{ id, title, installed }]
```

`avalon.on` returns a function that stops listening.

### Music in avalon's player

avalon has a music player of its own: what is playing, top left on Home and
on a game's page (a record turning, the needle travelling in as the song
plays), and a whole player in the View button's menu (M on a keyboard). An addon that plays music can fill it. The
addon still plays the music; avalon shows it, reading each song's title,
artist, album, length and cover picture from its tags (a song without a title
is shown by its file name), and passes on what the user asks.

```js
// The music there is, by game (paths in the addon, in playing order).
await avalon.media.albums([{ game: "271590", files: ["music/gta5/theme.mp3"] }]);

// What is playing, each time it changes (a new song, a pause, a skip), with
// the times in seconds; null when nothing is. "title" names it over the song's
// own title ("Theme song", or null). "pinned": continued with Y, it plays on
// whatever game is chosen.
await avalon.media.playing({ file, title, game, position, duration, playing: true, pinned: false });

// What the user asks: "continue" (Y: keep it playing wherever they go),
// "pause", "resume", "next", "previous", { action: "seek", position } (seconds
// into the song) or { action: "play", game, file }. Only when it happens.
// "next" and "previous" come as { action, lands }: the player changes records
// for the new song, and its needle sets down `lands` ms after you tell it the
// new song. Start the new song then (and let the old one fade out meanwhile),
// so what is heard follows what is seen; until it starts the player shows it
// as playing.
// { action: "volume", level } (0 to 1) is the player's volume: sent when the
// addon starts filling the player and each time it changes; play at it.
avalon.on("media", (asked) => { ... });

// Hides (false) or shows again (true) the small player in the corner, for an
// addon that lets the user choose; the player in the View menu always stays.
await avalon.media.corner(false);
```

While a song plays avalon's own ambient music stays quiet. One addon fills the
player at a time: the last one to speak.

The page is never on screen, so `requestAnimationFrame` does not run in it:
use timers (`setInterval`) for anything that changes over time, such as fading
a sound.

## Installing

In avalon: **Addons** (the first tile on the home row) → **Install addon** →
choose the addon's folder. The installed copy lives in avalon's data folder;
**Open folder** in the addon's options opens it.

While developing (avalon started with `open.bat`), installing links the folder
instead of copying it: edit the addon where it is and restart avalon to see
the changes.

## Editions

Addons are left out of the Steam edition entirely (`npm run build:steam`).
All addon code lives in `crates/avalon-addons`, `src-tauri/src/addons` and
`ui/src/addons`, behind the `addons` feature and `__ADDONS__` flag.
