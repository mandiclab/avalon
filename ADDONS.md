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
  "settings": [{ "id": "shuffle", "name": "Shuffle", "icon": "icons/shuffle.svg", "type": "toggle", "default": false }],
  "shelfThemes": [],
  "languages": { "sr": { "description": "...", "settings": { "shuffle": "Izmešaj" } } }
}
```

- `id`: unique, lowercase letters, digits and dashes.
- `icon`, `banner`: optional, paths inside the folder.
- `main`: optional, `main.js` by default. An addon without that file runs no
  code (one that only brings shelf themes or screensavers needs none).
- `shelfThemes`: optional, looks for the shelves on Home (see Shelf themes).
- `savers`: optional, what the screensaver can show (see Screensavers).
- `settings`: optional, what the user can set. Each one has an `id` (lowercase
  letters, digits and dashes), the `name` shown, an `icon` (optional) and a
  `type`. For now there is one type, `toggle`: on or off (`default`, off unless
  given). avalon draws the settings at the top of the addon's options menu (the
  three lines) as a row of squares, each with its icon, lit while on;
  the chosen one's name shows under them. The icon is a picture in the addon's
  folder drawn in one colour from its shape (a line SVG on a 24 grid suits
  best); without one avalon draws two sliders. avalon keeps the values and
  tells the addon (`avalon.on("settings")`).

- `languages`: optional, the description and the names of the settings and the
  `savers` (by their ids) in the other languages avalon speaks, by code (`sr`). What is
  left out is shown as it is above.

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

// true while avalon is in front, false while a game or another program is,
// and from the moment a game is started.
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

`avalon.on` returns a function that stops listening. `avalon.language` is what
avalon speaks (`"en"`, `"sr"`), for the few words an addon shows itself; when
the user changes it, the addon starts anew.

### Music in avalon's player

avalon has a music player of its own, filled by its Game Music and the user's
own songs: what is playing, top left on Home and
on a game's page (the song's cover), and a whole player in the View button's menu (M on a keyboard). An addon that plays music can fill it. The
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
// After "next" and "previous" the player shows the new song as playing until it
// starts: tell it which one at once, and let the old one fade out meanwhile.
// { action: "volume", level } (0 to 1) is the player's volume, avalon's total
// volume counted in: sent when the addon starts filling the player and each
// time it changes; play at it.
avalon.on("media", (asked) => { ... });

// Hides (false) or shows again (true) the small player in the corner, for an
// addon that lets the user choose; the player in the View menu always stays.
await avalon.media.corner(false);
```

While a song plays avalon's own ambient music stays quiet. One addon fills the
player at a time: the last one to speak.

The page is never seen: do not count on `requestAnimationFrame` in it, use
timers (`setInterval`) for anything that changes over time, such as fading
a sound.

## Shelf themes

