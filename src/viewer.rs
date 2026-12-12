//! The full-screen viewer: one picture or video at a time over a dark
//! backdrop, with glass controls, the system's video controls, zoom and
//! pan, a filmstrip and a slideshow with Ken Burns motion.

use std::time::Duration;

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::{
    arrange::Rng,
    i18n::{tr, trf},
    model::{Kind, Media},
    state::{App, app},
    ui::{self, Icon},
};

fn current(app: App) -> Option<Media> {
    app.viewer
        .with(|v| v.as_ref().and_then(|v| v.ids.get(v.index).cloned()))
        .and_then(|id| app.media(&id))
}

/// How many neighbours on each side the filmstrip shows.
const STRIP_REACH: usize = 40;

pub fn viewer() -> impl IntoElement {
    let app = app();
    let media = computed(move || current(app));
    let position = move || {
        app.viewer.with(|v| {
            v.as_ref()
                .map(|v| trf("{i} of {n}", &[("i", &(v.index + 1)), ("n", &v.ids.len())]))
                .unwrap_or_default()
        })
    };
    let slideshow = computed(move || app.viewer.with(|v| v.as_ref().is_some_and(|v| v.slideshow)));
    // Whether the pictures around are HDR, before they show.
    effect(move || {
        app.viewer.with(|_| ());
        untracked(|| app.look_around_viewer());
    });
    // The slideshow steps on while it runs; a video plays to its end first.
    effect(move || {
        if !slideshow.get() || media.with(|m| m.as_ref().is_some_and(|m| m.kind == Kind::Video)) {
            return;
        }
        let secs = app.store.with_untracked(|s| s.settings.slideshow_secs);
        set_timeout(Duration::from_secs_f32(secs.max(1.0)), move || {
            app.viewer_step(1)
        });
    });
    let side = move |i: Icon, label: &'static str, by: isize| {
        ui::icon_button(i, label, Some(if by < 0 { "left" } else { "right" }))
            .size(px(44.0))
            .rounded_full()
            .backdrop_blur(px(20.0))
            .glass_effect(nsh_core::GlassEffect::Clear)
            // Tinted dark, so the white arrow reads over bright pictures.
            .bg(AdaptiveColor::rgb(0x000000, 0x000000).opacity(0.32))
            .text_color(AdaptiveColor::rgb(0xffffff, 0xffffff))
            .on_press(move || app.viewer_step(by))
    };
    // The controls step back while the slideshow runs.
    let chrome = move || if slideshow.get() { 0.0_f32 } else { 1.0 };
    let info = computed(move || app.viewer.with(|v| v.as_ref().is_some_and(|v| v.info)));
    view()
        .absolute()
        .inset(px(0.0))
        .z_index(100)
        .bg(AdaptiveColor::rgb(0x000000, 0x000000).opacity(0.96))
        .bind_motion(&motion().entering(ui::motion::appear(180.0)))
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .right(move || {
                    // The picture makes room for the info panel.
                    px(if info.get() && !slideshow.get() {
                        INFO_W
                    } else {
                        0.0
                    })
                })
                .child(dynamic(move || {
                    let Some(m) = media.get() else {
                        return view().into_element();
                    };
                    let show = untracked(|| slideshow.get());
                    untracked(|| stage(app, m, show)).into_element()
                })),
        )
        .child(
            view()
                .absolute()
                .top(px(10.0))
                .left(px(0.0))
                .right(px(0.0))
                .items_center()
                .window_drag(true)
                .h(px(56.0))
                .justify_center()
                .opacity(move || chrome().max(0.0))
                .transition_opacity()
                .duration(ui::motion::BASE)
                .child(
                    ui::glass_bar()
                        .child(
                            ui::icon_button(Icon::Close, "Close", Some("escape"))
                                .on_press(move || app.close_viewer()),
                        )
                        .child(
                            view()
                                .px(px(8.0))
                                .max_w(px(320.0))
                                .child(
                                    text(move || {
                                        media.with(|m| {
                                            m.as_ref().map(|m| m.name.clone()).unwrap_or_default()
                                        })
                                    })
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .number_of_lines(1),
                                )
                                .child(ui::caption(move || SharedString::from(position()))),
                        )
                        // Says the picture shows in high dynamic range.
                        .child(when(
                            move || media.with(|m| m.as_ref().is_some_and(|m| app.is_hdr(m))),
                            || ui::badge("HDR"),
                        ))
                        .child(ui::bar_separator())
                        .child(
                            ui::icon_button(Icon::ZoomOut, "Zoom Out", Some("-"))
                                .disabled(move || app.viewer_zoom.get() <= 1.0)
                                .on_press(move || app.viewer_zoom_by(0.8)),
                        )
                        .child(
                            ui::icon_button(Icon::ZoomIn, "Zoom In", Some("="))
                                .disabled(move || {
                                    media.with(|m| m.as_ref().is_none_or(|m| m.kind == Kind::Video))
                                })
                                .on_press(move || app.viewer_zoom_by(1.25)),
                        )
                        .child(ui::bar_separator())
                        .child(
                            ui::icon_button(Icon::Heart, "Favorite", Some("f"))
                                .selected(move || {
                                    media.with(|m| {
                                        m.as_ref().is_some_and(|m| app.is_favorite(&m.id))
                                    })
                                })
                                .on_press(move || {
                                    if let Some(m) = media.get_untracked() {
                                        app.toggle_favorite(&m.id);
                                    }
                                }),
                        )
                        .child(
                            ui::icon_button(Icon::Present, "Slideshow", Some("p"))
                                .selected(slideshow)
                                .on_press(move || {
                                    app.viewer.update(|v| {
                                        if let Some(v) = v {
                                            v.slideshow = !v.slideshow;
                                        }
                                    })
                                }),
                        )
                        .child(
                            ui::icon_button(Icon::Folder, "Show in Finder", None).on_press(
                                move || {
                                    if let Some(m) = media.get_untracked() {
                                        let _ = reveal_path(std::path::PathBuf::from(&m.path));
                                    }
                                },
                            ),
                        )
                        .child(
                            ui::icon_button(Icon::Info, "Info", Some("i"))
                                .selected(move || info.get())
                                .on_press(move || app.toggle_viewer_info()),
                        ),
                ),
        )
        .child(
            view()
                .absolute()
                .left(px(16.0))
                .top(px(0.0))
                .bottom(px(0.0))
                .justify_center()
                .opacity(move || chrome())
                .child(side(Icon::ChevronLeft, "Previous", -1)),
        )
        .child(
            view()
                .absolute()
                .right(move || {
                    px(16.0
                        + if info.get() && !slideshow.get() {
                            INFO_W
                        } else {
                            0.0
                        })
                })
                .top(px(0.0))
                .bottom(px(0.0))
                .justify_center()
                .opacity(move || chrome())
                .child(side(Icon::ChevronRight, "Next", 1)),
        )
        .child(filmstrip(app, chrome))
        .child(when(
            move || info.get() && !slideshow.get(),
            move || info_panel(app, media),
        ))
}

