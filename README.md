# Muro (NSH)

A wall for your photos and videos on macOS, built with [Native Shell](https://github.com/longbridge/nsh) in Rust. It is a port of [Muro](https://github.com/vaakian/muro), which is built with MyGo, and it draws only with AppKit views and the system's Liquid Glass. There is no web view.

## Features

- Several walls, each an endless canvas to pan (two fingers, Space-drag, the middle button) and zoom (pinch, ⌘-scroll), with a dot grid.
- Drag, resize, rotate, flip, lock and restack items, in five frames, with snapping guides and undo and redo. Items glide into place after arranging or undoing, never after a drag.
- Arrange the selection or the whole wall: grid, masonry, rows, line, column, circle, fan, pile, scatter; spread apart, straighten, tilt, align, distribute; ordered by name, date, kind, size, color or at random.
- A library drawer of the folders you add: search, sort, favorites, a ✓ on what is on the wall; drag pictures onto the wall or drop files from Finder. Thumbnails are cached on disk.
- Videos and GIFs play on the wall; hover a selected video to hear it.
- A full-screen viewer with zoom and pan, a filmstrip and a slideshow with Ken Burns motion.
- A command palette (⌘K), a Settings window (⌘,) and a sidebar that folds to a rail.
- English and 简体中文, switching live. Light, dark or the system's appearance.
- Liquid Glass panels and bars, the system's menus, and nothing drawn by a web view.

HDR photos (with a gain map, or PQ and HLG colors) show brighter than white in the viewer, where the screen can, through the system's image view; HDR videos play in HDR through the system's player. On walls and in thumbnails both show in standard range.

## Keys

| Keys | Does |
| --- | --- |
| ⌘K | Command palette |
| ⌘, | Settings |
| ⌘N / ⌘O / ⌘R | New wall / add a folder / rescan |
| ⌘Z / ⇧⌘Z | Undo / redo |
| ⌘X ⌘C ⌘V ⌘D ⌘A | Cut, copy, paste, duplicate, select all |
| ⌫ | Remove from the wall |
| Arrows (⇧ for 10) | Nudge |
| R / ⇧R, H | Rotate 15° right / left, flip |
| ] / [, ⌘] / ⌘[ | Forward / backward, to front / to back |
| ⌥1–⌥5 | Frame |
| ⌘L | Lock |
| K or tap Space | Play or pause videos |
| Space-drag | Pan |
| Hold ⌘ while dragging | Move without snapping |
| = / −, ⌘0, ⇧1 / ⇧2 | Zoom, actual size, fit all / fit selection |
| ⌘\ / ⇧⌘L | Sidebar / library |
| Enter, P | Open in the viewer, present the wall |
| ⌥⌘N | Names: off / hover / always |
| ← →, Space, F, Esc | In the viewer: step, slideshow, favorite, close |
| = − 0, double-click | In the viewer: zoom in, out, fit |

## Build

Rust 1.97 or newer. `ffmpeg` and `ffprobe` on the `PATH` (Homebrew's are found) give video posters and sizes.

```sh
cargo run -- ~/Pictures/Some\ Folder   # run, adding a folder
cargo test                              # unit tests and headless UI tests
scripts/bundle.sh host                  # dist/Muro.app, .zip and .dmg
scripts/bundle.sh universal             # the same for Apple silicon and Intel
```

Releases are built by GitHub Actions when a `vX.Y.Z` tag is pushed.
