//! Muro, a wall for photos and videos, written with Native Shell (NSH):
//! AppKit views, the system's Liquid Glass and menus, no web view.

// Menus and Finder reveals act at once; their answers need not be awaited.
#![allow(clippy::let_underscore_future)]

pub mod arrange;
mod drawer;
pub mod hdr;
mod i18n;
pub mod library;
pub mod model;
mod palette;
mod prefs;
mod settings;
mod sidebar;
mod state;
mod thumbs;
mod ui;
mod viewer;
mod wall;

pub use state::set_launch_folders;

use nsh_base::theme;
use nsh_core::{
    desktop::{MenuRole, TitleBarOptions, TitleBarStyle, WindowAttributes},
    element::desktop::{MenuItem, perform_menu_role, set_application_menu, window as app_window},
    keymap::When,
    prelude::*,
};

use crate::{
    arrange::Tool,
    i18n::tr,
    model::{Frame, NameMode},
    state::{App as State, DRAWER_W, SIDEBAR_W},
    ui::{Icon, motion},
};

/// The app's UI set (`nsh.json` `"rust"`).
#[native_module("muro/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

/// The root: the main window, its title bar hidden so the wall reaches the
/// top edge under the glass panels.
#[component]
pub fn App() -> impl IntoElement {
    let app = State::provide();
    let mut bar = TitleBarOptions::default();
    bar.style = TitleBarStyle::Hidden;
    bar.height = Some(px(52.0));
    // The traffic lights as far in from the panel's side as from its top:
    // inside the sidebar's corner, and centered on the folded rail.
    bar.controls_offset = Some(Point::new(px(18.5), px(19.0)));
    let mut attributes = WindowAttributes::default();
    attributes.title_bar = Some(bar);
    attributes.min_size = Some(Some(size(px(760.0), px(480.0))));
    app_window()
        .id("main")
        .title(tr("Muro"))
        .default_size(size(px(1320.0), px(860.0)))
        .attributes(attributes)
        // The whole window is built again in another language: every text
        // takes it at once, and the state lives on in `app`.
        .content(move || {
            let lang = computed(move || {
                app.store
                    .with(|s| s.settings.language)
                    .resolve(nsh_core::element::locale().as_str())
            });
            view()
                .flex_1()
                .child(dynamic(move || {
                    i18n::set(lang.get());
                    untracked(|| shell(app)).into_element()
                }))
                // Settings keep a window of their own, outside what a
                // change of language builds again.
                .child(prefs::settings_window(app))
        })
}

