//! The wall: a free canvas of items. Pan with two fingers, zoom by pinching
//! or ⌘-scrolling; drag items, resize them from a corner, turn them with the
//! knob; select with a click, Shift/⌘-click or a marquee.

use std::collections::HashMap;

use nsh_base::{popover, theme};
use nsh_core::{
    element::desktop::{MenuItem, popup_menu},
    prelude::*,
};

use crate::{
    arrange::{Rect, Tool},
    i18n::{tr, trf},
    library::duration_label,
    model::{Frame, Kind, Media, NameMode, POLAROID_BOTTOM, POLAROID_PAD, Placement, url_path},
    state::{App, Order, app},
    ui::{self, Icon, motion},
};

/// The polaroid's paper, light and dark.
fn paper() -> AdaptiveColor {
    AdaptiveColor::rgb(0xfbfaf6, 0xeeece6)
}

/// The item's box on screen, before it turns.
fn screen_rect(app: App, p: &Placement, m: Option<&Media>) -> Rect {
    let cam = app.cam.get();
    let r = p.rect(m);
    let (x, y) = cam.to_screen(r.x, r.y);
    Rect {
        x,
        y,
        w: r.w * cam.zoom,
        h: r.h * cam.zoom,
        rot: r.rot,
    }
}

/// A click that follows another on the same thing within this time is a
/// double click.
const DOUBLE_CLICK_MS: f64 = 350.0;

/// The wall, filling its parent.
pub fn wall() -> impl IntoElement {
    let app = app();
    // A press on the empty wall: where it started, for the marquee.
    let marquee_from = stored((0.0_f32, 0.0_f32));
    let marquee_add = stored(false);
    // A drag with Space held (or the middle button) pans: the last delta.
    let panning = stored(None::<(f32, f32)>);
    let middle = stored(None::<(f32, f32)>);
    // The wall takes the focus once shown, and again when pressed.
    effect(move || app.wall_ref.focus());
    view()
        .absolute()
        .inset(px(0.0))
        .overflow_hidden()
        .element_ref(&app.wall_ref)
        .test_id("wall")
        .focusable(true)
        .bg(move || theme().background)
        .on_layout(move |b: &Bounds<Points>| app.view_size.set((b.size.width.0, b.size.height.0)))
        .on_wheel(move |e: &WheelEvent| {
            app.stop_animating();
            let d = e.delta.points(px(16.0));
            app.origin.set((
                e.page_position.x.0 - e.position.x.0,
                e.page_position.y.0 - e.position.y.0,
            ));
            if e.modifiers.cmd || e.modifiers.ctrl {
                let factor = (1.0 - d.y.0 / 300.0).clamp(0.5, 2.0);
                app.cam
                    .update(|c| c.zoom_about(factor, e.position.x.0, e.position.y.0));
            } else {
                app.cam.update(|c| {
                    c.tx -= d.x.0;
                    c.ty -= d.y.0;
                });
            }
        })
        .on_pinch(move |e: &PinchEvent| {
            app.stop_animating();
            let factor = (1.0 + e.delta.0).clamp(0.5, 2.0);
            app.cam
                .update(|c| c.zoom_about(factor, e.position.x.0, e.position.y.0));
        })
        .on_file_drop(move |e: &FileDropEvent| {
            let paths: Vec<_> = e.uris.iter().filter_map(|u| url_path(u)).collect();
            let at = e.page_position.unwrap_or_default();
            app.drop_files(paths, at.x.0, at.y.0);
        })
        // The marquee, from a press on the empty wall.
        .claim_touches(TouchClaim::on_start())
        .on_responder_grant(move |e: &ResponderEvent| {
            app.origin
                .set((e.page.x.0 - e.location.x.0, e.page.y.0 - e.location.y.0));
            app.wall_ref.focus();
            if app.space_held.get_untracked() {
                panning.replace(Some((0.0, 0.0)));
                return;
            }
            panning.replace(None);
            let add = e.modifiers.shift || e.modifiers.cmd;
            marquee_add.replace(add);
            if !add {
                app.selection.set(Vec::new());
            }
            marquee_from.replace((e.location.x.0, e.location.y.0));
        })
        .on_responder_move(move |e: &ResponderEvent| {
            if let Some((lx, ly)) = panning.get() {
                let (dx, dy) = (e.gesture.delta.x.0, e.gesture.delta.y.0);
                app.pan(dx - lx, dy - ly);
                panning.replace(Some((dx, dy)));
                app.space_panned.replace(true);
                return;
            }
            let (x0, y0) = marquee_from.get();
            let (x1, y1) = (x0 + e.gesture.delta.x.0, y0 + e.gesture.delta.y.0);
            app.marquee.set(Some(Rect {
                x: x0.min(x1),
                y: y0.min(y1),
                w: (x1 - x0).abs(),
                h: (y1 - y0).abs(),
                rot: 0.0,
            }));
        })
        .on_responder_release(move |_: &ResponderEvent| {
            if panning.replace(None).is_none() {
                end_marquee(app, marquee_add.get());
            }
        })
        // The middle button pans wherever it is pressed.
        .on_mouse_move(move |e: &MouseEvent| {
            if e.pressed_button != Some(MouseButton::Middle) {
                middle.replace(None);
                return;
            }
            let at = (e.page_position.x.0, e.page_position.y.0);
            if let Some((x, y)) = middle.replace(Some(at)) {
                app.pan(at.0 - x, at.1 - y);
            }
        })
        .child(dot_grid(app))
        .on_responder_terminate(move |_: &ResponderEvent| app.marquee.set(None))
        .child(each(
            app.items,
            |p: &Placement| p.uid.clone(),
            move |p, _| item(app, p),
        ))
        .child(each(
            move || app.selected(),
            |p: &Placement| p.uid.clone(),
            move |p, _| selection_outline(app, p),
        ))
        .child(guides(app))
        .child(when(
            move || app.marquee.with(Option::is_some),
            move || {
                let r = move || app.marquee.get().unwrap_or_default();
                view()
                    .absolute()
                    .left(move || px(r().x))
                    .top(move || px(r().y))
                    .w(move || px(r().w))
                    .h(move || px(r().h))
                    .rounded(px(3.0))
                    .border_1()
                    .border_color(move || theme().primary)
                    .bg(move || theme().primary.opacity(0.12))
                    .pointer_events(PointerEvents::None)
            },
        ))
        .child(when(
            move || app.items.with(Vec::is_empty),
            move || empty_state(app),
        ))
}

