<div align="center">

# Muro (NSH)

**A native wall for your photos and videos.**
Pin them anywhere, layer them, turn and resize them like prints on a studio wall, then tidy up in one click.

[Download for macOS](https://github.com/vaakian/muro-nsh/releases/latest) · [What's new](CHANGELOG.md) · [简体中文](README.zh-CN.md)

![Muro: a wall of pictures with the library drawer](docs/wall.png)

</div>

Muro (NSH) is [Muro](https://github.com/vaakian/muro) rebuilt in Rust on [Native Shell](https://github.com/longbridge/nsh): AppKit views, the system's Liquid Glass, menus and windows, and no web view.

## Features

**A free canvas**
- Put photos, videos and GIFs anywhere on an endless wall: drag them from the library drawer, double-click them, or drop files from Finder.
- Move, resize from a corner, rotate with the knob (Shift snaps to 15°), and flip.
- Layer them: bring to front, send to back, or one step at a time.
- Frames: plain, rounded, polaroid, circle, or floating with a deep shadow.
- Names: off, on hover, or always, over the picture or in a polaroid's strip.
- Lock items in place, duplicate them, copy and paste them, even between walls.
- Select with a click, Shift/⌘-click or a marquee. Snapping guides align items to each other's edges and centers.
- Undo and redo every change. Items glide into place after arranging and undoing, never after a drag.
- Pan with two fingers, Space-drag or the middle button. Zoom by pinching or with ⌘-scroll.

**Arrange in one click**

![The Arrange popover](docs/arrange.png)

- **Layouts**: grid, masonry, rows, line, column, circle, fan, pile, scatter.
- **Tidy**: spread overlapping items apart, straighten, tilt, same width or height, smaller or larger.
- **Align and distribute** the items you've selected.
- **Order by**: as placed, name, date, kind, size, **color**, or at random.

Tools apply to the selection, or to the whole wall when nothing is selected.

**Library and viewing**

![The viewer with its info panel](docs/viewer.png)

- Add folders: Muro scans them in the background, keeps an index, and caches thumbnails on disk. It reads JPEG, PNG, WebP, HEIC, GIF, MP4, MOV and more.
- The library drawer browses All Media, Photos, Videos, Favorites or a single folder, with search and sorting. A ✓ marks what's already on the wall.
- Videos and GIFs play on the wall. Hover over one to play or pause it, or press K (or tap Space with videos selected). Hover over a selected video to hear it.
- A full-screen viewer with zoom, pan, a filmstrip, the system's video controls, an info panel and a slideshow with Ken Burns motion.
- **HDR photos** (a gain map, Apple's or ISO 21496-1's, or PQ and HLG colors) show brighter than white in the viewer, where the screen can, marked HDR.
- Keep as many walls as you like. A command palette (⌘K) reaches every action.

**Made to fit in**

![Settings](docs/settings.png)

- **Settings** (⌘,) in a window of its own, as Mac apps have: language, appearance, names, the frame of new items, snapping, the dot grid, videos on walls, slideshow timing, library folders and the thumbnail cache.
- **English and 简体中文**: Muro follows the system language and switches live.
- **Light, dark or the system's** appearance.
- **Liquid Glass**: the sidebar, the drawer, the wall's bars, popovers, the palette and the viewer's controls.
- The **sidebar folds** to a slim rail of wall covers and library icons (⌘\\).

## Install

Download the latest `.dmg` from [Releases](https://github.com/vaakian/muro-nsh/releases/latest), open it, and drag **Muro** to Applications. It runs on Apple silicon and Intel Macs.

The app is ad-hoc signed and not notarized, so on first launch macOS may refuse to open it. Right-click Muro → **Open**, or run:

```sh
xattr -dr com.apple.quarantine /Applications/Muro.app
```

Muro works without extra tools. If [FFmpeg](https://ffmpeg.org) is installed (`brew install ffmpeg`), it is used for video posters and sizes.

## Keyboard

| Action | Keys |
| --- | --- |
| Command palette | ⌘K |
| Settings | ⌘, |
| New wall · Add folder · Rescan | ⌘N · ⌘O · ⌘R |
| Library drawer · Fold sidebar | ⇧⌘L · ⌘\ |
| Undo · Redo | ⌘Z · ⇧⌘Z |
| Select all · Deselect | ⌘A · Esc |
| Duplicate · Copy · Cut · Paste | ⌘D · ⌘C · ⌘X · ⌘V |
| Remove from wall | ⌫ |
| Bring forward · Send backward | ] · [ |
| Bring to front · Send to back | ⌘] · ⌘[ |
| Rotate 15° · Flip | R / ⇧R · H |
| Frame (plain … floating) | ⌥1 – ⌥5 |
| Lock / unlock | ⌘L |
| Names: off / hover / always | ⌥⌘N |
| Nudge | Arrows (Shift: ×10) |
| Zoom in · out · 100% | = · − · ⌘0 |
| Fit all · Fit selection | ⇧1 · ⇧2 |
| Pan | Space-drag, two fingers |
| Move without snapping | Hold ⌘ while dragging |
| Open in viewer · Present | Return · P |
| Play / pause videos | K · tap Space (selected) |
| Viewer: step · first · last | ← → · Home · End |
| Viewer: slideshow · favorite · info · close | P · F · I · Esc |
| Viewer: zoom · fit | = − · ⌘0, double-click |

## Build from source

You need macOS and Rust 1.97 or later.

```sh
git clone https://github.com/vaakian/muro-nsh && cd muro-nsh
cargo run -- ~/Pictures        # run, adding a folder to the library
cargo test                     # unit tests and headless UI tests
scripts/bundle.sh host         # dist/Muro.app, a .zip and a .dmg
scripts/bundle.sh universal    # the same for Apple silicon and Intel
```

Releases are built by GitHub Actions when a `vX.Y.Z` tag is pushed.

## How it's made

| File | What it does |
| --- | --- |
| `src/lib.rs` | The app, its window, menus and keys |
| `src/state.rs` | The app's state and every action on it |
| `src/model.rs` | Media, walls, placements, settings, and the JSON store |
| `src/library.rs` | Folder scanning, the index, and image and video probing |
| `src/thumbs.rs` | Thumbnails: the disk cache, `sips`, Quick Look and FFmpeg |
| `src/wall.rs` | The wall: camera, selection, drag, snapping, resize, rotate, the bars |
| `src/arrange.rs` | Pure layout and tidy algorithms behind Arrange |
| `src/drawer.rs` | The library drawer |
| `src/viewer.rs` | The full-screen viewer and its info panel |
| `src/hdr.rs` | HDR photos: ImageIO tells them, an `NSImageView` shows them |
| `src/prefs.rs` | The Settings window |
| `src/sidebar.rs`, `src/settings.rs` | The sidebar and its folded rail |
| `src/palette.rs` | The command palette |
| `src/i18n.rs`, `locales/` | English and 简体中文 |
| `src/ui/` | Controls, glass, icons and motion |

[DESIGN.md](DESIGN.md) writes down the surfaces, tokens and motion.
