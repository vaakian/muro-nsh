//! The Settings window (⌘,): a window of its own, as Mac apps keep their
//! settings, opaque, with a pane per toolbar tab, each a grouped form of
//! labels on the left and the system's controls on the right.

use nsh_base::{ButtonElement, button, theme};
use nsh_core::{
    desktop::{SizeToContent, TitleBarOptions, TitleBarStyle, WindowAttributes, WindowKind},
    element::desktop::{MenuItem, popup_menu, window},
    prelude::*,
};

use crate::{
    i18n::{self, tr, trf},
    model::{Frame, Look, NameMode},
    settings::bytes_label,
    state::{App, Source},
    ui::{self, Icon},
};

/// The window's panes, one per toolbar tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    General,
    Wall,
    Library,
    About,
}

impl Pane {
    const ALL: [Pane; 4] = [Pane::General, Pane::Wall, Pane::Library, Pane::About];

    fn english(self) -> &'static str {
        match self {
            Pane::General => "General",
            Pane::Wall => "Wall",
            Pane::Library => "Library",
            Pane::About => "About",
        }
    }

    fn test_id(self) -> &'static str {
        match self {
            Pane::General => "pane-General",
            Pane::Wall => "pane-Wall",
            Pane::Library => "pane-Library",
            Pane::About => "pane-About",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Pane::General => Icon::Gear,
            Pane::Wall => Icon::Wall,
            Pane::Library => Icon::Library,
            Pane::About => Icon::Info,
        }
    }
}

/// The window, open while `app.prefs` is on.
pub fn settings_window(app: App) -> impl IntoElement {
    let pane = signal(Pane::General);
    let lang = computed(move || {
        app.store
            .with(|s| s.settings.language)
            .resolve(nsh_core::element::locale().as_str())
    });
    let mut attributes = WindowAttributes::default();
    attributes.resizable = Some(false);
    attributes.minimizable = Some(false);
    attributes.maximizable = Some(false);
    attributes.close_on_escape = Some(true);
    // As tall as its pane: each tab resizes it, as the system's do.
    attributes.size_to_content = Some(SizeToContent::Height);
    // The title and the tabs make one bar, drawn here.
    let mut bar = TitleBarOptions::default();
    bar.style = TitleBarStyle::Hidden;
    bar.height = Some(px(28.0));
    attributes.title_bar = Some(bar);
    let title = move || {
        let _ = lang.get();
        tr(pane.get().english())
    };
    window()
        .id("settings")
        .kind(WindowKind::Normal)
        .attributes(attributes)
        .default_size(size(px(600.0), px(520.0)))
        // Titled after its pane, as the system's settings windows are.
        .title(title)
        .open(move || app.prefs.get())
        .on_open_change(move |e| app.prefs.set(e.open))
        .content(move || {
            // Built again in another language, as the main window is.
            dynamic(move || {
                i18n::set(lang.get());
                untracked(|| contents(app, pane, title)).into_element()
            })
        })
}

fn contents(
    app: App,
    pane: Signal<Pane>,
    title: impl Fn() -> String + Copy + 'static,
) -> impl IntoElement {
    view()
        .w(px(600.0))
        .bg(AdaptiveColor::rgb(0xf0f0f0, 0x1e1e1e))
        .text_color(move || theme().foreground)
        .child(
            view()
                .h(px(28.0))
                .items_center()
                .justify_center()
                .window_drag(true)
                .child(
                    text(move || SharedString::from(title()))
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD),
                ),
        )
        .child(view().window_drag(true).child(tabs(pane)))
        .child(
            view()
                .h(px(1.0))
                .bg(move || theme().foreground.opacity(0.1)),
        )
        .child(
            view()
                .px(px(24.0))
                .py(px(20.0))
                .gap(px(20.0))
                .child(dynamic(move || match pane.get() {
                    Pane::General => untracked(|| general(app)).into_element(),
                    Pane::Wall => untracked(|| wall(app)).into_element(),
                    Pane::Library => untracked(|| library(app)).into_element(),
                    Pane::About => untracked(about).into_element(),
                })),
        )
}

/// The toolbar: an icon over a label per pane, the chosen one washed.
fn tabs(pane: Signal<Pane>) -> impl IntoElement {
    view()
        .flex_row()
        .justify_center()
        .gap(px(4.0))
        .pt(px(6.0))
        .pb(px(8.0))
        .children(Pane::ALL.map(|p| {
            button()
                .w(px(72.0))
                .h(px(50.0))
                .gap(px(3.0))
                .items_center()
                .justify_center()
                .rounded(px(8.0))
                .selected(move || pane.get() == p)
                .accessibility_label(tr(p.english()))
                .test_id(p.test_id())
                .transition()
                .duration(ui::motion::INSTANT)
                .text_color(move || theme().muted_foreground)
                .hover(|s| s.bg(move || theme().foreground.opacity(0.05)))
                .selected_style(|s| {
                    s.bg(move || theme().foreground.opacity(0.09))
                        .text_color(AdaptiveColor::rgb(0x0a84ff, 0x0a84ff))
                })
                .on_press(move || pane.set(p))
                .child(ui::icon_sized(p.icon(), 22.0))
                .child(
                    text(tr(p.english()))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().foreground),
                )
        }))
}

