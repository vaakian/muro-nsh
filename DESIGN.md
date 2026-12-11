# Design

Muro (NSH) aims to look and behave like a Mac app of macOS 26 and later: the wall fills the window, and everything over it is the system's Liquid Glass. Controls come from `src/ui/` and take the theme's tokens; features never style a control themselves.

## Surfaces

| Surface | Made with | Where |
| --- | --- | --- |
| Bar | `ui::glass_bar()`: a capsule, `GlassEffect::Regular` over a 24 pt blur | The header's tools, the selection bar, the tool bar, the viewer's controls and filmstrip |
| Panel | `ui::glass_panel()`: radius 18, the same glass | The sidebar, the rail, the library drawer, the Arrange popover, Settings, the palette |
| Card | `ui::settings_group()`: a 4.5% wash of the text color | Rows in Settings |

Text and icons on glass take the theme's foreground. Over photos and video (the viewer's arrows, a play mark) the glass is `Clear` with white on it.

## Tokens

- Radius: control 8, bar 22, panel 18.
- Icons: 24×24 SVGs drawn with `currentColor` at a 1.75 stroke (`src/ui/icons.rs`), 16 pt in controls.
- Colors: the theme's `background`, `foreground`, `muted_foreground`, `primary`, `ring`; the polaroid's paper and the snapping guides' pink are the only colors of their own.

## Motion

Durations come from `ui::motion`: `INSTANT` 120 ms, `FAST` 180 ms, `BASE` 240 ms, `SLOW` 360 ms. Everything eases out. Nothing moves after direct manipulation: an item follows the pointer exactly, and lands where it is let go.

| What moves | How | Duration | Why |
| --- | --- | --- | --- |
| A control's wash and press | Background, scale 0.95 | INSTANT | Feedback under the pointer |
| A segmented choice | Background and shadow | FAST | Shows which is on |
| Items after a discrete edit (arrange, undo, redo, fit, zoom buttons, menu edits) | Position, size, turn | SLOW, only while `app.animating` (450 ms after the edit) | Shows where things went |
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