fn shell(app: State) -> impl IntoElement {
    application_menu(app);
    keys(app);
    // The appearance chosen in Settings.
    let look = computed(move || app.store.with(|s| s.settings.look));
    effect(move || {
        set_color_scheme(match look.get() {
            crate::model::Look::System => nsh_core::platform::Appearance::System,
            crate::model::Look::Light => nsh_core::platform::Appearance::Light,
            crate::model::Look::Dark => nsh_core::platform::Appearance::Dark,
        })
    });
    let sidebar_on = computed(move || app.store.with(|s| s.settings.sidebar));
    let drawer_on = computed(move || app.store.with(|s| s.settings.drawer));
    let has_selection = computed(move || app.selection.with(|s| !s.is_empty()));
    let left = move || {
        if sidebar_on.get() {
            SIDEBAR_W + 16.0
        } else {
            settings::RAIL_W + 16.0
        }
    };
    let right = move || {
        if drawer_on.get() {
            DRAWER_W + 16.0
        } else {
            0.0
        }
    };
    view()
        .flex_1()
        // Space: a tap plays or pauses (the slideshow in the viewer); held,
        // drags pan the wall.
        .on_key_down(move |e: &KeyEvent| {
            if e.key == " " && !e.repeat && !app.typing.get_untracked() {
                app.space_panned.replace(false);
                app.space_held.set(true);
            }
        })
        .on_key_up(move |e: &KeyEvent| {
            if e.key != " " || !app.space_held.get_untracked() {
                return;
            }
            app.space_held.set(false);
            if app.space_panned.get() {
                return;
            }
            if app.viewer.with_untracked(Option::is_some) {
                app.viewer.update(|v| {
                    if let Some(v) = v {
                        v.slideshow = !v.slideshow;
                    }
                })
            } else {
                app.toggle_play()
            }
        })
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
        // The wall and its panels; not built while the viewer covers them,
        // so their videos stop and their controls leave the screen.
        .child(when(
            move || app.viewer.with(Option::is_none),
            move || {
                view()
                    .absolute()
                    .inset(px(0.0))
                    .child(wall::wall())
                    // The header: the wall's name, and the window's drag area.
                    .child(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .left(move || px(left()))
                            .right(move || px(right()))
                            .h(px(52.0))
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .px(px(12.0))
                            .window_drag(true)
                            .child(
                                text(move || SharedString::from(app.board_name()))
                                    .text_size(px(15.0))
                                    .font_weight(FontWeight::BOLD)
                                    .number_of_lines(1),
                            )
                            .child(ui::caption(move || {
                                let n = app.items.with(Vec::len);
                                let s = app.selection.with(Vec::len);
                                SharedString::from(match (s, n) {
                                    (0, n) => i18n::items(n),
                                    (s, n) => {
                                        i18n::trf("{s} of {n} selected", &[("s", &s), ("n", &n)])
                                    }
                                })
                            }))
                            .child(view().flex_1())
                            .child(
                                ui::glass_bar()
                                    .child(when(sidebar_on, move || {
                                        ui::icon_button(
                                            Icon::Sidebar,
                                            "Hide Sidebar",
                                            Some("mod+\\"),
                                        )
                                        .on_press(move || app.toggle_sidebar())
                                    }))
                                    .child(
                                        ui::icon_button(Icon::Search, "Commands", Some("mod+k"))
                                            .on_press(move || app.palette.set(true)),
                                    )
                                    .child(
                                        ui::icon_button(Icon::Present, "Present", Some("p"))
                                            .disabled(move || app.items.with(Vec::is_empty))
                                            .on_press(move || app.view_wall(true)),
                                    )
                                    .child(
                                        ui::icon_button(
                                            Icon::Library,
                                            "Library",
                                            Some("shift+mod+l"),
                                        )
                                        .selected(drawer_on)
                                        .on_press(move || app.toggle_drawer()),
                                    ),
                            ),
                    )
                    // The bar over the selection, under the header.
                    .child(
                        view()
                            .absolute()
                            .top(px(58.0))
                            .left(move || px(left()))
                            .right(move || px(right()))
                            .items_center()
                            .pointer_events(PointerEvents::BoxNone)
                            .opacity(move || if has_selection.get() { 1.0_f32 } else { 0.0 })
                            .translate_y(move || px(if has_selection.get() { 0.0 } else { -8.0 }))
                            .transition()
                            .duration(motion::BASE)
                            .ease_out()
                            .child(when(has_selection, move || wall::selection_bar(app))),
                    )
                    // The tool bar at the bottom.
                    .child(
                        view()
                            .absolute()
                            .bottom(px(14.0))
                            .left(move || px(left()))
                            .right(move || px(right()))
                            .items_center()
                            .pointer_events(PointerEvents::BoxNone)
                            .child(wall::tool_bar(app)),
                    )
                    // The sidebar, or folded, a rail of the walls' covers under the
                    // window's controls. Only the one shown is built.
                    .child(
                        view()
                            .absolute()
                            .top(px(8.0))
                            .bottom(px(8.0))
                            .left(px(8.0))
                            .child(
                                when(sidebar_on, || sidebar::sidebar().flex_1())
                                    .otherwise(|| settings::rail().flex_1()),
                            ),
                    )
                    .child(
                        view()
                            .absolute()
                            .top(px(8.0))
                            .bottom(px(8.0))
                            .right(px(8.0))
                            .opacity(move || if drawer_on.get() { 1.0_f32 } else { 0.0 })
                            .translate_x(move || px(if drawer_on.get() { 0.0 } else { 24.0 }))
                            .transition()
                            .duration(motion::BASE)
                            .ease_out()
                            .pointer_events(move || {
                                if drawer_on.get() {
                                    PointerEvents::Auto
                                } else {
                                    PointerEvents::None
                                }
                            })
                            .child(drawer::drawer().flex_1()),
                    )
            },
        ))
        .child(when(move || app.palette.get(), palette::palette))
        .child(when(
            move || app.carry.with(Option::is_some),
            move || carry_ghost(app),
        ))
        .child(when(
            move || app.viewer.with(Option::is_some),
            viewer::viewer,
        ))
}

