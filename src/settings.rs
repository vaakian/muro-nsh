//! The Settings sheet (⌘,), grouped as the system's settings are, and the
//! slim rail the sidebar folds to.

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::{
    i18n::{tr, trf},
    model::{Frame, Look, NameMode},
    state::{App, Source, app},
    ui::{self, Icon},
};

/// The sheet: shown while `app.prefs` is on.
pub fn settings_sheet() -> impl IntoElement {
    let app = app();
    let cache = signal(None::<u64>);
    // How much the thumbnails take, measured off the main thread.
    let measure = move || {
        if let Some(dir) = app.thumb_dir() {
            spawn(async move {
                let bytes = blocking(move || crate::thumbs::size_of(&dir)).await.ok();
                cache.set(bytes);
            });
        }
    };
    measure();
    let set = move |f: fn(&mut crate::model::Settings, bool)| {
        move |v: bool| app.store.update(|s| f(&mut s.settings, v))
    };
    nsh_base::dialog()
        .label(tr("Settings"))
        .on_cancel(move || app.prefs.set(false))
        .child(
            view()
                .absolute()
                .inset(px(0.0))
                .items_center()
                .justify_center()
                .bg(AdaptiveColor::rgb(0x000000, 0x000000).opacity(0.18))
                .child(
                    // A press on the backdrop closes the sheet.
                    view()
                        .absolute()
                        .inset(px(0.0))
                        .on_press(move || app.prefs.set(false)),
                )
                .child(
                    ui::glass_panel()
                        .w(px(540.0))
                        .max_h(px(620.0))
                        .shadow_2xl()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .px(px(18.0))
                                .pt(px(16.0))
                                .pb(px(8.0))
                                .child(text(tr("Settings")).text_lg().font_weight(FontWeight::BOLD))
                                .child(
                                    ui::icon_button(Icon::Close, "Close", Some("escape"))
                                        .on_press(move || app.prefs.set(false)),
                                ),
                        )
                        .child(
                            scroll().flex_shrink(1.0).min_h(px(0.0)).child(
                                view()
                                    .px(px(18.0))
                                    .pb(px(18.0))
                                    .gap(px(18.0))
                                    .child(ui::settings_group(
                                        "Appearance",
                                        vec![
                                            ui::setting_row(
                                                tr("Language"),
                                                ui::segmented(
                                                    crate::i18n::LangPref::ALL
                                                        .iter()
                                                        .map(|&l| (l, l.name()))
                                                        .collect(),
                                                    move || app.store.with(|s| s.settings.language),
                                                    move |l| {
                                                        app.store
                                                            .update(|s| s.settings.language = l)
                                                    },
                                                ),
                                            ),
                                            ui::setting_row(
                                                tr("Look"),
                                                ui::segmented(
                                                    Look::ALL
                                                        .iter()
                                                        .map(|&l| (l, l.name().to_owned()))
                                                        .collect(),
                                                    move || app.store.with(|s| s.settings.look),
                                                    move |l| {
                                                        app.store.update(|s| s.settings.look = l)
                                                    },
                                                ),
                                            ),
                                        ],
                                    ))
                                    .child(ui::settings_group(
                                        "Wall",
                                        vec![
                                            ui::setting_row(
                                                tr("Names"),
                                                ui::segmented(
                                                    NameMode::ALL
                                                        .iter()
                                                        .map(|&n| (n, n.name().to_owned()))
                                                        .collect(),
                                                    move || app.store.with(|s| s.settings.names),
                                                    move |n| app.set_names(n),
                                                ),
                                            ),
                                            ui::setting_row(
                                                tr("Frame of new items"),
                                                ui::segmented(
                                                    Frame::ALL
                                                        .iter()
                                                        .map(|&f| (f, f.name().to_owned()))
                                                        .collect(),
                                                    move || app.store.with(|s| s.settings.frame),
                                                    move |f| {
                                                        app.store.update(|s| s.settings.frame = f)
                                                    },
                                                ),
                                            ),
                                            ui::setting_row(
                                                tr("Snap to other items"),
                                                ui::toggle(
                                                    tr("Snap"),
                                                    move || app.store.with(|s| s.settings.snap),
                                                    set(|s, v| s.snap = v),
                                                ),
                                            ),
                                            ui::setting_row(
                                                tr("Dot grid"),
                                                ui::toggle(
                                                    tr("Dot grid"),
                                                    move || app.store.with(|s| s.settings.grid),
                                                    set(|s, v| s.grid = v),
                                                ),
                                            ),
                                            ui::setting_row(
                                                tr("Play videos on walls"),
                                                ui::toggle(
                                                    tr("Play videos on walls"),
                                                    move || {
                                                        app.store.with(|s| s.settings.wall_videos)
                                                    },
                                                    move |v| app.set_wall_videos(v),
                                                ),
                                            ),
                                        ],
                                    ))
                                    .child(ui::settings_group(
                                        "Slideshow",
                                        vec![ui::setting_row(
                                            move || {
                                                let n = app.store.with(|s| {
                                                    s.settings.slideshow_secs.round() as i32
                                                });
                                                SharedString::from(trf(
                                                    "Each picture for {n} s",
                                                    &[("n", &n)],
                                                ))
                                            },
                                            nsh_base::slider()
                                                .w(px(200.0))
                                                // The system's look: NSH's slider has none.
                                                .track_class("h-5 justify-center")
                                                .indicator_class("h-1 rounded-full bg-[#78788052]")
                                                .range_class("rounded-full bg-[#0a84ff]")
                                                .thumb_class(
                                                    "size-[18px] rounded-full bg-white shadow-md",
                                                )
                                                .min(2.0)
                                                .max(15.0)
                                                .step(1.0)
                                                .accessibility_label(tr("Seconds per picture"))
                                                .value(move || {
                                                    Some(nsh_base::SliderValue::Single(
                                                        app.store
                                                            .with(|s| s.settings.slideshow_secs)
                                                            as f64,
                                                    ))
                                                })
                                                .on_change(move |v: &nsh_base::SliderValue| {
                                                    if let nsh_base::SliderValue::Single(v) = *v {
                                                        app.store.update(|s| {
                                                            s.settings.slideshow_secs = v as f32
                                                        });
                                                    }
                                                }),
                                        )],
                                    ))
                                    .child(library_group(app))
                                    .child(ui::settings_group(
                                        "Cache",
                                        vec![ui::setting_row(
                                            move || {
                                                SharedString::from(match cache.get() {
                                                    Some(b) => trf(
                                                        "Thumbnails take {size}",
                                                        &[("size", &bytes_label(b))],
                                                    ),
                                                    None => tr("Thumbnails"),
                                                })
                                            },
                                            ui::label_button(None, tr("Clear")).on_press(
                                                move || {
                                                    app.clear_thumbs();
                                                    cache.set(Some(0));
                                                },
                                            ),
                                        )],
                                    )),
                            ),
                        ),
                ),
        )
}