A shelf pinned on Home can wear a theme: its games stand in boxes, and a scene
fills the screen behind them. The user picks one in the shelf's options,
**Shelf theme**. A theme with a `case` is also offered for single games, in a
game's options under **Game box**: that game then stands in it on any shelf,
among boxes of other themes (the scene and the mark are the shelf's alone).
A theme needs no code, only pictures and their places, in
`addon.json`; avalon draws it and turns the boxes. Themes come and go
with the addon's switch.

```json
"shelfThemes": [
  {
    "id": "my-box",
    "name": "My box",
    "mark": "marks/my-box.svg",
    "scene": "scenes/my-box.html",
    "art": 0,
    "case": {
      "width": 130, "height": 190, "depth": 14.5,
      "size": 1,
      "plastic": "#0d0e11",
      "art": [2.5, 20, 125.5, 167],
      "front": "cases/front.svg",
      "spine": "cases/spine.svg",
      "title": { "top": 63, "length": 106, "ink": "#0b0b0c", "size": 7.4, "font": "Arial, sans-serif", "weight": 700 }
    }
  }
]
```

Only `id` and `name` are needed.

- `mark`: a picture that names the shelf, shown small above it on the right.
- `scene`: a page of the addon behind the shelf, sandboxed like `main.js` (its
  scripts must be files, not inline). It gets `message` events from its parent
  with `{ type: "scene", shown }`: draw only while `shown`. Paint the whole page:
  nothing of avalon's own theme is drawn behind it. Slow movement needs no more
  than 60 frames a second, however fast the screen. The message also carries
  `beat: { every, at }`: milliseconds between two frames of avalon's own (30 a
  second when Graphics is on Low) and when one was (as `performance.timeOrigin +
  performance.now()`); and `there`: false once the shelf has left the screen, when
  the scene may give back the memory of its canvas (a menu only makes `shown` false). Unlike `main.js` the page
  is seen, so `requestAnimationFrame` works. It may run in avalon's own
  process: never hold it up (wait for shaders without asking for them).
  It is also told of its shelf, each time that or the cursor changes:
  `{ type: "games", games: [{ hours, perfect }], chosen }`: for each game, in
  the shelf's order, the hours played and whether all its achievements are
  unlocked (never which game it is); `chosen` is the place of the one the
  cursor is on, -1 for none. A scene on its way out keeps its own shelf's
  games; it is never told of the next one's.
  A game that stands in the theme's box also **starts** in its scene: the shelves go, "starting game" is written at
  the foot of the screen, and the message carries `starting: true` until the game comes up or the user stops
  waiting. `chosen` is that game then. A scene that takes no notice stays as it is; one that does may use the
  whole screen, but for the line of words. When it ends, go back softly while `shown`, and at once while not.
- `art`: how strongly the chosen game's own art shows over the scene, 0 to 1
  (1 unless given).
- `case`: the box; plain covers without it. Every length is in millimetres.
  - `size`: its height on the shelf, 1 (the default) being a plain cover's.
  - `round`: how far its corners are rounded away from the spine (none unless
    given).
  - `plastic`: the colour it is moulded in (CSS), seen where no picture is.
  - `art`: where the game's cover lies on the front: left, top, width, height.
    It fills that room, cut to fit.
  - `front` is drawn over the cover (leave its place clear), `spine` down the
    left side (its left edge is the back of the box; with compact shelves it is
    all that is seen of a game that is not chosen). Each fills its side.
  - `title`: the game's name down the spine: from `top`, `length` long. A name
    too long for that is written smaller. `size`, `font` (CSS, of the computer's
    own fonts) and `weight` are avalon's own unless given.

SVG suits every picture. An SVG here cannot use fonts other than the
computer's own: draw its words as lines.

## Screensavers

An addon can bring something for avalon's screensaver to show. It is offered in
**Settings** → **Display** → **Screensaver** → **What it shows** while the addon is on.

```json
"savers": [{ "id": "rain", "name": "Rain", "page": "rain.html" }]
```

`page` is a page of the addon, sandboxed like a shelf theme's scene (its scripts
must be files, not inline). It is there only while the screensaver is seen, over
the whole screen. Its parent sends it `{ type: "saver", beat: { every, at } }`
once it has loaded and again if the beat changes: draw on that beat, as a scene
does. Nothing in it may ever stand still, so that no picture stays in an OLED
screen. It hears no keys: any press goes to avalon, which takes it away.

## Installing

In avalon: **Settings** → **Addons** → **Install addon** →
choose the addon's folder. The installed copy lives in avalon's data folder;
**Open folder** in the addon's options opens it.

While developing (avalon started with `open.bat`), installing links the folder
instead of copying it: edit the addon where it is and restart avalon to see
the changes.

## Editions

Addons are left out of the Steam edition entirely (`npm run build:steam`).
All addon code lives in `crates/avalon-addons`, `src-tauri/src/addons` and
`ui/src/addons`, behind the `addons` feature and `__ADDONS__` flag.