/// How wide the info panel is.
const INFO_W: f32 = 300.0;

/// What there is to know about the item shown, along the right side.
fn info_panel(app: App, media: Memo<Option<Media>>) -> impl IntoElement {
    let white = AdaptiveColor::rgb(0xffffff, 0xffffff);
    view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .right(px(0.0))
        .w(px(INFO_W))
        .bg(white.opacity(0.04))
        .border_l(px(1.0))
        .border_color(white.opacity(0.08))
        .text_color(white)
        .bind_motion(&motion().entering(ui::motion::fade(ui::motion::FAST)))
        .child(scroll().flex_1().child(dynamic(move || {
            let Some(m) = media.get() else {
                return view().into_element();
            };
            untracked(|| info_rows(app, m)).into_element()
        })))
}

fn info_rows(app: App, m: Media) -> impl IntoElement {
    let dim = AdaptiveColor::rgb(0xffffff, 0xffffff).opacity(0.5);
    let row = move |label: &str, value: String| {
        view()
            .gap(px(3.0))
            .child(
                text(tr(label).to_uppercase())
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(dim)
                    .letter_spacing(px(0.4)),
            )
            .child(text(value).text_sm().selectable(true))
    };
    let kind = match m.kind {
        Kind::Image => tr("Photo"),
        Kind::Video => tr("Video"),
        Kind::Animated => tr("Animated GIF"),
    };
    let ext = std::path::Path::new(&m.path)
        .extension()
        .map(|e| format!(" · .{}", e.to_string_lossy()))
        .unwrap_or_default();
    let mut rows: Vec<AnyElement> = vec![row("Kind", format!("{kind}{ext}")).into_element()];
    if m.w > 0 {
        let mp = f64::from(m.w) * f64::from(m.h) / 1e6;
        rows.push(row("Dimensions", format!("{} × {}  ({mp:.1} MP)", m.w, m.h)).into_element());
    }
    if m.duration > 0.0 {
        rows.push(row("Duration", clock(m.duration)).into_element());
    }
    if app.is_hdr(&m) {
        rows.push(row("Dynamic range", "HDR".to_owned()).into_element());
    }
    rows.push(row("Size", crate::settings::bytes_label(m.size)).into_element());
    rows.push(row("Modified", crate::i18n::date_label(m.mtime)).into_element());
    let folder = std::path::Path::new(&m.path)
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    rows.push(row("Folder", folder).into_element());
    let walls = app.walls_with(&m.id);
    if !walls.is_empty() {
        rows.push(row("On Walls", walls.join(", ")).into_element());
    }
    let (reveal, open, copy) = (m.path.clone(), m.path.clone(), m.path.clone());
    let copied = signal(false);
    view()
        .pt(px(76.0))
        .px(px(20.0))
        .pb(px(20.0))
        .gap(px(16.0))
        .child(
            text(m.name.clone())
                .text_size(px(16.0))
                .font_weight(FontWeight::SEMIBOLD)
                .selectable(true),
        )
        .children(rows)
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap(px(8.0))
                .mt(px(6.0))
                .child(ui::media_button(tr("Show in Finder")).on_press(move || {
                    let _ = reveal_path(std::path::PathBuf::from(&reveal));
                }))
                .child(ui::media_button(tr("Open")).on_press(move || {
                    let _ = open_path(std::path::PathBuf::from(&open));
                }))
                .child(
                    ui::media_button(move || {
                        SharedString::from(if copied.get() {
                            tr("Copied")
                        } else {
                            tr("Copy Path")
                        })
                    })
                    .on_press(move || {
                        let _ = set_clipboard_text(copy.clone());
                        copied.set(true);
                        set_timeout(Duration::from_millis(1500), move || copied.set(false));
                    }),
                ),
        )
}

