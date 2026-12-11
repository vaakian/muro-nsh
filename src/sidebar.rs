//! The sidebar: the walls, the library's sources and its folders, as a
//! floating glass panel under the window's controls.

use nsh_base::{AlertDialogInput, alert_dialog, theme};
use nsh_core::{
    element::desktop::{MenuItem, popup_menu},
    prelude::*,
};

use crate::{
    drawer::source_name,
    model::{Frame, NameMode},
    state::{App, Source, app},
    ui::{self, Icon},
    wall::wall_videos_item,
};

pub fn sidebar() -> View {
    let app = app();
    let boards = computed(move || {
        app.store.with(|s| {
            s.boards
                .iter()
                .map(|b| (b.id.clone(), b.name.clone(), b.items.len()))
                .collect::<Vec<_>>()
        })
    });
    let roots = computed(move || app.store.with(|s| s.roots.clone()));
    ui::glass_panel()
        .w(px(crate::state::SIDEBAR_W))
        .child(view().h(px(44.0)).window_drag(true))
        .child(
            scroll().flex_1().child(
                view()
                    .px(px(10.0))
                    .pb(px(10.0))
                    .child(section_title(
                        "Walls",
                        Some(
                            ui::icon_button(Icon::Plus, "New Wall", Some("mod+n"))
                                .on_press(move || app.new_board()),
                        ),
                    ))
                    .child(each(
                        boards,
                        |b: &(String, String, usize)| b.0.clone(),
                        move |b, _| {
                            let id = b.with_untracked(|b| b.0.clone());
                            let (id_sel, id_press, id_menu) = (id.clone(), id.clone(), id);
                            ui::sidebar_row(
                                Icon::Wall,
                                move || SharedString::from(b.with(|b| b.1.clone())),
                                move || SharedString::from(b.with(|b| b.2.to_string())),
                                move || app.store.with(|s| s.current == id_sel),
                            )
                            .on_press(move || app.select_board(&id_press))
                            .on_context_menu(
                                move |_: &ContextMenuEvent| {
                                    let _ = popup_menu(board_menu(app, id_menu.clone()));
                                },
                            )
                        },
                    ))
                    .child(section_title("Library", None))
                    .child(source_row(app, Source::All, Icon::All))
                    .child(source_row(app, Source::Photos, Icon::Photo))
                    .child(source_row(app, Source::Videos, Icon::Film))
                    .child(source_row(app, Source::Favorites, Icon::Heart))
                    .child(section_title(
                        "Folders",
                        Some(
                            ui::icon_button(Icon::Plus, "Add Folder…", Some("mod+o"))
                                .on_press(move || app.ask_for_folders()),
                        ),
                    ))
                    .child(each(
                        roots,
                        |r: &String| r.clone(),
                        move |r, _| {
                            let root = r.get_untracked();
                            let menu_root = root.clone();
                            source_row(app, Source::Folder(root), Icon::Folder).on_context_menu(
                                move |_: &ContextMenuEvent| {
                                    let (reveal, remove) = (menu_root.clone(), menu_root.clone());
                                    let _ = popup_menu(vec![
                                        MenuItem::new("Show in Finder").symbol("folder").on_select(
                                            move || {
                                                let _ =
                                                    reveal_path(std::path::PathBuf::from(&reveal));
                                            },
                                        ),
                                        MenuItem::separator(),
                                        MenuItem::new("Remove from Library")
                                            .symbol("minus.circle")
                                            .on_select(move || app.remove_root(&remove)),
                                    ]);
                                },
                            )
                        },
                    )),
            ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(2.0))
                .px(px(10.0))
                .py(px(8.0))
                .border_t(px(1.0))
                .border_color(move || theme().foreground.opacity(0.08))
                .child(
                    ui::icon_button(Icon::FolderPlus, "Add Folder…", Some("mod+o"))
                        .on_press(move || app.ask_for_folders()),
                )
                .child(
                    ui::icon_button(Icon::Refresh, "Rescan Library", Some("mod+r"))
                        .disabled(move || app.scanning.get())
                        .on_press(move || app.rescan()),
                )
                .child(view().flex_1().child(ui::caption(move || {
                    if app.scanning.get() {
                        SharedString::from("Scanning…")
                    } else {
                        SharedString::default()
                    }
                })))
                .child(
                    ui::icon_button(Icon::More, "Settings", Some("mod+,")).on_press(move || {
                        let _ = popup_menu(settings_items(app));
                    }),
                ),
        )
}