/// Dots every 40 canvas units (fewer when zoomed far out), under the items.
fn dot_grid(app: App) -> impl IntoElement {
    let on = computed(move || app.store.with(|s| s.settings.grid));
    canvas(move || {
        let mut p = Painter::new();
        if !on.get() {
            return p;
        }
        let cam = app.cam.get();
        let (w, h) = app.view_size.get();
        let mut step = 40.0 * cam.zoom;
        while step < 16.0 {
            step *= 2.0;
        }
        let r = (1.0 + cam.zoom * 0.6).clamp(1.0, 1.8);
        let (x0, y0) = (cam.tx.rem_euclid(step), cam.ty.rem_euclid(step));
        p = p
            .fill_color(nsh_core::element::color(theme().foreground.opacity(0.14)))
            .begin_path();
        let mut y = y0;
        while y < h {
            let mut x = x0;
            while x < w {
                p = p.rect(Bounds::new(
                    point(px(x - r / 2.0), px(y - r / 2.0)),
                    size(px(r), px(r)),
                ));
                x += step;
            }
            y += step;
        }
        p.fill()
    })
    .absolute()
    .inset(px(0.0))
    .pointer_events(PointerEvents::None)
}

/// The snapping guides, over the items.
fn guides(app: App) -> impl IntoElement {
    canvas(move || {
        let guides = app.guides.get();
        let cam = app.cam.get();
        let mut p = Painter::new()
            .stroke_color(nsh_core::element::color(AdaptiveColor::rgb(
                0xff2d78, 0xff4f8f,
            )))
            .line_width(1.0)
            .begin_path();
        for g in guides {
            let (a, b) = if g.vertical {
                (cam.to_screen(g.at, g.from), cam.to_screen(g.at, g.to))
            } else {
                (cam.to_screen(g.from, g.at), cam.to_screen(g.to, g.at))
            };
            p = p.move_to(a.0, a.1).line_to(b.0, b.1);
        }
        p.stroke()
    })
    .absolute()
    .inset(px(0.0))
    .z_index(1_000_001)
    .pointer_events(PointerEvents::None)
}

/// Selects what the marquee covers.
fn end_marquee(app: App, add: bool) {
    let Some(m) = app.marquee.get_untracked() else {
        return;
    };
    app.marquee.set(None);
    if m.w < 3.0 && m.h < 3.0 {
        return;
    }
    let lib = app.library.get_untracked();
    let cam = app.cam.get_untracked();
    let (x0, y0) = cam.to_world(m.x, m.y);
    let world = Rect {
        x: x0,
        y: y0,
        w: m.w / cam.zoom,
        h: m.h / cam.zoom,
        rot: 0.0,
    };
    let hit: Vec<String> = app.items.with_untracked(|items| {
        items
            .iter()
            .filter(|p| p.rect(lib.get(&p.media_id)).bounds().intersects(&world))
            .map(|p| p.uid.clone())
            .collect()
    });
    app.selection.update(|s| {
        if !add {
            s.clear();
        }
        for u in hit {
            if !s.contains(&u) {
                s.push(u);
            }
        }
    });
}