/// The picture following the pointer while it is carried to the wall.
fn carry_ghost(app: State) -> impl IntoElement {
    let carry = move || app.carry.get();
    let url = move || {
        carry()
            .and_then(|c| app.media(&c.media_id))
            .and_then(|m| app.thumb_url(&m))
            .unwrap_or_default()
    };
    image(url)
        .absolute()
        .left(move || px(carry().map_or(0.0, |c| c.x) - 60.0))
        .top(move || px(carry().map_or(0.0, |c| c.y) - 45.0))
        .w(px(120.0))
        .h(px(90.0))
        .object_fit(ResizeMode::Cover)
        .rounded(px(10.0))
        .opacity(0.85)
        .shadow_xl()
        .rotate(deg(-3.0))
        .z_index(200)
        .pointer_events(PointerEvents::None)
}

/// The menu bar: the app's commands with their shortcuts. Editing commands
/// go to the text field when one has the focus.
fn application_menu(app: State) {
    let names = computed(move || app.store.with(|s| s.settings.names));
    let frame = computed(move || app.store.with(|s| s.settings.frame));
    let sidebar = computed(move || app.store.with(|s| s.settings.sidebar));
    let drawer = computed(move || app.store.with(|s| s.settings.drawer));
    let edit = move |label: &str, keys: &str, role: MenuRole, f: fn(State)| {
        MenuItem::new(i18n::tr(label))
            .shortcut(keys)
            .on_select(move || {
                if app.typing.get_untracked() {
                    perform_menu_role(role);
                } else if app.viewer.with_untracked(Option::is_none) {
                    f(app);
                }
            })
    };
    effect(move || {
        let (names, frame, sidebar, drawer) =
            (names.get(), frame.get(), sidebar.get(), drawer.get());
        set_application_menu(vec![
            MenuItem::submenu(
                i18n::tr("File"),
                [
                    MenuItem::new(tr("New Wall"))
                        .shortcut("mod+n")
                        .on_select(move || app.new_board()),
                    MenuItem::new(tr("Add Folder…"))
                        .shortcut("mod+o")
                        .on_select(move || app.ask_for_folders()),
                    MenuItem::new(tr("Command Palette…"))
                        .shortcut("mod+k")
                        .on_select(move || app.palette.update(|p| *p = !*p)),
                    MenuItem::new(tr("Settings…"))
                        .shortcut("mod+,")
                        .on_select(move || app.prefs.set(true)),
                    MenuItem::new(tr("Rescan Library"))
                        .shortcut("mod+r")
                        .on_select(move || app.rescan()),
                    MenuItem::separator(),
                    MenuItem::new(tr("Rename Wall…")).on_select(move || {
                        let id = app.store.with_untracked(|s| s.current.clone());
                        sidebar::rename_board(app, id);
                    }),
                    MenuItem::separator(),
                    MenuItem::role(MenuRole::Close),
                ],
            ),
            MenuItem::submenu(
                i18n::tr("Edit"),
                [
                    edit("Undo", "mod+z", MenuRole::Undo, State::undo),
                    edit("Redo", "shift+mod+z", MenuRole::Redo, State::redo),
                    MenuItem::separator(),
                    edit("Cut", "mod+x", MenuRole::Cut, State::cut),
                    edit("Copy", "mod+c", MenuRole::Copy, State::copy),
                    edit("Paste", "mod+v", MenuRole::Paste, State::paste),
                    MenuItem::new(tr("Duplicate"))
                        .shortcut("mod+d")
                        .on_select(move || app.duplicate()),
                    edit(
                        "Select All",
                        "mod+a",
                        MenuRole::SelectAll,
                        State::select_all,
                    ),
                ],
            ),
            MenuItem::submenu(
                i18n::tr("Arrange"),
                [
                    MenuItem::new(tr("Bring to Front"))
                        .shortcut("mod+]")
                        .on_select(move || app.restack(true, true)),
                    MenuItem::new(tr("Send to Back"))
                        .shortcut("mod+[")
                        .on_select(move || app.restack(false, true)),
                    MenuItem::separator(),
                    MenuItem::new(tr("Lock / Unlock"))
                        .shortcut("mod+l")
                        .on_select(move || app.toggle_lock()),
                    MenuItem::submenu(i18n::tr("Frame"), wall::frame_items(app, Some(frame))),
                    MenuItem::separator(),
                    MenuItem::submenu(
                        i18n::tr("Layout"),
                        Tool::LAYOUTS
                            .map(|t| MenuItem::new(t.name()).on_select(move || app.arrange(t))),
                    ),
                    MenuItem::submenu(
                        i18n::tr("Tidy"),
                        Tool::TIDY
                            .map(|t| MenuItem::new(t.name()).on_select(move || app.arrange(t))),
                    ),
                    MenuItem::submenu(
                        i18n::tr("Align"),
                        Tool::ALIGN
                            .map(|t| MenuItem::new(t.name()).on_select(move || app.arrange(t))),
                    ),
                ],
            ),
            MenuItem::submenu(
                i18n::tr("View"),
                [
                    MenuItem::new(tr("Sidebar"))
                        .checked(sidebar)
                        .shortcut("mod+\\")
                        .on_select(move || app.toggle_sidebar()),
                    MenuItem::new(tr("Library"))
                        .checked(drawer)
                        .shortcut("shift+mod+l")
                        .on_select(move || app.toggle_drawer()),
                    MenuItem::separator(),
                    MenuItem::new(tr("Zoom In"))
                        .shortcut("mod+=")
                        .on_select(move || {
                            if app.viewer.with_untracked(Option::is_some) {
                                app.viewer_zoom_by(1.25)
                            } else {
                                app.zoom_by(1.25)
                            }
                        }),
                    MenuItem::new(tr("Zoom Out"))
                        .shortcut("mod+-")
                        .on_select(move || {
                            if app.viewer.with_untracked(Option::is_some) {
                                app.viewer_zoom_by(0.8)
                            } else {
                                app.zoom_by(0.8)
                            }
                        }),
                    MenuItem::new(tr("Actual Size"))
                        .shortcut("mod+0")
                        .on_select(move || {
                            if app.viewer.with_untracked(Option::is_some) {
                                app.viewer_fit()
                            } else {
                                app.zoom_to(1.0)
                            }
                        }),
                    MenuItem::new(tr("Fit All")).on_select(move || app.fit(false)),
                    MenuItem::new(tr("Fit Selection")).on_select(move || app.fit(true)),
                    MenuItem::separator(),
                    MenuItem::submenu(
                        i18n::tr("Names"),
                        NameMode::ALL.map(|n| {
                            MenuItem::new(n.name())
                                .checked(names == n)
                                .on_select(move || app.set_names(n))
                        }),
                    ),
                    MenuItem::new(tr("Present")).on_select(move || app.view_wall(true)),
                    MenuItem::separator(),
                    MenuItem::role(MenuRole::ToggleFullScreen),
                ],
            ),
            MenuItem::submenu(
                i18n::tr("Window"),
                [
                    MenuItem::role(MenuRole::Minimize),
                    MenuItem::role(MenuRole::Zoom),
                ],
            ),
        ]);
    });
}

