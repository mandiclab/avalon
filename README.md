# avalon

A console-style launcher for your Steam games: a fullscreen library for the TV that you drive with a gamepad.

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
| View    | M          | View menu: Search, Home, Library, Browser, Media, Wishlist, Settings |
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
Those in `addons` come with avalon. Each is a project of its own, taken in with
`node scripts/take-addon.mjs <its folder>`; the Steam edition has none.

One comes with it: Needle, which plays your games' own music. avalon brings no
songs, only a folder for each game to put yours in.

## Structure

```
crates/avalon-core    Source-agnostic model: Game, GameSource, Catalog, Library
crates/avalon-steam   Steam source: library folders, manifests, artwork, launching
crates/avalon-addons  Installed addons and their files
crates/avalon-pads    Controllers of every kind, read through SDL
addons                The addons that come with avalon
src-tauri             Desktop shell: window and the commands the UI calls
ui                    Svelte interface: input, navigation, views
```

New game sources implement `GameSource` and register in the `Catalog`;
the UI never needs to know where a game comes from.
