//! The library drawer: a virtualized grid of the library, searched and
//! sorted. Drag a picture onto the wall, or double-click it.

use nsh_base::theme;
use nsh_core::{
    element::desktop::{MenuItem, popup_menu},
    prelude::*,
};

use crate::{
    i18n::{tr, trf},
    model::{Kind, Media},
    state::{App, Carry, Sort, Source, app},
    ui::{self, Icon, motion},
    wall::duration_of,
};

/// What a source is called.
pub fn source_name(app: App, source: &Source) -> String {
    match source {
        Source::All => tr("All Media"),
        Source::Photos => tr("Photos"),
        Source::Videos => tr("Videos"),
        Source::Favorites => tr("Favorites"),
        Source::Folder(root) => {
            let _ = app;
            std::path::Path::new(root)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| root.clone())
        }
    }
}

/// The drawer, as a floating glass panel.
pub fn drawer() -> View {
    let app = app();
    let shown = memo_browse(app);
    let on_wall = computed(move || app.on_wall());
    let title = move || SharedString::from(source_name(app, &app.source.get()));
    ui::glass_panel()
        .w(px(crate::state::DRAWER_W))
        .gap(px(10.0))
        .pt(px(10.0))
        .px(px(10.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(2.0))
                .window_drag(true)
                .child(
                    ui::label_button(Some(Icon::Library), title)
                        .accessibility_label(tr("Source"))
                        .on_press(move || {
                            let _ = popup_menu(source_items(app));
                        }),
                )
                .child(view().flex_1())
                .child(ui::icon_button(Icon::Sort, "Sort", None).on_press(move || {
                    let current = app.sort.get_untracked();
                    let _ = popup_menu(
                        Sort::ALL
                            .iter()
                            .map(|&s| {
                                MenuItem::new(s.name())
                                    .checked(s == current)
                                    .on_select(move || app.sort.set(s))
                            })
                            .collect(),
                    );
                }))
                .child(
                    ui::icon_button(Icon::Close, "Hide Library", Some("shift+mod+l"))
                        .on_press(move || app.toggle_drawer()),
                ),
        )
        .child(ui::search_field(
            app.query,
            move || {
                let n = shown.with(Vec::len);
                if app.scanning.get() {
                    tr("Scanning…")
                } else {
                    trf("Search {n}", &[("n", &n)])
                }
            },
            app.typing,
        ))
        .child(
            list(
                move || shown.with(Vec::len),
                move |at| tile(app, shown, on_wall, at),
            )
            .keys(move || shown.with(|v| v.iter().map(|m| m.id.clone()).collect::<Vec<_>>()))
            .columns(2)
            .row_gap(px(8.0))
            .column_gap(px(8.0))
            .estimated_item_size(px(140.0))
            .empty(
                view()
                    .pt(px(40.0))
                    .items_center()
                    .gap(px(8.0))
                    .child(ui::caption(move || {
                        if app.scanning.get() {
                            SharedString::from(tr("Scanning your folders…"))
                        } else if app.library.with(|l| l.list.is_empty()) {
                            tr("Your library is empty.").into()
                        } else {
                            tr("Nothing matches.").into()
                        }
                    }))
                    .child(when(
                        move || !app.scanning.get() && app.library.with(|l| l.list.is_empty()),
                        move || {
                            ui::primary_button("Add Folder…")
                                .on_press(move || app.ask_for_folders())
                        },
                    )),
            )
            .flex_1(),
        )
}

fn memo_browse(app: App) -> Memo<Vec<Media>> {
    computed(move || app.browse())
}

/// The sources, as the system's menu.
fn source_items(app: App) -> Vec<MenuItem> {
    let current = app.source.get_untracked();
    let item = move |s: Source, symbol: &'static str| {
        let name = source_name(app, &s);
        let count = app.count(&s);
        MenuItem::new(format!("{name}  ({count})"))
            .symbol(symbol)
            .checked(current == s)
            .on_select(move || app.source.set(s.clone()))
    };
    let mut items = vec![
        item(Source::All, "photo.on.rectangle"),
        item(Source::Photos, "photo"),
        item(Source::Videos, "film"),
        item(Source::Favorites, "heart"),
    ];
    let roots = app.store.with_untracked(|s| s.roots.clone());
    if !roots.is_empty() {
        items.push(MenuItem::separator());
        items.extend(roots.into_iter().map(|r| item(Source::Folder(r), "folder")));
    }
    items
}