/// The library's folders: each with Show in Finder and Remove.
fn library_group(app: App) -> impl IntoElement {
    let roots = computed(move || app.store.with(|s| s.roots.clone()));
    view()
        .gap(px(6.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(4.0))
                .child(
                    text(tr("Library folders"))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || theme().muted_foreground),
                )
                .child(
                    view()
                        .flex_row()
                        .gap(px(2.0))
                        .child(
                            ui::icon_button(Icon::Refresh, "Rescan Library", Some("mod+r"))
                                .disabled(move || app.scanning.get())
                                .on_press(move || app.rescan()),
                        )
                        .child(
                            ui::icon_button(Icon::Plus, "Add Folder…", Some("mod+o"))
                                .on_press(move || app.ask_for_folders()),
                        ),
                ),
        )
        .child(
            view()
                .rounded(px(12.0))
                .bg(move || theme().foreground.opacity(0.045))
                .border_1()
                .border_color(move || theme().foreground.opacity(0.06))
                .child(when(
                    move || roots.with(Vec::is_empty),
                    || view().p(px(12.0)).child(ui::caption(tr("No folders yet."))),
                ))
                .child(each(
                    roots,
                    |r: &String| r.clone(),
                    move |r, _| {
                        let root = r.get_untracked();
                        let name = std::path::Path::new(&root)
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| root.clone());
                        let (reveal, remove, count_root) =
                            (root.clone(), root.clone(), root.clone());
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .px(px(12.0))
                            .py(px(8.0))
                            .child(
                                ui::icon(Icon::Folder).text_color(move || theme().muted_foreground),
                            )
                            .child(
                                view()
                                    .flex_1()
                                    .child(text(name).text_sm().number_of_lines(1))
                                    .child(ui::caption(root).number_of_lines(1)),
                            )
                            .child(ui::caption(move || {
                                SharedString::from(
                                    app.count(&Source::Folder(count_root.clone())).to_string(),
                                )
                            }))
                            .child(
                                ui::icon_button(Icon::Folder, "Show in Finder", None).on_press(
                                    move || {
                                        let _ = reveal_path(std::path::PathBuf::from(&reveal));
                                    },
                                ),
                            )
                            .child(
                                ui::icon_button(Icon::Trash, "Remove from Library", None)
                                    .on_press(move || app.remove_root(&remove)),
                            )
                    },
                )),
        )
}

/// A size in bytes, as Finder shows it.
pub fn bytes_label(b: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if b < 1000 {
        return format!("{b} bytes");
    }
    let mut v = b as f64 / 1000.0;
    let mut unit = 0;
    while v >= 1000.0 && unit < UNITS.len() - 1 {
        v /= 1000.0;
        unit += 1;
    }
    if v < 10.0 {
        format!("{v:.1} {}", UNITS[unit])
    } else {
        format!("{v:.0} {}", UNITS[unit])
    }
}