/// Seconds as a clock: 1:05, 1:02:03.
fn clock(secs: f32) -> String {
    let s = secs.round() as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// The neighbours of the item shown, as thumbnails along the bottom.
fn filmstrip(app: App, chrome: impl Fn() -> f32 + Copy + 'static) -> impl IntoElement {
    let window = computed(move || {
        app.viewer.with(|v| {
            let Some(v) = v else { return Vec::new() };
            let from = v.index.saturating_sub(STRIP_REACH);
            let to = (v.index + STRIP_REACH + 1).min(v.ids.len());
            (from..to)
                .map(|i| (i, v.ids[i].clone()))
                .collect::<Vec<_>>()
        })
    });
    let index = computed(move || app.viewer.with(|v| v.as_ref().map_or(0, |v| v.index)));
    view()
        .absolute()
        .left(px(0.0))
        .right(px(0.0))
        .bottom(px(14.0))
        .items_center()
        .opacity(move || chrome())
        .transition_opacity()
        .duration(ui::motion::BASE)
        .pointer_events(move || {
            if chrome() > 0.0 {
                PointerEvents::BoxNone
            } else {
                PointerEvents::None
            }
        })
        .child(when(
            move || window.with(|w| w.len() > 1),
            move || {
                ui::glass_bar()
                    .max_w(px(900.0))
                    .child(scroll().horizontal().child(
                        view().flex_row().gap(px(4.0)).p(px(2.0)).child(each(
                            window,
                            |(i, id): &(usize, String)| format!("{i}:{id}"),
                            move |row, _| {
                                let (i, id) = row.get_untracked();
                                let m = app.media(&id);
                                let url = move || {
                                    m.as_ref()
                                        .and_then(|m| app.thumb_url(m))
                                        .unwrap_or_default()
                                };
                                let on = move || index.get() == i;
                                nsh_base::button()
                                    .w(px(44.0))
                                    .h(px(32.0))
                                    .rounded(px(6.0))
                                    .overflow_hidden()
                                    .bg(AdaptiveColor::rgb(0x333333, 0x333333))
                                    .border(px(2.0))
                                    .border_color(move || {
                                        if on() {
                                            AdaptiveColor::rgb(0xffffff, 0xffffff)
                                        } else {
                                            AdaptiveColor::rgb(0, 0).opacity(0.0)
                                        }
                                    })
                                    .opacity(move || if on() { 1.0_f32 } else { 0.6 })
                                    .transition()
                                    .duration(ui::motion::FAST)
                                    .hover(|s| s.opacity(1.0))
                                    .accessibility_label(trf("Show item {n}", &[("n", &(i + 1))]))
                                    .selected(on)
                                    .on_press(move || app.viewer_go(i))
                                    .child(
                                        image(url)
                                            .object_fit(ResizeMode::Cover)
                                            .absolute()
                                            .inset(px(0.0)),
                                    )
                            },
                        )),
                    ))
            },
        ))
}

/// The picture or video, fitted inside the window: a picture zooms and
/// pans, and in a slideshow drifts slowly (Ken Burns).
fn stage(app: App, m: Media, slideshow: bool) -> View {
    let frame = view()
        .flex_1()
        .pt(px(76.0))
        .pb(px(64.0))
        .px(px(80.0))
        .bind_motion(&motion().entering(ui::motion::fade(140.0)))
        .key(m.id.clone())
        .text_color(move || theme().foreground);
    if m.kind == Kind::Video {
        return frame.child(
            video(m.url())
                .poster(app.picture_url(&m).unwrap_or_default())
                .controls(true)
                .paused(false)
                .object_fit(ResizeMode::Contain)
                .on_end(move || {
                    if slideshow {
                        app.viewer_step(1);
                    }
                })
                .flex_1(),
        );
    }
    // Ken Burns: from where it starts to a little closer, over the
    // picture's time on screen.
    let secs = app.store.with_untracked(|s| s.settings.slideshow_secs);
    let mut rng = Rng::new(
        m.id.bytes()
            .fold(7u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64)),
    );
    let (dx, dy) = (rng.f32() * 40.0 - 20.0, rng.f32() * 30.0 - 15.0);
    let drift = signal(false);
    if slideshow && !reduce_motion() {
        set_timeout(Duration::from_millis(30), move || drift.set(true));
    }
    let kb_scale = move || if drift.get() { 1.12_f32 } else { 1.0 };
    let kb_x = move || if drift.get() { dx } else { 0.0 };
    let kb_y = move || if drift.get() { dy } else { 0.0 };
    // A drag pans the picture while it is zoomed; a double click zooms.
    let pan_from = stored((0.0_f32, 0.0_f32));
    let last_click = stored(0.0_f64);
    frame
        .overflow_hidden()
        .on_wheel(move |e: &WheelEvent| {
            let d = e.delta.points(px(16.0));
            if e.modifiers.cmd || e.modifiers.ctrl {
                app.viewer_zoom_by((1.0 - d.y.0 / 300.0).clamp(0.5, 2.0));
            } else if app.viewer_zoom.get_untracked() > 1.0 {
                app.viewer_pan.update(|p| *p = (p.0 - d.x.0, p.1 - d.y.0));
            }
        })
        .on_pinch(move |e: &PinchEvent| app.viewer_zoom_by((1.0 + e.delta.0).clamp(0.5, 2.0)))
        .claim_touches(TouchClaim::on_start())
        .on_responder_grant(move |_: &ResponderEvent| {
            pan_from.replace(app.viewer_pan.get_untracked());
        })
        .on_responder_move(move |e: &ResponderEvent| {
            if app.viewer_zoom.get_untracked() > 1.0 {
                let (x, y) = pan_from.get();
                app.viewer_pan
                    .set((x + e.gesture.delta.x.0, y + e.gesture.delta.y.0));
            }
        })
        .on_responder_release(move |e: &ResponderEvent| {
            if e.gesture.delta.x.0.abs() + e.gesture.delta.y.0.abs() > 3.0 {
                return;
            }
            let before = last_click.replace(e.timestamp);
            if e.timestamp - before < 350.0 {
                last_click.replace(0.0);
                if app.viewer_zoom.get_untracked() > 1.0 {
                    app.viewer_fit();
                } else {
                    app.viewer_zoom_by(2.5);
                }
            }
        })
        .child(
            view()
                .flex_1()
                .pointer_events(PointerEvents::None)
                // HDR photos in the system's image view, which shows them
                // brighter than white where the screen can; others in NSH's.
                .child({
                    let m = m.clone();
                    dynamic(move || {
                        if app.is_hdr(&m) {
                            native(crate::hdr::PHOTO)
                                .prop("path", serde_json::Value::from(m.path.clone()))
                                .flex_1()
                                .into_element()
                        } else {
                            image(m.url())
                                .object_fit(ResizeMode::Contain)
                                .flex_1()
                                .into_element()
                        }
                    })
                })
                .scale(move || app.viewer_zoom.get() * kb_scale())
                .translate_x(move || px(app.viewer_pan.get().0 + kb_x()))
                .translate_y(move || px(app.viewer_pan.get().1 + kb_y()))
                .transition_transform()
                .duration(move || {
                    if drift.get() {
                        secs * 1000.0 + 600.0
                    } else {
                        0.0
                    }
                })
                .ease_out(),
        )
}
