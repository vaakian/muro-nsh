//! The Settings sheet (⌘,), grouped as the system's settings are, and the
//! slim rail the sidebar folds to.

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::{
    state::{Source, app},
    ui::{self, Icon},
};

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
pub const RAIL_W: f32 = 80.0;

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
