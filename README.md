# avalon

A console-style launcher for your Steam games: a fullscreen library for the TV that you drive with a gamepad.

**Coming to Steam.** Buying it there will be the best way to support avalon. Here it is free.
<!-- When the Steam page is up: **[Buy avalon on Steam](address)** instead of "Coming to Steam", still first. -->

Ko-fi and GitHub Sponsors are on their way too.
<!-- When they are up, in this order: [Support avalon on Ko-fi](address) · [GitHub Sponsors](address) -->

## What it does

- Your Steam games on shelves, as covers or as boxes, with their achievements, playtime, screenshots, manuals and patch notes.
- A feed of what is new in the games you play, your wishlist, downloads, and a trophy for every perfect game.
- Films, series, music and clips from your own folders, and a browser, all with the controller.
- An overlay over the game: volume, achievements, the mouse and keyboard, back to avalon.
- Xbox, PlayStation and other controllers, paired from the couch.
- English and Serbian.

## Install (Windows)

Download the newest installer from [Releases](https://github.com/mandiclab/avalon/releases) and run it.
avalon finds the games of the Steam installed on the computer by itself. It is a beta: expect bugs and changes.

### On a TV

With the TV connected, choose it in Settings > Display > Screen. While avalon runs, only the TV is on and games open on
it; your other screens come back when you exit. This also avoids the tearing a TV can show when it duplicates a monitor.

## Build it yourself

You need:

- [Rust](https://rustup.rs) (stable)
- [Node.js](https://nodejs.org) LTS
- Platform prerequisites for [Tauri 2](https://v2.tauri.app/start/prerequisites/)
  (on Windows: Microsoft C++ Build Tools and WebView2)
- [CMake](https://cmake.org), which builds SDL, the part that reads controllers
  (on Windows it is already in the Build Tools, and found there)

```sh
npm install
npm run dev     # development, with hot reload
npm run build   # release build and installer
```

`npm run build:release` also signs the installer and writes `updates.json`, from which avalon learns of its new versions.
Where it looks and the public key are under `plugins.updater` in `src-tauri/tauri.conf.json`; without a key it looks for
none. How to make the key is at the top of [scripts/build-release.mjs](scripts/build-release.mjs).

## Controls

| Gamepad | Keyboard   | Action                |
| ------- | ---------- | --------------------- |
| D-pad / left stick | Arrows | Move |
| A       | Enter      | Open, start, choose |
| B       | Esc        | Back |
| Menu    | Tab        | Options of what is chosen |
| View    | M          | View menu: Search, Home, Library, Browser, Media, Wishlist, Downloads, Settings |
| LB / RB | Page Up / Page Down | Previous / next |
| RT held | Shift held | Carry a game or a shelf |
| X       | Space      | Pause the music; on the Store tile, the wishlist; in Media, how it looks |
| Y       | C          | Keep the music playing |
| View, then Search | F | Search everything you have, and the web |
| Xbox / PS / Steam button | Home | System menu; over a game (the controller's button only), avalon's overlay |

Over a game's launcher or a window of Steam's the controller is the mouse: the left
stick or the touchpad moves it, A clicks, X is the right button, the right stick
scrolls, B is Escape and Y brings a keyboard. Over a game it is turned on in the overlay.

## Addons

Addons are made and installed as plain folders: see [ADDONS.md](ADDONS.md).
None comes with avalon, and the Steam edition has no addons at all.

## Game Music

While a game is chosen, its own music plays. avalon brings no songs, only a folder
for each installed game to put yours in: **Settings** → **Audio** → **Game Music** →
**Your songs** opens them. In each there are three: `theme` (plays first),
`soundtrack` and `user tracks`. MP3, FLAC, OGG, OPUS, WAV, M4A and AAC all play, and what you add is
there when you come back to avalon.

## Structure

```
crates/avalon-core    Source-agnostic model: Game, GameSource, Catalog, Library
crates/avalon-steam   Steam source: library folders, manifests, artwork, launching
crates/avalon-media   Films, series, music and clips: folders, tags, pictures, intros
crates/avalon-addons  Installed addons and their files
crates/avalon-pads    Controllers of every kind, read through SDL
src-tauri             Desktop shell: window and the commands the UI calls
ui                    Svelte interface: input, navigation, views
```

New game sources implement `GameSource` and register in the `Catalog`;
the UI never needs to know where a game comes from.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Code from others is taken in only with their consent that avalon with it may
also be sold.

## Licence

Copyright © 2026 mandiclab

avalon is free software: you may use, study, change and share it under the terms of the
[GNU General Public License, version 3](LICENSE). It comes with no warranty.

The name avalon, its logo and the name mandiclab are not part of that. They are reserved: a changed avalon that you share
needs a name and a logo of its own, and may not look as if it came from mandiclab. Saying that it is based on avalon is
fine.

avalon is not made by Valve and has no ties to it. Steam is a trademark of Valve Corporation.