fn section_title(label: &'static str, action: Option<nsh_base::ButtonElement>) -> View {
    ui::section_label(label, action)
}

/// A source of the library: shows it in the drawer.
fn source_row(app: App, source: Source, i: Icon) -> nsh_base::ButtonElement {
    let (s1, s2, s3) = (source.clone(), source.clone(), source.clone());
    ui::sidebar_row(
        i,
        SharedString::from(source_name(app, &s1)),
        move || SharedString::from(app.count(&s2).to_string()),
        move || app.store.with(|s| s.settings.drawer) && app.source.with(|s| *s == s3),
    )
    .on_press(move || {
        app.source.set(source.clone());
        if !app.store.with_untracked(|s| s.settings.drawer) {
            app.toggle_drawer();
        }
    })
}

/// The commands on a wall of the sidebar.
fn board_menu(app: App, id: String) -> Vec<MenuItem> {
    let (rename, delete) = (id.clone(), id);
    let only = app.store.with_untracked(|s| s.boards.len() <= 1);
    vec![
        MenuItem::new("Rename…")
            .symbol("pencil")
            .on_select(move || rename_board(app, rename.clone())),
        MenuItem::separator(),
        MenuItem::new("Delete Wall")
            .symbol("trash")
            .disabled(only)
            .on_select(move || confirm_delete(app, delete.clone())),
    ]
}

/// Asks for a wall's new name in the system's alert.
pub fn rename_board(app: App, id: String) {
    let name = app.store.with_untracked(|s| {
        s.boards
            .iter()
            .find(|b| b.id == id)
            .map(|b| b.name.clone())
            .unwrap_or_default()
    });
    let mut field = AlertDialogInput::default();
    field.default_value = name.into();
    let answer = alert_dialog()
        .title("Rename Wall")
        .input(field)
        .cancel("cancel", "Cancel")
        .action("ok", "Rename")
        .show();
    spawn(async move {
        if let Ok(r) = answer.await
            && r.action.as_deref() == Some("ok")
            && let Some(value) = r.value
        {
            app.rename_board(&id, value.to_string());
        }
    });
}

fn confirm_delete(app: App, id: String) {
    let name = app.store.with_untracked(|s| {
        s.boards
            .iter()
            .find(|b| b.id == id)
            .map(|b| b.name.clone())
            .unwrap_or_default()
    });
    let answer = alert_dialog()
        .title(format!("Delete “{name}”?"))
        .description("Its items leave with it. The files stay in your library.")
        .cancel("cancel", "Cancel")
        .destructive("delete", "Delete")
        .show();
    spawn(async move {
        if matches!(answer.await, Ok(r) if r.action.as_deref() == Some("delete")) {
            app.delete_board(&id);
        }
    });
}

/// The settings, as the system's menu.
pub fn settings_items(app: App) -> Vec<MenuItem> {
    let settings = app.store.with_untracked(|s| s.settings.clone());
    vec![
        MenuItem::submenu(
            "Names",
            NameMode::ALL.map(|n| {
                MenuItem::new(n.name())
                    .checked(settings.names == n)
                    .on_select(move || app.set_names(n))
            }),
        ),
        MenuItem::submenu(
            "Frame of New Items",
            Frame::ALL.map(|f| {
                MenuItem::new(f.name())
                    .checked(settings.frame == f)
                    .on_select(move || app.store.update(|s| s.settings.frame = f))
            }),
        ),
        wall_videos_item(app),
        MenuItem::separator(),
        MenuItem::new("Slideshow Every 3 Seconds")
            .checked(settings.slideshow_secs == 3.0)
            .on_select(move || app.store.update(|s| s.settings.slideshow_secs = 3.0)),
        MenuItem::new("Slideshow Every 5 Seconds")
            .checked(settings.slideshow_secs == 5.0)
            .on_select(move || app.store.update(|s| s.settings.slideshow_secs = 5.0)),
        MenuItem::new("Slideshow Every 8 Seconds")
            .checked(settings.slideshow_secs == 8.0)
            .on_select(move || app.store.update(|s| s.settings.slideshow_secs = 8.0)),
    ]
}