/// A picture of the drawer. Cells are reused for other rows: everything it
/// shows is bound to `at`.
fn tile(
    app: App,
    shown: Memo<Vec<Media>>,
    on_wall: Memo<std::collections::HashSet<String>>,
    at: Position,
) -> impl IntoElement {
    let media = computed(move || shown.with(|v| v.get(at.index()).cloned()));
    let id = move || media.with(|m| m.as_ref().map(|m| m.id.clone()).unwrap_or_default());
    let url = move || {
        media
            .with(|m| m.as_ref().and_then(|m| app.thumb_url(m)))
            .unwrap_or_default()
    };
    let placed = computed(move || on_wall.with(|w| w.contains(&id())));
    let last_click = stored((String::new(), 0.0_f64));
    let carried = stored(false);
    view()
        .aspect_ratio(1.0)
        .rounded(px(10.0))
        .overflow_hidden()
        .bg(move || theme().muted)
        .group()
        .transition_transform()
        .duration(motion::FAST)
        .active(|s| s.scale(0.97))
        .role(AccessibilityRole::Button)
        .label(move || media.with(|m| m.as_ref().map(|m| m.name.clone()).unwrap_or_default()))
        .on_context_menu(move |_: &ContextMenuEvent| {
            let Some(m) = media.get_untracked() else {
                return;
            };
            let _ = popup_menu(tile_menu(app, shown, at.index(), m));
        })
        // A drag carries the picture to the wall; a double click puts it there.
        .claim_touches(TouchClaim::on_move().ask(|r: &ClaimRequest| {
            if r.event.gesture.delta.x.0.abs() + r.event.gesture.delta.y.0.abs() > 4.0 {
                r.claim();
            }
        }))
        .on_responder_grant(move |e: &ResponderEvent| {
            carried.replace(true);
            app.carry.set(Some(Carry {
                media_id: id(),
                x: e.page.x.0,
                y: e.page.y.0,
            }));
        })
        .on_responder_move(move |e: &ResponderEvent| {
            app.carry.update(|c| {
                if let Some(c) = c {
                    (c.x, c.y) = (e.page.x.0, e.page.y.0);
                }
            });
        })
        .on_responder_release(move |e: &ResponderEvent| {
            carried.replace(false);
            if let Some(c) = app.carry.get_untracked() {
                app.carry.set(None);
                app.drop_at(&[c.media_id], e.page.x.0, e.page.y.0);
            }
        })
        .on_responder_terminate(move |_: &ResponderEvent| {
            carried.replace(false);
            app.carry.set(None);
        })
        .on_press(move || {
            let now = nsh_core::time::unix_ms() as f64;
            let id = id();
            let (last, when) = last_click.get();
            if last == id && now - when < 350.0 {
                last_click.replace((String::new(), 0.0));
                app.place(&[id], None);
            } else {
                last_click.replace((id, now));
            }
        })
        // Built once there is a picture: a video waits for its poster.
        .child(when(
            move || !url().is_empty(),
            move || {
                image(url)
                    .object_fit(ResizeMode::Cover)
                    .absolute()
                    .inset(px(0.0))
                    .pointer_events(PointerEvents::None)
            },
        ))
        .child(when(
            move || {
                media.with(|m| {
                    m.as_ref()
                        .is_some_and(|m| m.kind == Kind::Video && app.thumb_url(m).is_none())
                })
            },
            || {
                view()
                    .absolute()
                    .inset(px(0.0))
                    .items_center()
                    .justify_center()
                    .text_color(move || theme().muted_foreground)
                    .child(ui::icon_sized(Icon::Film, 28.0))
            },
        ))
        .child(when(
            move || media.with(|m| m.as_ref().and_then(duration_of).is_some()),
            move || {
                ui::badge(move || {
                    SharedString::from(
                        media.with(|m| m.as_ref().and_then(duration_of).unwrap_or_default()),
                    )
                })
                .absolute()
                .right(px(6.0))
                .bottom(px(6.0))
            },
        ))
        .child(when(
            move || media.with(|m| m.as_ref().is_some_and(|m| m.kind == Kind::Animated)),
            || {
                ui::badge(tr("GIF"))
                    .absolute()
                    .right(px(6.0))
                    .bottom(px(6.0))
            },
        ))
        .child(
            view()
                .absolute()
                .top(px(6.0))
                .right(px(6.0))
                .size(px(20.0))
                .rounded_full()
                .items_center()
                .justify_center()
                .bg(move || theme().background.opacity(0.75))
                .text_color(move || theme().foreground)
                .opacity(move || if placed.get() { 1.0_f32 } else { 0.0 })
                .transition_opacity()
                .duration(motion::BASE)
                .pointer_events(PointerEvents::None)
                .child(ui::icon_sized(Icon::Check, 12.0)),
        )
        .child(
            view()
                .absolute()
                .top(px(6.0))
                .left(px(6.0))
                .text_color(AdaptiveColor::rgb(0xff4d6d, 0xff4d6d))
                .opacity(move || if app.is_favorite(&id()) { 1.0_f32 } else { 0.0 })
                .pointer_events(PointerEvents::None)
                .child(ui::icon_sized(Icon::HeartFilled, 14.0)),
        )
}

/// The commands on a picture of the drawer.
fn tile_menu(app: App, shown: Memo<Vec<Media>>, index: usize, m: Media) -> Vec<MenuItem> {
    let favorite = app.is_favorite(&m.id);
    let (id, id2, path) = (m.id.clone(), m.id.clone(), m.path.clone());
    vec![
        MenuItem::new(tr("Add to Wall"))
            .symbol("plus.rectangle.on.rectangle")
            .on_select(move || app.place(std::slice::from_ref(&id), None)),
        MenuItem::new(tr("Open in Viewer"))
            .symbol("arrow.up.left.and.arrow.down.right")
            .on_select(move || {
                let ids = shown.with_untracked(|v| v.iter().map(|m| m.id.clone()).collect());
                app.open_viewer(ids, index, false);
            }),
        MenuItem::separator(),
        MenuItem::new(if favorite {
            tr("Remove from Favorites")
        } else {
            tr("Add to Favorites")
        })
        .symbol(if favorite { "heart.slash" } else { "heart" })
        .on_select(move || app.toggle_favorite(&id2)),
        MenuItem::new(tr("Show in Finder"))
            .symbol("folder")
            .on_select(move || {
                let _ = reveal_path(std::path::PathBuf::from(&path));
            }),
    ]
}