/// What the wall says while it holds nothing.
fn empty_state(app: App) -> impl IntoElement {
    view()
        .absolute()
        .inset(px(0.0))
        .items_center()
        .justify_center()
        .gap(px(12.0))
        .pointer_events(PointerEvents::BoxNone)
        .child(ui::icon_sized(Icon::Wall, 40.0).text_color(move || theme().muted_foreground))
        .child(
            text(tr("This wall is empty"))
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(ui::caption(move || {
            if app.library.with(|l| l.list.is_empty()) {
                tr("Add a folder of photos and videos to start.").into()
            } else {
                SharedString::from(tr(
                    "Drag photos from the library, double-click them, or drop files here.",
                ))
            }
        }))
        .child(when(
            move || app.library.with(|l| l.list.is_empty()),
            move || {
                ui::primary_button("Add Folder…")
                    .mt(px(6.0))
                    .on_press(move || app.ask_for_folders())
            },
        ))
}

/// One item of the wall, in its frame.
fn item(app: App, p: ReadSignal<Placement>) -> impl IntoElement {
    let uid = p.with_untracked(|p| p.uid.clone());
    let media = computed(move || p.with(|p| app.media(&p.media_id)));
    let rect = computed(move || p.with(|p| media.with(|m| screen_rect(app, p, m.as_ref()))));
    let frame = computed(move || p.with(|p| p.frame));
    let width = move || rect.get().w;
    let pad = move || {
        if frame.get() == Frame::Polaroid {
            width() * POLAROID_PAD
        } else {
            0.0
        }
    };
    let radius = move || match frame.get() {
        Frame::Rounded => width() * 0.06,
        Frame::Circle => width() / 2.0,
        Frame::Polaroid => 2.0,
        _ => 1.5,
    };
    let inner_radius = move || match frame.get() {
        Frame::Polaroid => 1.0,
        _ => radius(),
    };
    // Pointer gestures: where the dragged items started, by uid.
    let starts = stored(HashMap::<String, (f32, f32)>::new());
    let moved = stored(false);
    let panning = stored(None::<(f32, f32)>);
    let last_click = stored(0.0_f64);
    let hovered = {
        let uid = uid.clone();
        computed(move || app.hover.with(|h| h.as_deref() == Some(uid.as_str())))
    };
    let names = computed(move || app.store.with(|s| s.settings.names));
    let show_name = move || match names.get() {
        NameMode::Off => false,
        NameMode::Hover => hovered.get(),
        NameMode::Always => true,
    };
    let (uid_enter, uid_grant, uid_release, uid_menu) =
        (uid.clone(), uid.clone(), uid.clone(), uid.clone());
    view()
        .absolute()
        .left(move || px(rect.get().x))
        .top(move || px(rect.get().y))
        .w(move || px(rect.get().w))
        .h(move || px(rect.get().h))
        .rotate(move || deg(rect.get().rot))
        .z_index(move || p.with(|p| p.z))
        .rounded(move || px(radius()))
        .bg(move || {
            if frame.get() == Frame::Polaroid {
                paper()
            } else {
                theme().muted
            }
        })
        .pt(move || px(pad()))
        .px(move || px(pad()))
        .pb(move || {
            px(if frame.get() == Frame::Polaroid {
                width() * POLAROID_BOTTOM
            } else {
                0.0
            })
        })
        .shadow_sm()
        .style_when(move || frame.get() == Frame::Polaroid, |s| s.shadow_md())
        .style_when(move || frame.get() == Frame::Float, |s| s.shadow_2xl())
        // Glides only after a discrete edit; a drag moves it at once.
        .transition()
        .duration(move || {
            if app.animating.get() {
                motion::SLOW
            } else {
                0.0
            }
        })
        .ease_out()
        .on_mouse_enter(move |_: &MouseEvent| app.hover.set(Some(uid_enter.clone())))
        .on_mouse_leave(move |_: &MouseEvent| app.hover.set(None))
        .on_context_menu(move |_: &ContextMenuEvent| {
            if !app.is_selected(&uid_menu) {
                app.selection.set(vec![uid_menu.clone()]);
            }
            let _ = popup_menu(item_menu(app));
        })
        .claim_touches(TouchClaim::on_start())
        .on_responder_grant(move |e: &ResponderEvent| {
            app.wall_ref.focus();
            if app.space_held.get_untracked() {
                panning.replace(Some((0.0, 0.0)));
                return;
            }
            panning.replace(None);
            let uid = uid_grant.clone();
            if e.modifiers.shift || e.modifiers.cmd {
                app.selection.update(|s| {
                    if let Some(at) = s.iter().position(|u| *u == uid) {
                        s.remove(at);
                    } else {
                        s.push(uid.clone());
                    }
                });
            } else if !app.is_selected(&uid) {
                app.selection.set(vec![uid.clone()]);
            }
            let sel = app.selection.get_untracked();
            starts.replace(app.items.with_untracked(|items| {
                items
                    .iter()
                    .filter(|p| sel.contains(&p.uid) && !p.locked)
                    .map(|p| (p.uid.clone(), (p.x, p.y)))
                    .collect()
            }));
            moved.replace(false);
        })
        .on_responder_move(move |e: &ResponderEvent| {
            if let Some((lx, ly)) = panning.get() {
                let (dx, dy) = (e.gesture.delta.x.0, e.gesture.delta.y.0);
                app.pan(dx - lx, dy - ly);
                panning.replace(Some((dx, dy)));
                app.space_panned.replace(true);
                return;
            }
            let zoom = app.cam.get_untracked().zoom;
            let (dx, dy) = (e.gesture.delta.x.0 / zoom, e.gesture.delta.y.0 / zoom);
            if !moved.get() {
                if e.gesture.delta.x.0.abs() + e.gesture.delta.y.0.abs() < 3.0 {
                    return;
                }
                moved.replace(true);
                app.stop_animating();
                app.checkpoint();
            }
            let starts = starts.get();
            // ⌘ held moves freely.
            let (dx, dy) = app.snap_drag(&starts, dx, dy, e.modifiers.cmd);
            app.edit(|items| {
                for p in items.iter_mut() {
                    if let Some((x, y)) = starts.get(&p.uid) {
                        p.x = x + dx;
                        p.y = y + dy;
                    }
                }
            });
        })
        .on_responder_release(move |e: &ResponderEvent| {
            app.guides.set(Vec::new());
            if panning.replace(None).is_some() || moved.get() {
                return;
            }
            let previous = last_click.replace(e.timestamp);
            if e.timestamp - previous < DOUBLE_CLICK_MS {
                last_click.replace(0.0);
                app.selection.set(vec![uid_release.clone()]);
                app.view_wall(false);
            } else if !(e.modifiers.shift || e.modifiers.cmd) {
                app.selection.set(vec![uid_release.clone()]);
            }
        })
        .child(
            view()
                .flex_1()
                .overflow_hidden()
                .rounded(move || px(inner_radius()))
                .scale_x(move || if p.with(|p| p.flip) { -1.0_f32 } else { 1.0 })
                .child(picture(app, p, media))
                .child(when(
                    move || {
                        media.with(|m| m.as_ref().is_some_and(|m| m.kind.moves()))
                            && frame.get() != Frame::Circle
                    },
                    move || play_mark(app, p),
                )),
        )
        .child(when(
            move || show_name() && media.with(Option::is_some),
            move || name_label(media, frame, width),
        ))
        .child(when(
            move || p.with(|p| p.locked) && hovered.get(),
            || {
                view()
                    .absolute()
                    .top(px(6.0))
                    .right(px(6.0))
                    .p(px(4.0))
                    .rounded_full()
                    .bg(move || theme().background.opacity(0.7))
                    .child(ui::icon_sized(Icon::Lock, 12.0))
            },
        ))
}

/// The picture of an item: the image, or the video (playing or its poster).
fn picture(app: App, p: ReadSignal<Placement>, media: Memo<Option<Media>>) -> impl IntoElement {
    let plays = computed(move || {
        media.with(|m| m.as_ref().is_some_and(|m| m.kind == Kind::Video))
            && p.with(|p| app.plays(p))
    });
    // Small on screen, the thumbnail; large, the file itself. GIFs keep
    // the file, which moves.
    let small = computed(move || p.with(|p| p.w) * app.cam.get().zoom < 360.0);
    let poster = move || {
        media
            .with(|m| {
                m.as_ref().and_then(|m| {
                    if small.get() && m.kind != Kind::Animated {
                        app.thumb_url(m)
                    } else {
                        app.picture_url(m)
                    }
                })
            })
            .unwrap_or_default()
    };
    // Built again once the media is known (walls load before the library
    // scan ends) and when it starts or stops playing.
    let known = computed(move || media.with(|m| m.as_ref().map(|m| m.kind)));
    view().flex_1().child(dynamic(move || {
        let playing = plays.get();
        let _ = known.get();
        let m = untracked(|| media.get());
        let Some(m) = m else {
            return view().flex_1().into_element();
        };
        if playing {
            let uid = p.with_untracked(|p| p.uid.clone());
            let audible = computed(move || {
                app.is_selected(&uid) && app.hover.with(|h| h.as_deref() == Some(uid.as_str()))
            });
            video(m.url())
                .poster(poster())
                .paused(false)
                .repeat(true)
                .muted(move || !audible.get())
                .object_fit(ResizeMode::Cover)
                .flex_1()
                .pointer_events(PointerEvents::None)
                .into_element()
        } else {
            when(
                move || !poster().is_empty(),
                move || {
                    image(poster)
                        .object_fit(ResizeMode::Cover)
                        .flex_1()
                        .pointer_events(PointerEvents::None)
                },
            )
            .into_element()
        }
    }))
}

/// The play / pause button on a video or GIF, shown while hovered.
fn play_mark(app: App, p: ReadSignal<Placement>) -> impl IntoElement {
    let uid = p.with_untracked(|p| p.uid.clone());
    let playing = computed(move || p.with(|p| app.plays(p)));
    view()
        .absolute()
        .top(px(8.0))
        .left(px(8.0))
        .size(px(26.0))
        .rounded_full()
        .items_center()
        .justify_center()
        .backdrop_blur(px(12.0))
        .glass_effect(nsh_core::GlassEffect::Clear)
        .text_color(move || theme().foreground)
        .opacity(move || if playing.get() { 0.0_f32 } else { 0.9 })
        .group_hover(|s| s.opacity(1.0))
        .transition_opacity()
        .duration(motion::INSTANT)
        .role(AccessibilityRole::Button)
        .label(move || tr(if playing.get() { "Pause" } else { "Play" }))
        .on_press(move || {
            let uid = uid.clone();
            app.toggled.update(|t| {
                if !t.remove(&uid) {
                    t.insert(uid);
                }
            });
        })
        .child(ui::icon_dyn(
            move || {
                if playing.get() {
                    Icon::Pause
                } else {
                    Icon::Play
                }
            },
            12.0,
        ))
}

/// The item's name: in a polaroid's strip, else over the bottom of the picture.
fn name_label(
    media: Memo<Option<Media>>,
    frame: Memo<Frame>,
    width: impl Fn() -> f32 + Copy + 'static,
) -> impl IntoElement {
    let polaroid = move || frame.get() == Frame::Polaroid;
    text(move || media.with(|m| m.as_ref().map(|m| m.name.clone()).unwrap_or_default()))
        .absolute()
        .left(px(0.0))
        .right(px(0.0))
        .bottom(move || {
            px(if polaroid() {
                width() * POLAROID_BOTTOM * 0.3
            } else {
                0.0
            })
        })
        .px(px(8.0))
        .py(px(4.0))
        .number_of_lines(1)
        .text_center()
        .text_size(move || px((width() * 0.045).clamp(10.0, 16.0)))
        .text_color(move || {
            if polaroid() {
                AdaptiveColor::rgb(0x3a3a3a, 0x3a3a3a)
            } else {
                AdaptiveColor::rgb(0xffffff, 0xffffff)
            }
        })
        .bg(move || {
            if polaroid() {
                AdaptiveColor::rgb(0, 0).opacity(0.0)
            } else {
                AdaptiveColor::rgb(0, 0).opacity(0.45)
            }
        })
        .pointer_events(PointerEvents::None)
}

/// The outline of a selected item, with the handles when it is the only one.
fn selection_outline(app: App, p: ReadSignal<Placement>) -> impl IntoElement {
    let media = computed(move || p.with(|p| app.media(&p.media_id)));
    let rect = computed(move || p.with(|p| media.with(|m| screen_rect(app, p, m.as_ref()))));
    let single = computed(move || app.selection.with(|s| s.len() == 1) && p.with(|p| !p.locked));
    view()
        .absolute()
        .left(move || px(rect.get().x - 1.5))
        .top(move || px(rect.get().y - 1.5))
        .w(move || px(rect.get().w + 3.0))
        .h(move || px(rect.get().h + 3.0))
        .rotate(move || deg(rect.get().rot))
        .z_index(1_000_000)
        // Glides only after a discrete edit; a drag moves it at once.
        .transition()
        .duration(move || {
            if app.animating.get() {
                motion::SLOW
            } else {
                0.0
            }
        })
        .ease_out()
        .border(px(1.5))
        .border_color(move || theme().primary)
        .rounded(px(3.0))
        .pointer_events(PointerEvents::BoxNone)
        .child(when(single, move || {
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::BoxNone)
                .children(
                    [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
                        .map(|(sx, sy)| corner(app, p, media, sx, sy)),
                )
                .child(rotate_knob(app, p, media))
        }))
}

const HANDLE: f32 = 11.0;

/// A corner handle: drags resize the item, the opposite corner staying put.
fn corner(
    app: App,
    p: ReadSignal<Placement>,
    media: Memo<Option<Media>>,
    sx: f32,
    sy: f32,
) -> impl IntoElement {
    let start = stored(None::<Placement>);
    let half = -HANDLE / 2.0;
    view()
        .absolute()
        .size(px(HANDLE))
        .when(sx < 0.0, |v| v.left(px(half)))
        .when(sx > 0.0, |v| v.right(px(half)))
        .when(sy < 0.0, |v| v.top(px(half)))
        .when(sy > 0.0, |v| v.bottom(px(half)))
        .rounded_full()
        .bg(AdaptiveColor::rgb(0xffffff, 0xffffff))
        .border(px(1.5))
        .border_color(move || theme().primary)
        .shadow_sm()
        .hit_slop(EdgeInsets::all(px(6.0)))
        .cursor(if sx * sy > 0.0 {
            nsh_core::Cursor::NwseResize
        } else {
            nsh_core::Cursor::NeswResize
        })
        .claim_touches(TouchClaim::on_start())
        .on_responder_grant(move |_: &ResponderEvent| {
            app.stop_animating();
            app.checkpoint();
            start.replace(Some(p.get_untracked()));
        })
        .on_responder_move(move |e: &ResponderEvent| {
            let Some(s) = start.get() else { return };
            let m = media.get_untracked();
            let zoom = app.cam.get_untracked().zoom;
            let (w, h) = (s.w, s.height(m.as_ref()));
            let (cx, cy) = (s.x + w / 2.0, s.y + h / 2.0);
            let (sn, cs) = s.rot.to_radians().sin_cos();
            let turn = |x: f32, y: f32| (x * cs - y * sn, x * sn + y * cs);
            // The fixed corner, and the dragged one where the pointer took it.
            let (ox, oy) = turn(-sx * w / 2.0, -sy * h / 2.0);
            let (ox, oy) = (cx + ox, cy + oy);
            let (dx, dy) = turn(sx * w / 2.0, sy * h / 2.0);
            let (px_, py_) = (
                cx + dx + e.gesture.delta.x.0 / zoom,
                cy + dy + e.gesture.delta.y.0 / zoom,
            );
            // How far along the diagonal, in the item's own frame.
            let (lx, ly) = (
                (px_ - ox) * cs + (py_ - oy) * sn,
                -(px_ - ox) * sn + (py_ - oy) * cs,
            );
            let (ddx, ddy) = (sx * w, sy * h);
            let t = ((lx * ddx + ly * ddy) / (ddx * ddx + ddy * ddy)).max(24.0 / zoom / w);
            let (nw, nh) = (w * t, h * t);
            let (hx, hy) = turn(sx * nw / 2.0, sy * nh / 2.0);
            let (ncx, ncy) = (ox + hx, oy + hy);
            let uid = s.uid.clone();
            app.edit(|items| {
                if let Some(q) = items.iter_mut().find(|q| q.uid == uid) {
                    q.w = nw;
                    q.x = ncx - nw / 2.0;
                    q.y = ncy - nh / 2.0;
                }
            });
        })
        .on_responder_release(move |_: &ResponderEvent| {
            start.replace(None);
        })
}

/// The knob above an item: drags turn it (Shift snaps to 15°).
fn rotate_knob(app: App, p: ReadSignal<Placement>, media: Memo<Option<Media>>) -> impl IntoElement {
    let start = stored(None::<(f32, f32, f32, f32)>); // center x, y on screen, start angle, start rot
    view()
        .absolute()
        .top(px(-30.0))
        .left(px(0.0))
        .right(px(0.0))
        .h(px(30.0))
        .items_center()
        .pointer_events(PointerEvents::BoxNone)
        .child(
            view()
                .size(px(14.0))
                .rounded_full()
                .bg(move || theme().primary)
                .border(px(2.0))
                .border_color(AdaptiveColor::rgb(0xffffff, 0xffffff))
                .shadow_sm()
                .hit_slop(EdgeInsets::all(px(6.0)))
                .cursor(nsh_core::Cursor::Crosshair)
                .label(tr("Rotate"))
                .claim_touches(TouchClaim::on_start())
                .on_responder_grant(move |e: &ResponderEvent| {
                    app.stop_animating();
                    app.checkpoint();
                    let s = p.get_untracked();
                    let m = media.get_untracked();
                    let cam = app.cam.get_untracked();
                    let (ox, oy) = app.origin.get_untracked();
                    let h = s.height(m.as_ref());
                    let (cx, cy) = cam.to_screen(s.x + s.w / 2.0, s.y + h / 2.0);
                    let (cx, cy) = (cx + ox, cy + oy);
                    let a = (e.page.y.0 - cy).atan2(e.page.x.0 - cx).to_degrees();
                    start.replace(Some((cx, cy, a, s.rot)));
                })
                .on_responder_move(move |e: &ResponderEvent| {
                    let Some((cx, cy, a0, r0)) = start.get() else {
                        return;
                    };
                    let a = (e.page.y.0 - cy).atan2(e.page.x.0 - cx).to_degrees();
                    let mut rot = r0 + a - a0;
                    if e.modifiers.shift {
                        rot = (rot / 15.0).round() * 15.0;
                    }
                    let rot = (rot + 180.0).rem_euclid(360.0) - 180.0;
                    let uid = p.with_untracked(|p| p.uid.clone());
                    app.edit(|items| {
                        if let Some(q) = items.iter_mut().find(|q| q.uid == uid) {
                            q.rot = rot;
                        }
                    });
                })
                .on_responder_release(move |_: &ResponderEvent| {
                    start.replace(None);
                }),
        )
        .child(
            view()
                .w(px(1.5))
                .flex_1()
                .bg(move || theme().primary)
                .pointer_events(PointerEvents::None),
        )
}

/// The commands on the selected items, as the system's context menu.
pub fn item_menu(app: App) -> Vec<MenuItem> {
    let sel = app.selected();
    let locked = !sel.is_empty() && sel.iter().all(|p| p.locked);
    let one = sel.len() == 1;
    let frame = sel.first().map(|p| p.frame);
    let moves = sel
        .iter()
        .any(|p| app.media(&p.media_id).is_some_and(|m| m.kind.moves()));
    let media_id = sel.first().map(|p| p.media_id.clone());
    let favorite = media_id.as_deref().is_some_and(|id| app.is_favorite(id));
    let mut items = vec![
        MenuItem::new(tr("Open in Viewer"))
            .symbol("arrow.up.left.and.arrow.down.right")
            .on_select(move || app.view_wall(false)),
        MenuItem::separator(),
        MenuItem::new(tr("Bring to Front"))
            .symbol("square.3.layers.3d.top.filled")
            .on_select(move || app.restack(true, true)),
        MenuItem::new(tr("Bring Forward")).on_select(move || app.restack(true, false)),
        MenuItem::new(tr("Send Backward")).on_select(move || app.restack(false, false)),
        MenuItem::new(tr("Send to Back"))
            .symbol("square.3.layers.3d.bottom.filled")
            .on_select(move || app.restack(false, true)),
        MenuItem::separator(),
        MenuItem::new(tr("Rotate Right"))
            .symbol("rotate.right")
            .on_select(move || app.rotate_by(15.0)),
        MenuItem::new(tr("Rotate Left"))
            .symbol("rotate.left")
            .on_select(move || app.rotate_by(-15.0)),
        MenuItem::new(tr("Flip"))
            .symbol("arrow.left.and.right.righttriangle.left.righttriangle.right")
            .on_select(move || app.flip()),
        MenuItem::submenu(tr("Frame"), frame_items(app, frame)),
    ];
    if moves {
        items.push(
            MenuItem::new(tr("Play / Pause"))
                .symbol("playpause")
                .on_select(move || app.toggle_play()),
        );
    }
    items.extend([
        MenuItem::separator(),
        MenuItem::new(tr(if locked { "Unlock" } else { "Lock" }))
            .symbol(if locked { "lock.open" } else { "lock" })
            .on_select(move || app.toggle_lock()),
        MenuItem::new(tr("Duplicate"))
            .symbol("plus.square.on.square")
            .on_select(move || app.duplicate()),
    ]);
    if one && let Some(id) = media_id.clone() {
        items.push(
            MenuItem::new(if favorite {
                tr("Remove from Favorites")
            } else {
                tr("Add to Favorites")
            })
            .symbol(if favorite { "heart.slash" } else { "heart" })
            .on_select(move || app.toggle_favorite(&id)),
        );
        if let Some(m) = app.media(media_id.as_deref().unwrap_or_default()) {
            items.push(
                MenuItem::new(tr("Show in Finder"))
                    .symbol("folder")
                    .on_select(move || {
                        let _ = reveal_path(std::path::PathBuf::from(&m.path));
                    }),
            );
        }
    }
    items.extend([
        MenuItem::separator(),
        MenuItem::new(tr("Remove from Wall"))
            .symbol("trash")
            .on_select(move || app.remove_selected()),
    ]);
    items
}

/// The frames, the current one checked.
pub fn frame_items(app: App, current: Option<Frame>) -> Vec<MenuItem> {
    Frame::ALL
        .iter()
        .enumerate()
        .map(|(i, &f)| {
            MenuItem::new(f.name())
                .checked(current == Some(f))
                .shortcut(&format!("alt+{}", i + 1))
                .on_select(move || app.set_frame(f))
        })
        .collect()
}

/// The bar over the selected items.
pub fn selection_bar(app: App) -> impl IntoElement {
    let count = computed(move || app.selection.with(Vec::len));
    let first = computed(move || app.selected().into_iter().next());
    let title = move || {
        let n = count.get();
        if n == 1 {
            first.with(|p| {
                p.as_ref()
                    .and_then(|p| app.media(&p.media_id))
                    .map(|m| m.name.into())
                    .unwrap_or_default()
            })
        } else {
            SharedString::from(crate::i18n::items(n))
        }
    };
    let locked = computed(move || {
        let sel = app.selected();
        !sel.is_empty() && sel.iter().all(|p| p.locked)
    });
    let moves = computed(move || {
        app.selected()
            .iter()
            .any(|p| app.media(&p.media_id).is_some_and(|m| m.kind.moves()))
    });
    ui::glass_bar()
        .child(
            text(title)
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .px(px(8.0))
                .max_w(px(180.0))
                .number_of_lines(1),
        )
        .child(ui::bar_separator())
        .child(
            ui::icon_button(Icon::Front, "Bring to Front", Some("mod+]"))
                .on_press(move || app.restack(true, true)),
        )
        .child(
            ui::icon_button(Icon::Back, "Send to Back", Some("mod+["))
                .on_press(move || app.restack(false, true)),
        )
        .child(ui::bar_separator())
        .child(
            ui::icon_button(Icon::Rotate, "Rotate 15°", Some("r"))
                .on_press(move || app.rotate_by(15.0)),
        )
        .child(ui::icon_button(Icon::Flip, "Flip", Some("h")).on_press(move || app.flip()))
        .child(
            ui::icon_button(Icon::Frame, "Frame", None).on_press(move || {
                let current = app.selected().first().map(|p| p.frame);
                let _ = popup_menu(frame_items(app, current));
            }),
        )
        .child(when(moves, move || {
            ui::icon_button(Icon::Play, "Play or Pause", Some("k"))
                .on_press(move || app.toggle_play())
        }))
        .child(ui::bar_separator())
        .child(
            ui::icon_button(Icon::Lock, "Lock", Some("mod+l"))
                .selected(locked)
                .on_press(move || app.toggle_lock()),
        )
        .child(
            ui::icon_button(Icon::Duplicate, "Duplicate", Some("mod+d"))
                .on_press(move || app.duplicate()),
        )
        .child(
            ui::icon_button(Icon::Expand, "Open in Viewer", Some("enter"))
                .on_press(move || app.view_wall(false)),
        )
        .child(
            ui::icon_button(Icon::Trash, "Remove from Wall", Some("backspace"))
                .on_press(move || app.remove_selected()),
        )
}

/// The bar at the bottom: history, arranging, zoom.
pub fn tool_bar(app: App) -> impl IntoElement {
    let zoom = computed(move || (app.cam.get().zoom * 100.0).round() as i32);
    ui::glass_bar()
        .child(
            ui::icon_button(Icon::Undo, "Undo", Some("mod+z"))
                .disabled(move || !app.can_undo())
                .on_press(move || app.undo()),
        )
        .child(
            ui::icon_button(Icon::Redo, "Redo", Some("shift+mod+z"))
                .disabled(move || !app.can_redo())
                .on_press(move || app.redo()),
        )
        .child(ui::bar_separator())
        .child(arrange_popover(app))
        .child(ui::bar_separator())
        .child(
            ui::icon_button(Icon::ZoomOut, "Zoom Out", Some("-"))
                .on_press(move || app.zoom_by(0.8)),
        )
        .child(
            ui::label_button(None, move || SharedString::from(format!("{}%", zoom.get())))
                .w(px(58.0))
                .justify_center()
                .accessibility_label(tr("Actual Size"))
                .on_press(move || app.zoom_to(1.0)),
        )
        .child(
            ui::icon_button(Icon::ZoomIn, "Zoom In", Some("=")).on_press(move || app.zoom_by(1.25)),
        )
        .child(
            ui::icon_button(Icon::Fit, "Fit All", Some("shift+1")).on_press(move || app.fit(false)),
        )
        .child(ui::bar_separator())
        .child(
            ui::icon_button(Icon::FolderPlus, "Add Folder…", Some("mod+o"))
                .on_press(move || app.ask_for_folders()),
        )
}

/// The Arrange panel: layouts, tidying and aligning, in a glass popover.
fn arrange_popover(app: App) -> impl IntoElement {
    let scope = move || {
        let n = app.selection.with(Vec::len);
        if n == 0 {
            trf("All {n} items", &[("n", &app.items.with(Vec::len))])
        } else {
            trf("{n} selected", &[("n", &n)])
        }
    };
    let tool = move |t: Tool| {
        nsh_base::button()
            .w(px(84.0))
            .h(px(30.0))
            .rounded(px(ui::radius::CONTROL))
            .items_center()
            .justify_center()
            .transition()
            .duration(motion::INSTANT)
            .hover(|s| s.bg(move || theme().foreground.opacity(0.08)))
            .active(|s| s.scale(0.95))
            .focus_visible(|s| s.outline(px(2.0)).outline_color(move || theme().ring))
            .on_press(move || app.arrange(t))
            .child(text(t.name()).text_xs())
    };
    let group = move |title: &'static str, tools: &'static [Tool]| {
        view()
            .gap(px(4.0))
            .child(ui::caption(tr(title)).font_weight(FontWeight::SEMIBOLD))
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(2.0))
                    .children(tools.iter().map(move |&t| tool(t))),
            )
    };
    popover()
        .offset(px(10.0))
        .trigger(ui::label_button(Some(Icon::Wand), tr("Arrange")).accessibility_label(tr("Arrange")))
        .child(
            ui::glass_panel()
                .w(px(372.0))
                .p(px(14.0))
                .gap(px(12.0))
                .child(
                    view()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .child(text(tr("Arrange")).font_weight(FontWeight::SEMIBOLD))
                        .child(ui::caption(move || SharedString::from(scope()))),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(ui::caption(tr("Order by")))
                        .child(
                            ui::label_button(Some(Icon::Sort), move || SharedString::from(app.arrange_order.get().name())).on_press(
                                move || {
                                    let current = app.arrange_order.get_untracked();
                                    let _ = popup_menu(
                                        Order::ALL
                                            .iter()
                                            .map(|&o| MenuItem::new(o.name()).checked(o == current).on_select(move || app.arrange_order.set(o)))
                                            .collect(),
                                    );
                                },
                            ),
                        ),
                )
                .child(group("Layout", &Tool::LAYOUTS))
                .child(group("Tidy", &Tool::TIDY))
                .child(when(move || app.selection.with(|s| s.len() >= 2), move || group("Align", &Tool::ALIGN)))
                .child(ui::caption(tr("Tools work on the selection, or on the whole wall when nothing is selected. ⌘Z undoes."))),
        )
}

/// The time a video lasts, for badges.
pub fn duration_of(m: &Media) -> Option<String> {
    (m.kind == Kind::Video && m.duration > 0.0).then(|| duration_label(m.duration))
}
