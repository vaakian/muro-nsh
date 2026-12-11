//! The full-screen viewer: one picture or video at a time over a dark
//! backdrop, with glass controls, the system's video controls and a
//! slideshow.

use std::time::Duration;

use nsh_base::theme;
use nsh_core::{animation::MotionPreset, prelude::*};

use crate::{
    model::{Kind, Media},
    state::{App, app},
    ui::{self, Icon},
};

fn current(app: App) -> Option<Media> {
    app.viewer
        .with(|v| v.as_ref().and_then(|v| v.ids.get(v.index).cloned()))
        .and_then(|id| app.media(&id))
}

pub fn viewer() -> impl IntoElement {
    let app = app();
    let media = computed(move || current(app));
    let position = move || {
        app.viewer.with(|v| {
            v.as_ref()
                .map(|v| format!("{} of {}", v.index + 1, v.ids.len()))
                .unwrap_or_default()
        })
    };
    let slideshow = computed(move || app.viewer.with(|v| v.as_ref().is_some_and(|v| v.slideshow)));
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
            .on_press(move || app.viewer_step(by))
    };
    view()
        .absolute()
        .inset(px(0.0))
        .z_index(100)
        .bg(AdaptiveColor::rgb(0x000000, 0x000000).opacity(0.94))
        .bind_motion(&motion().entering(MotionPreset::ZoomIn))
        .child(view().absolute().inset(px(0.0)).child(dynamic(move || {
            let Some(m) = media.get() else {
                return view().into_element();
            };
            untracked(|| stage(app, m)).into_element()
        })))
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
                            ui::icon_button(Icon::Expand, "Show in Finder", None).on_press(
                                move || {
                                    if let Some(m) = media.get_untracked() {
                                        let _ = reveal_path(std::path::PathBuf::from(&m.path));
                                    }
                                },
                            ),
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
                .child(side(Icon::ChevronLeft, "Previous", -1)),
        )
        .child(
            view()
                .absolute()
                .right(px(16.0))
                .top(px(0.0))
                .bottom(px(0.0))
                .justify_center()
                .child(side(Icon::ChevronRight, "Next", 1)),
        )
}

/// The picture or video, fitted inside the window.
fn stage(app: App, m: Media) -> View {
    let body = if m.kind == Kind::Video {
        let slideshow = app
            .viewer
            .with_untracked(|v| v.as_ref().is_some_and(|v| v.slideshow));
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
            .flex_1()
            .into_element()
    } else {
        image(m.url())
            .object_fit(ResizeMode::Contain)
            .flex_1()
            .into_element()
    };
    view()
        .flex_1()
        .pt(px(76.0))
        .pb(px(24.0))
        .px(px(80.0))
        .bind_motion(&motion().entering(MotionPreset::FadeIn))
        .key(m.id.clone())
        .text_color(move || theme().foreground)
        .child(body)
}
