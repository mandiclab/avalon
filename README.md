# avalon

A console-style game launcher for the TV: a fullscreen library you drive with a gamepad.

## Requirements

- [Rust](https://rustup.rs) (stable)
- [Node.js](https://nodejs.org) LTS
- Platform prerequisites for [Tauri 2](https://v2.tauri.app/start/prerequisites/)
  (on Windows: Microsoft C++ Build Tools and WebView2)

## Run

```sh
npm install
npm run dev     # development, with hot reload
npm run build   # release build and installer
```

## Controls

| Gamepad | Keyboard   | Action                |
| ------- | ---------- | --------------------- |
| D-pad / left stick | Arrows | Move          |
| A       | Enter      | Launch / add / remove |
| B       | Esc        | Back                  |

## Structure

```
crates/avalon-core    Source-agnostic model: Game, GameSource, Catalog, Library
crates/avalon-steam   Steam source: library folders, manifests, artwork, launching
src-tauri             Desktop shell: window and the commands the UI calls
ui                    Svelte interface: input, navigation, views
```

New game sources implement `GameSource` and register in the `Catalog`;
the UI never needs to know where a game comes from.