/// The sidebar folded to a rail: the walls' covers and the library's icons.
pub fn rail() -> View {
    let app = app();
    let boards = computed(move || {
        app.store.with(|s| {
            s.boards
                .iter()
                .map(|b| {
                    (
                        b.id.clone(),
                        b.name.clone(),
                        b.items.first().map(|p| p.media_id.clone()),
                    )
                })
                .collect::<Vec<_>>()
        })
    });
    ui::glass_panel()
        .w(px(RAIL_W))
        .items_center()
        .child(view().h(px(44.0)).w_full().window_drag(true))
        .child(
            ui::icon_button(Icon::Sidebar, "Show Sidebar", Some("mod+\\"))
                .on_press(move || app.toggle_sidebar()),
        )
        .child(
            view()
                .h(px(1.0))
                .w(px(28.0))
                .my(px(8.0))
                .bg(move || theme().foreground.opacity(0.1)),
        )
        .child(
            scroll().flex_1().w_full().child(
                view()
                    .items_center()
                    .gap(px(8.0))
                    .pb(px(8.0))
                    .child(each(
                        boards,
                        |b: &(String, String, Option<String>)| b.0.clone(),
                        move |b, _| {
                            let id = b.with_untracked(|b| b.0.clone());
                            let (id_sel, id_press) = (id.clone(), id);
                            let cover = move || {
                                b.with(|b| b.2.clone())
                                    .and_then(|m| app.media(&m))
                                    .and_then(|m| app.thumb_url(&m))
                                    .unwrap_or_default()
                            };
                            let current = computed(move || app.store.with(|s| s.current == id_sel));
                            nsh_base::button()
                                .size(px(38.0))
                                .rounded(px(9.0))
                                .overflow_hidden()
                                .bg(move || theme().foreground.opacity(0.08))
                                .border(px(2.0))
                                .border_color(move || {
                                    if current.get() {
                                        theme().primary
                                    } else {
                                        theme().primary.opacity(0.0)
                                    }
                                })
                                .accessibility_label(b.with_untracked(|b| b.1.clone()))
                                .selected(current)
                                .transition()
                                .duration(ui::motion::FAST)
                                .active(|s| s.scale(0.94))
                                .on_press(move || app.select_board(&id_press))
                                .child(when(
                                    move || b.with(|b| b.2.is_none()),
                                    || {
                                        view()
                                            .flex_1()
                                            .items_center()
                                            .justify_center()
                                            .child(ui::icon(Icon::Wall))
                                    },
                                ))
                                .child(
                                    image(cover)
                                        .object_fit(ResizeMode::Cover)
                                        .absolute()
                                        .inset(px(0.0)),
                                )
                                .child(ui::tip(&b.with_untracked(|b| b.1.clone()), None))
                        },
                    ))
                    .child(
                        ui::icon_button(Icon::Plus, "New Wall", Some("mod+n"))
                            .on_press(move || app.new_board()),
                    )
                    .child(
                        view()
                            .h(px(1.0))
                            .w(px(28.0))
                            .my(px(4.0))
                            .bg(move || theme().foreground.opacity(0.1)),
                    )
                    .children(
                        [
                            (Source::All, Icon::All, "All Media"),
                            (Source::Photos, Icon::Photo, "Photos"),
                            (Source::Videos, Icon::Film, "Videos"),
                            (Source::Favorites, Icon::Heart, "Favorites"),
                        ]
                        .map(|(source, i, label)| {
                            let (s1, s2) = (source.clone(), source);
                            ui::icon_button(i, label, None)
                                .selected(move || {
                                    app.store.with(|s| s.settings.drawer)
                                        && app.source.with(|s| *s == s1)
                                })
                                .on_press(move || {
                                    app.source.set(s2.clone());
                                    if !app.store.with_untracked(|s| s.settings.drawer) {
                                        app.toggle_drawer();
                                    }
                                })
                        }),
                    ),
            ),
        )
        .child(
            view()
                .py(px(8.0))
                .gap(px(2.0))
                .items_center()
                .child(
                    ui::icon_button(Icon::FolderPlus, "Add Folder…", Some("mod+o"))
                        .on_press(move || app.ask_for_folders()),
                )
                .child(
                    ui::icon_button(Icon::More, "Settings", Some("mod+,"))
                        .on_press(move || app.prefs.set(true)),
                ),
        )
}

/// The rail's width.
pub const RAIL_W: f32 = 60.0;

#[cfg(test)]
mod tests {
    use super::bytes_label;

    #[test]
    fn sizes_read_as_finder_shows_them() {
        assert_eq!(bytes_label(512), "512 bytes");
        assert_eq!(bytes_label(1_500), "1.5 KB");
        assert_eq!(bytes_label(23_400_000), "23 MB");
        assert_eq!(bytes_label(4_200_000_000), "4.2 GB");
    }
}
