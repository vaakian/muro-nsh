# Changelog

## Unreleased

- The viewer's info panel (I): kind, dimensions, duration, dynamic range, size, date, folder and the walls an item is on, with Show in Finder, Open and Copy Path.
- Home and End go to the viewer's first and last item.
- Settings has an About pane, and the Library pane says whether FFmpeg is installed.
- A README in English and in 简体中文, with screenshots.

## v0.2.0

- Thumbnails cached on disk, made by the system's `sips` (HEIC, WebP, RAW) and Quick Look's posters when FFmpeg is missing; the wall shows the file itself once an item is large.
- Order layouts by color.
- Snapping guides: items meet each other's edges and centers while dragged; hold ⌘ to move freely.
- Pan with Space-drag or the middle button; a tap of Space still plays or pauses.
- A dot grid on the wall.
- A Settings window (⌘,), as Mac apps have, with General, Wall and Library tabs: language, appearance, names, the frame of new items, snapping, the dot grid, videos on walls, slideshow timing, library folders and the thumbnail cache.
- The sidebar folds to a rail of wall covers and library icons (⌘\).
- The command palette (⌘K), with a button in the header.
- The viewer zooms and pans (pinch, ⌘-scroll, double-click, = − 0), shows a filmstrip, and drifts slowly in a slideshow (Ken Burns).
- HDR photos in the viewer: a gain map (Apple's or ISO 21496-1's) or PQ and HLG colors show in high dynamic range, marked HDR.
- English and 简体中文, following the system or chosen in Settings or the palette, switching live.
- Snappier motion throughout; round icon buttons; a wider rail that holds the window's buttons.
- Items glide into place after arranging, undo and redo, fitting and menu edits, never after a drag.

Fixed:

- New items from the library go beside what the wall has, several in a masonry, instead of on top of each other.
- Pictures show on the wall after a relaunch.
- The viewer's arrows read over bright pictures.
- The traffic lights sit inside the sidebar's corner and centered on the rail.

Muro now keeps its data under `dev.muro.nsh` (v0.1.0 used a folder named `default`): walls made with v0.1.0 do not carry over.

## v0.1.0

The first build of Muro on Native Shell (NSH): a port of the MyGo app to Rust, on AppKit with Liquid Glass.

- Walls: several of them, made, renamed and deleted from the sidebar.
- An endless canvas: pan with two fingers, zoom by pinching or ⌘-scrolling, fit all or the selection.
- Items on the wall: drag, resize from a corner, rotate with the knob (Shift snaps to 15°), flip, lock, restack, duplicate, copy and paste, with undo and redo.
- Frames: plain, rounded, polaroid, circle and floating.
- Selection by click, Shift/⌘-click and marquee, with a glass bar of commands over it.
- Arrange: grid, masonry, rows, line, column, circle, fan, pile, scatter; spread apart, align, distribute, same size, straighten, tilt, in an order of your choice.
- A library drawer: search, sort and sources (all, photos, videos, favorites, each folder); drag or double-click a picture onto the wall; files from Finder drop onto it too.
- Videos play on the wall, muted until hovered while selected; posters come from ffmpeg when it is installed.
- A full-screen viewer with a slideshow and favorites.
- The system's menu bar and context menus, with keyboard shortcuts for every command.

Not yet ported: HDR, translations, snapping guides, the Ken Burns slideshow and a Settings window.
