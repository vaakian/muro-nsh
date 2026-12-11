# Muro (NSH)

A wall for your photos and videos on macOS, built with [Native Shell](https://github.com/longbridge/nsh) in Rust. It is a port of [Muro](https://github.com/vaakian/muro), which is built with MyGo, and it draws only with AppKit views and the system's Liquid Glass. There is no web view.

## Features

- Several walls, each an endless canvas to pan and zoom.
- Drag, resize, rotate, flip, lock and restack items, in five frames, with undo and redo.
- Arrange the selection or the whole wall: grid, masonry, rows, circle, fan, pile, scatter, align and distribute.
- A library drawer of the folders you add: search, sort, favorites; drag pictures onto the wall or drop files from Finder.
- Videos that play on the wall, and a full-screen viewer with a slideshow.

## Keys

| Keys | Does |
| --- | --- |
| ⌘N / ⌘O / ⌘R | New wall / add a folder / rescan |
| ⌘Z / ⇧⌘Z | Undo / redo |
| ⌘X ⌘C ⌘V ⌘D ⌘A | Cut, copy, paste, duplicate, select all |
| ⌫ | Remove from the wall |
| Arrows (⇧ for 10) | Nudge |
| R / ⇧R, H | Rotate 15° right / left, flip |
| ] / [, ⌘] / ⌘[ | Forward / backward, to front / to back |
| ⌥1–⌥5 | Frame |
| ⌘L | Lock |
| K or Space | Play or pause videos |
| = / −, ⌘0, ⇧1 / ⇧2 | Zoom, actual size, fit all / fit selection |
| ⌘\ / ⇧⌘L | Sidebar / library |
| Enter, P | Open in the viewer, present the wall |
| ← →, Space, F, Esc | In the viewer: step, slideshow, favorite, close |

## Build

Rust 1.97 or newer. `ffmpeg` and `ffprobe` on the `PATH` (Homebrew's are found) give video posters and sizes.

```sh
cargo run -- ~/Pictures/Some\ Folder   # run, adding a folder
cargo test                              # unit tests and headless UI tests
scripts/bundle.sh host                  # dist/Muro.app, .zip and .dmg
scripts/bundle.sh universal             # the same for Apple silicon and Intel
```

Releases are built by GitHub Actions when a `vX.Y.Z` tag is pushed.