/// The keys without a modifier (and the frames' ⌥ digits): they never take
/// a key from a text field.
fn keys(app: State) {
    let bind = |keys: &'static str, f: Box<dyn Fn(State)>| {
        let mut options = KeyOptions::default();
        options.when = When::NotEditing;
        options.repeat = keys.contains("left")
            || keys.contains("right")
            || keys.contains("up")
            || keys.contains("down");
        on_key_with(keys, options, move |_| f(app));
    };
    let viewing = move |app: State| app.viewer.with_untracked(Option::is_some);
    // The viewer's keys, else the wall's.
    bind(
        "escape",
        Box::new(move |a| {
            if a.palette.get_untracked() {
                a.palette.set(false)
            } else if viewing(a) {
                a.close_viewer()
            } else {
                a.selection.set(Vec::new())
            }
        }),
    );
    bind(
        "left",
        Box::new(move |a| {
            if viewing(a) {
                a.viewer_step(-1)
            } else {
                a.nudge(-1.0, 0.0)
            }
        }),
    );
    bind(
        "right",
        Box::new(move |a| {
            if viewing(a) {
                a.viewer_step(1)
            } else {
                a.nudge(1.0, 0.0)
            }
        }),
    );
    bind(
        "up",
        Box::new(move |a| {
            if !viewing(a) {
                a.nudge(0.0, -1.0)
            }
        }),
    );
    bind(
        "down",
        Box::new(move |a| {
            if !viewing(a) {
                a.nudge(0.0, 1.0)
            }
        }),
    );
    bind(
        "shift+left",
        Box::new(move |a| {
            if !viewing(a) {
                a.nudge(-10.0, 0.0)
            }
        }),
    );
    bind(
        "shift+right",
        Box::new(move |a| {
            if !viewing(a) {
                a.nudge(10.0, 0.0)
            }
        }),
    );
    bind(
        "shift+up",
        Box::new(move |a| {
            if !viewing(a) {
                a.nudge(0.0, -10.0)
            }
        }),
    );
    bind(
        "shift+down",
        Box::new(move |a| {
            if !viewing(a) {
                a.nudge(0.0, 10.0)
            }
        }),
    );
    bind(
        "backspace",
        Box::new(move |a| {
            if !viewing(a) {
                a.remove_selected()
            }
        }),
    );
    bind(
        "delete",
        Box::new(move |a| {
            if !viewing(a) {
                a.remove_selected()
            }
        }),
    );
    bind(
        "enter",
        Box::new(move |a| {
            if !viewing(a) && !a.selection.with_untracked(Vec::is_empty) {
                a.view_wall(false)
            }
        }),
    );
    bind(
        "p",
        Box::new(move |a| {
            if viewing(a) {
                a.viewer.update(|v| {
                    if let Some(v) = v {
                        v.slideshow = !v.slideshow;
                    }
                })
            } else {
                a.view_wall(true)
            }
        }),
    );
    bind(
        "i",
        Box::new(move |a| {
            if viewing(a) {
                a.toggle_viewer_info()
            }
        }),
    );
    bind(
        "home",
        Box::new(move |a| {
            if viewing(a) {
                a.viewer_go(0)
            }
        }),
    );
    bind(
        "end",
        Box::new(move |a| {
            if viewing(a) {
                let last = a
                    .viewer
                    .with_untracked(|v| v.as_ref().map_or(0, |v| v.ids.len().saturating_sub(1)));
                a.viewer_go(last)
            }
        }),
    );
    bind(
        "f",
        Box::new(move |a| {
            if let Some(id) = a
                .viewer
                .with_untracked(|v| v.as_ref().and_then(|v| v.ids.get(v.index).cloned()))
            {
                a.toggle_favorite(&id);
            }
        }),
    );
    bind(
        "]",
        Box::new(move |a| {
            if !viewing(a) {
                a.restack(true, false)
            }
        }),
    );
    bind(
        "[",
        Box::new(move |a| {
            if !viewing(a) {
                a.restack(false, false)
            }
        }),
    );
    bind(
        "r",
        Box::new(move |a| {
            if !viewing(a) {
                a.rotate_by(15.0)
            }
        }),
    );
    bind(
        "shift+r",
        Box::new(move |a| {
            if !viewing(a) {
                a.rotate_by(-15.0)
            }
        }),
    );
    bind(
        "h",
        Box::new(move |a| {
            if !viewing(a) {
                a.flip()
            }
        }),
    );
    bind(
        "k",
        Box::new(move |a| {
            if !viewing(a) {
                a.toggle_play()
            }
        }),
    );
    bind(
        "=",
        Box::new(move |a| {
            if viewing(a) {
                a.viewer_zoom_by(1.25)
            } else {
                a.zoom_by(1.25)
            }
        }),
    );
    bind(
        "-",
        Box::new(move |a| {
            if viewing(a) {
                a.viewer_zoom_by(0.8)
            } else {
                a.zoom_by(0.8)
            }
        }),
    );
    bind(
        "shift+1",
        Box::new(move |a| {
            if !viewing(a) {
                a.fit(false)
            }
        }),
    );
    bind(
        "shift+2",
        Box::new(move |a| {
            if !viewing(a) {
                a.fit(true)
            }
        }),
    );
    bind(
        "alt+mod+n",
        Box::new(move |a| {
            let next = match a.store.with_untracked(|s| s.settings.names) {
                NameMode::Off => NameMode::Hover,
                NameMode::Hover => NameMode::Always,
                NameMode::Always => NameMode::Off,
            };
            a.set_names(next);
        }),
    );
    let _ = Frame::ALL;
}