fn general(app: App) -> impl IntoElement {
    view()
        .gap(px(20.0))
        .child(section(
            Some("Appearance"),
            vec![
                row(
                    tr("Language"),
                    picker(
                        crate::i18n::LangPref::ALL
                            .iter()
                            .map(|&l| (l, l.name()))
                            .collect(),
                        move || app.store.with(|s| s.settings.language),
                        move |l| app.store.update(|s| s.settings.language = l),
                    ),
                ),
                row(
                    tr("Look"),
                    ui::segmented(
                        Look::ALL
                            .iter()
                            .map(|&l| (l, l.name().to_owned()))
                            .collect(),
                        move || app.store.with(|s| s.settings.look),
                        move |l| app.store.update(|s| s.settings.look = l),
                    ),
                ),
            ],
        ))
        .child(section(
            Some("Slideshow"),
            vec![row(
                move || {
                    let n = app.store.with(|s| s.settings.slideshow_secs.round() as i32);
                    SharedString::from(trf("Each picture for {n} s", &[("n", &n)]))
                },
                slider(app),
            )],
        ))
}

fn wall(app: App) -> impl IntoElement {
    let set = move |f: fn(&mut crate::model::Settings, bool)| {
        move |v: bool| app.store.update(|s| f(&mut s.settings, v))
    };
    view()
        .gap(px(20.0))
        .child(section(
            Some("Items"),
            vec![
                row(
                    tr("Names"),
                    picker(
                        NameMode::ALL
                            .iter()
                            .map(|&n| (n, n.name().to_owned()))
                            .collect(),
                        move || app.store.with(|s| s.settings.names),
                        move |n| app.set_names(n),
                    ),
                ),
                row(
                    tr("Frame of new items"),
                    picker(
                        Frame::ALL
                            .iter()
                            .map(|&f| (f, f.name().to_owned()))
                            .collect(),
                        move || app.store.with(|s| s.settings.frame),
                        move |f| app.store.update(|s| s.settings.frame = f),
                    ),
                ),
                row(
                    tr("Play videos on walls"),
                    ui::toggle(
                        tr("Play videos on walls"),
                        move || app.store.with(|s| s.settings.wall_videos),
                        move |v| app.set_wall_videos(v),
                    ),
                ),
            ],
        ))
        .child(section(
            Some("Arranging"),
            vec![
                row(
                    tr("Snap to other items"),
                    ui::toggle(
                        tr("Snap"),
                        move || app.store.with(|s| s.settings.snap),
                        set(|s, v| s.snap = v),
                    ),
                ),
                row(
                    tr("Dot grid"),
                    ui::toggle(
                        tr("Dot grid"),
                        move || app.store.with(|s| s.settings.grid),
                        set(|s, v| s.grid = v),
                    ),
                ),
            ],
        ))
        .child(footnote(tr(
            "Hold ⌘ while dragging to move without snapping.",
        )))
}

fn library(app: App) -> impl IntoElement {
    let cache = signal(None::<u64>);
    // How much the thumbnails take, measured off the main thread.
    if let Some(dir) = app.thumb_dir() {
        spawn(async move {
            let bytes = blocking(move || crate::thumbs::size_of(&dir)).await.ok();
            cache.set(bytes);
        });
    }
    let roots = computed(move || app.store.with(|s| s.roots.clone()));
    let folders = view()
        .child(when(
            move || roots.with(Vec::is_empty),
            || {
                view()
                    .px(px(12.0))
                    .py(px(12.0))
                    .child(ui::caption(tr("No folders yet.")))
            },
        ))
        .child(each(
            roots,
            |r: &String| r.clone(),
            move |r, i| folder_row(app, r.get_untracked(), i),
        ))
        .into_element();
    view()
        .gap(px(20.0))
        .child(
            view()
                .gap(px(6.0))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(header(tr("Library folders")))
                        .child(
                            view()
                                .flex_row()
                                .gap(px(8.0))
                                .child(
                                    push_button(tr("Rescan"))
                                        .disabled(move || app.scanning.get())
                                        .on_press(move || app.rescan()),
                                )
                                .child(
                                    push_button(tr("Add Folder…"))
                                        .on_press(move || app.ask_for_folders()),
                                ),
                        ),
                )
                .child(card(vec![folders])),
        )
        .child(section(
            Some("Cache"),
            vec![row(
                move || {
                    SharedString::from(match cache.get() {
                        Some(b) => trf("Thumbnails take {size}", &[("size", &bytes_label(b))]),
                        None => tr("Thumbnails"),
                    })
                },
                push_button(tr("Clear")).on_press(move || {
                    app.clear_thumbs();
                    cache.set(Some(0));
                }),
            )],
        ))
        .child(video_tools())
}

