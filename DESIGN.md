# Design

Muro (NSH) aims to look and behave like a Mac app of macOS 26 and later: the wall fills the window, and everything over it is the system's Liquid Glass. Controls come from `src/ui/` and take the theme's tokens; features never style a control themselves.

## Surfaces

| Surface | Made with | Where |
| --- | --- | --- |
| Bar | `ui::glass_bar()`: a capsule, `GlassEffect::Regular` over a 24 pt blur | The header's tools, the selection bar, the tool bar, the viewer's controls and filmstrip |
| Panel | `ui::glass_panel()`: radius 18, the same glass | The sidebar, the rail, the library drawer, the Arrange popover, the palette |
| Settings window | Opaque, `src/prefs.rs`: a unified title and tab bar over grouped forms (white cards in light, lifted ones in dark) | ⌘, |

Settings are not glass: they keep a window of their own, as Mac apps do. Each tab (General, Wall, Library) titles the window, which sizes itself to the pane. Rows put their label on the left and the system's control on the right: switches, a slider, push buttons, and pop-up buttons that open the system's menu with the current choice checked. Selected segments are white in light and a white wash in dark, never black. Icon buttons are round, so a toggled one sits concentric in a bar's capsule.

Text and icons on glass take the theme's foreground. Over photos and video (the viewer's arrows, a play mark) the glass is `Clear` with white on it.

## Tokens

- Radius: control 8, bar 22; panels `radius::PANEL`, the window's own corners (16.5, measured on macOS 27 for a window without a toolbar) less their 8 pt inset, so they are concentric with it.
- The traffic lights sit at (18.5, 19): centered on the folded rail, and as far from the sidebar's side as from its top.
- Icons: 24×24 SVGs drawn with `currentColor` at a 1.75 stroke (`src/ui/icons.rs`), 16 pt in controls.
- Colors: the theme's `background`, `foreground`, `muted_foreground`, `primary`, `ring`; the polaroid's paper and the snapping guides' pink are the only colors of their own.

## Motion

Durations come from `ui::motion`: `INSTANT` 90 ms, `FAST` 130 ms, `BASE` 170 ms, `SLOW` 220 ms; `motion::appear` (a fade from 97%) and `motion::fade` for things that come in. Modals never use the phone's slide up from the bottom. Everything eases out. Nothing moves after direct manipulation: an item follows the pointer exactly, and lands where it is let go.

| What moves | How | Duration | Why |
| --- | --- | --- | --- |
| A control's wash and press | Background, scale 0.95 | INSTANT | Feedback under the pointer |
| A segmented choice | Background and shadow | FAST | Shows which is on |
| Items after a discrete edit (arrange, undo, redo, fit, zoom buttons, menu edits) | Position, size, turn | SLOW, as a layout animation of the edit's commit (`animate_layout`) | Shows where things went |
| Items while dragged, resized, turned, panned or pinched | None | 0 | Direct manipulation never lags |
| The selection bar | Fade and 8 pt slide | BASE | Appears with a selection |
| The viewer | `ZoomIn` preset on open; `FadeIn` per picture | Preset | Enters from the wall |
| The viewer's controls in a slideshow | Fade out | BASE | Leave the picture alone |
| Ken Burns | Scale to 1.12 and a small drift | The slideshow's time + 600 ms | Only in a slideshow, never when the system asks for less motion |
| Tiles' ✓ and favorites marks | Fade | BASE | State, not decoration |

## HDR

NSH draws images in standard range. The viewer shows HDR photos in `muro/photo` (`src/hdr.rs`), an `NSImageView` registered as a native component that asks for high dynamic range and never takes the pointer, so the viewer's gestures still reach the stage around it. Which photos are HDR is looked at off the main thread when the viewer comes to them and their neighbours; a picture shows in NSH's image view until the look says otherwise.

## Keyboard

Every action has a key or is in the menu bar and the palette (⌘K). Unmodified keys are bound with `When::NotEditing`, so a text field keeps them; ⌘ shortcuts live in the menu bar, which hands edit commands to a focused field. A tap of Space is told from a Space-drag by the key's release.

## Accessibility

Every icon button has a label and a tooltip with its keys. Only the panel that shows is built (sidebar or rail; the wall or the viewer), so VoiceOver never reads hidden controls.