/// Whether FFmpeg is there to make posters of the videos macOS can't.
fn video_tools() -> impl IntoElement {
    let on = crate::library::has_ffmpeg();
    let (glyph, color, note) = if on {
        (
            Icon::Check,
            AdaptiveColor::rgb(0x28a745, 0x3fb950),
            tr(
                "FFmpeg is installed: Muro uses it for video posters and for videos macOS can't preview.",
            ),
        )
    } else {
        (
            Icon::Info,
            AdaptiveColor::rgb(0x8e8e93, 0x8e8e93),
            tr("Install FFmpeg (brew install ffmpeg) for videos macOS can't preview."),
        )
    };
    section(
        Some("Video tools"),
        vec![
            view()
                .flex_row()
                .gap(px(8.0))
                .px(px(12.0))
                .py(px(10.0))
                .child(ui::icon_sized(glyph, 15.0).text_color(color).mt(px(1.0)))
                .child(ui::caption(note).flex_1().selectable(true))
                .into_element(),
        ],
    )
}

/// The app's name, version and where it comes from.
fn about() -> impl IntoElement {
    let link = |label: &'static str, url: &'static str| {
        button()
            .child(
                text(tr(label))
                    .text_sm()
                    .text_color(AdaptiveColor::rgb(0x0a84ff, 0x0a84ff)),
            )
            .hover(|s| s.opacity(0.8))
            .on_press(move || {
                let _ = open_url(url);
            })
    };
    view()
        .items_center()
        .gap(px(14.0))
        .pt(px(8.0))
        .pb(px(8.0))
        .child(
            view()
                .w(px(72.0))
                .h(px(72.0))
                .rounded(px(18.0))
                .items_center()
                .justify_center()
                .bg(AdaptiveColor::rgb(0x5856d6, 0x5e5ce6))
                .child(
                    ui::icon_sized(Icon::Logo, 40.0)
                        .text_color(AdaptiveColor::rgb(0xffffff, 0xffffff)),
                ),
        )
        .child(
            view()
                .items_center()
                .gap(px(4.0))
                .child(
                    text("Muro")
                        .text_size(px(24.0))
                        .font_weight(FontWeight::BOLD),
                )
                .child(
                    ui::caption(trf(
                        "Version {version}",
                        &[("version", &env!("CARGO_PKG_VERSION"))],
                    ))
                    .selectable(true),
                ),
        )
        .child(text(tr("A native wall for your photos and videos.")).text_sm())
        .child(ui::caption(tr(
            "Made with Native Shell in Rust. No web view.",
        )))
        .child(
            view()
                .flex_row()
                .gap(px(18.0))
                .mt(px(6.0))
                .child(link("Source code", "https://github.com/vaakian/muro-nsh"))
                .child(link(
                    "Release notes",
                    "https://github.com/vaakian/muro-nsh/releases",
                )),
        )
}

fn folder_row(app: App, root: String, index: ReadSignal<usize>) -> impl IntoElement {
    let name = std::path::Path::new(&root)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| root.clone());
    let (reveal, remove, count_root) = (root.clone(), root.clone(), root.clone());
    view()
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .px(px(12.0))
        .py(px(8.0))
        .style_when(
            move || index.get() > 0,
            |s| {
                s.border_t(px(1.0))
                    .border_color(move || theme().foreground.opacity(0.08))
            },
        )
        .child(
            ui::icon_sized(Icon::Folder, 18.0).text_color(AdaptiveColor::rgb(0x0a84ff, 0x0a84ff)),
        )
        .child(
            view()
                .flex_1()
                .child(text(name).text_sm().number_of_lines(1))
                .child(ui::caption(root).number_of_lines(1)),
        )
        .child(ui::caption(move || {
            SharedString::from(trf(
                "{n} items",
                &[("n", &app.count(&Source::Folder(count_root.clone())))],
            ))
        }))
        .child(
            ui::icon_button(Icon::Folder, "Show in Finder", None).on_press(move || {
                let _ = reveal_path(std::path::PathBuf::from(&reveal));
            }),
        )
        .child(
            ui::icon_button(Icon::Trash, "Remove from Library", None)
                .on_press(move || app.remove_root(&remove)),
        )
}

// The form's parts.

/// A group's title, above its card.
fn header(title: String) -> impl IntoElement {
    text(title)
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .px(px(4.0))
}

/// A note under a group.
fn footnote(note: String) -> impl IntoElement {
    ui::caption(note).px(px(4.0)).mt(px(-12.0))
}

/// The rounded card a group's rows sit on: white in light, a lift in dark.
fn card(rows: Vec<AnyElement>) -> View {
    let n = rows.len();
    view()
        .rounded(px(10.0))
        .bg(AdaptiveColor::rgb(0xffffff, 0x2a2a2a))
        .border_1()
        .border_color(move || theme().foreground.opacity(0.07))
        .children(rows.into_iter().enumerate().map(move |(i, row)| {
            view()
                .when(i + 1 < n, |v| {
                    v.border_b(px(1.0))
                        .border_color(move || theme().foreground.opacity(0.07))
                })
                .child(row)
        }))
}

/// A group: an optional title over a card of rows.
fn section(title: Option<&'static str>, rows: Vec<AnyElement>) -> impl IntoElement {
    view()
        .gap(px(6.0))
        .child(title.map(|t| header(tr(t))))
        .child(card(rows))
}

/// A row: its label on the left, its control on the right.
fn row(label: impl IntoReactive<SharedString>, control: impl IntoElement) -> AnyElement {
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .min_h(px(40.0))
        .px(px(12.0))
        .py(px(6.0))
        .child(text(label).text_sm())
        .child(control)
        .into_element()
}

/// The system's push button: raised, small, rounded.
fn push_button(label: String) -> ButtonElement {
    button()
        .h(px(24.0))
        .px(px(10.0))
        .items_center()
        .justify_center()
        .rounded(px(6.0))
        .bg(AdaptiveColor::new(
            nsh_core::color::hsla(0.0, 0.0, 1.0, 1.0),
            nsh_core::color::hsla(0.0, 0.0, 1.0, 0.14),
        ))
        .border_1()
        .border_color(move || theme().foreground.opacity(0.1))
        .shadow_sm()
        .transition()
        .duration(ui::motion::INSTANT)
        .active(|s| s.bg(move || theme().foreground.opacity(0.12)))
        .disabled_style(|s| s.opacity(0.4))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(move || theme().ring))
        .child(text(label).text_sm())
}

/// The system's pop-up button: the choice and a mark, opening the
/// system's menu of them, the current one checked.
fn picker<T: Copy + PartialEq + 'static>(
    options: Vec<(T, String)>,
    current: impl Fn() -> T + Copy + 'static,
    choose: impl Fn(T) + Copy + 'static,
) -> ButtonElement {
    let labels = options.clone();
    push_button(String::new())
        .gap(px(6.0))
        .flex_row()
        .pl(px(10.0))
        .pr(px(6.0))
        .accessibility_label(move || {
            let now = current();
            labels
                .iter()
                .find(|(v, _)| *v == now)
                .map(|(_, l)| SharedString::from(l.clone()))
                .unwrap_or_default()
        })
        .child({
            let labels = options.clone();
            text(move || {
                let now = current();
                labels
                    .iter()
                    .find(|(v, _)| *v == now)
                    .map(|(_, l)| SharedString::from(l.clone()))
                    .unwrap_or_default()
            })
            .text_sm()
        })
        .child(ui::icon_sized(Icon::UpDown, 12.0).text_color(move || theme().muted_foreground))
        .on_press(move || {
            let now = current();
            let items = options
                .iter()
                .map(|&(v, ref l)| {
                    MenuItem::new(l.clone())
                        .checked(v == now)
                        .on_select(move || choose(v))
                })
                .collect();
            let _ = popup_menu(items);
        })
}

/// The slideshow's time, in whole seconds.
fn slider(app: App) -> impl IntoElement {
    nsh_base::slider()
        .w(px(200.0))
        // The system's look: NSH's slider has none.
        .track_class("h-5 justify-center")
        .indicator_class("h-1 rounded-full bg-[#78788052]")
        .range_class("rounded-full bg-[#0a84ff]")
        .thumb_class("size-[18px] rounded-full bg-white shadow-md")
        .min(2.0)
        .max(15.0)
        .step(1.0)
        .accessibility_label(tr("Seconds per picture"))
        .value(move || {
            Some(nsh_base::SliderValue::Single(
                app.store.with(|s| s.settings.slideshow_secs) as f64,
            ))
        })
        .on_change(move |v: &nsh_base::SliderValue| {
            if let nsh_base::SliderValue::Single(v) = *v {
                app.store.update(|s| s.settings.slideshow_secs = v as f32);
            }
        })
}
