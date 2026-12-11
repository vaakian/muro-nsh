//! The command palette (⌘K): every command and every wall, found by typing.

use std::rc::Rc;

use nsh_base::theme;
use nsh_core::{keymap::When, prelude::*};

use crate::{
    arrange::Tool,
    i18n::{tr, trf},
    model::{Frame, NameMode},
    state::{App, app},
    ui::{self, Icon},
};

/// A command the palette runs.
#[derive(Clone)]
pub struct Command {
    pub title: String,
    pub group: &'static str,
    pub keys: Option<&'static str>,
    pub run: Rc<dyn Fn(App)>,
}

impl PartialEq for Command {
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title && self.group == other.group
    }
}

fn cmd(
    group: &'static str,
    title: impl Into<String>,
    keys: Option<&'static str>,
    run: impl Fn(App) + 'static,
) -> Command {
    Command {
        title: tr(&title.into()),
        group,
        keys,
        run: Rc::new(run),
    }
}

/// Everything the palette offers, as things stand.
pub fn commands(app: App) -> Vec<Command> {
    let mut out = vec![
        cmd("Wall", "New Wall", Some("mod+n"), App::new_board),
        cmd(
            "Library",
            "Add Folder…",
            Some("mod+o"),
            App::ask_for_folders,
        ),
        cmd("Library", "Rescan Library", Some("mod+r"), App::rescan),
        cmd("Edit", "Undo", Some("mod+z"), App::undo),
        cmd("Edit", "Redo", Some("shift+mod+z"), App::redo),
        cmd("Edit", "Select All", Some("mod+a"), App::select_all),
        cmd("Edit", "Deselect", Some("escape"), |a| {
            a.selection.set(Vec::new())
        }),
        cmd("Edit", "Duplicate", Some("mod+d"), App::duplicate),
        cmd("Edit", "Copy", Some("mod+c"), App::copy),
        cmd("Edit", "Cut", Some("mod+x"), App::cut),
        cmd("Edit", "Paste", Some("mod+v"), App::paste),
        cmd(
            "Edit",
            "Remove from Wall",
            Some("backspace"),
            App::remove_selected,
        ),
        cmd("Item", "Bring to Front", Some("mod+]"), |a| {
            a.restack(true, true)
        }),
        cmd("Item", "Bring Forward", Some("]"), |a| {
            a.restack(true, false)
        }),
        cmd("Item", "Send Backward", Some("["), |a| {
            a.restack(false, false)
        }),
        cmd("Item", "Send to Back", Some("mod+["), |a| {
            a.restack(false, true)
        }),
        cmd("Item", "Rotate Right 15°", Some("r"), |a| {
            a.rotate_by(15.0)
        }),
        cmd("Item", "Rotate Left 15°", Some("shift+r"), |a| {
            a.rotate_by(-15.0)
        }),
        cmd("Item", "Flip", Some("h"), App::flip),
        cmd("Item", "Lock or Unlock", Some("mod+l"), App::toggle_lock),
        cmd("Item", "Play or Pause", Some("k"), App::toggle_play),
        cmd("View", "Zoom In", Some("="), |a| a.zoom_by(1.25)),
        cmd("View", "Zoom Out", Some("-"), |a| a.zoom_by(0.8)),
        cmd("View", "Actual Size", Some("mod+0"), |a| a.zoom_to(1.0)),
        cmd("View", "Fit All", Some("shift+1"), |a| a.fit(false)),
        cmd("View", "Fit Selection", Some("shift+2"), |a| a.fit(true)),
        cmd("View", "Open in Viewer", Some("enter"), |a| {
            a.view_wall(false)
        }),
        cmd("View", "Present", Some("p"), |a| a.view_wall(true)),
        cmd(
            "View",
            "Show or Hide Sidebar",
            Some("mod+\\"),
            App::toggle_sidebar,
        ),
        cmd(
            "View",
            "Show or Hide Library",
            Some("shift+mod+l"),
            App::toggle_drawer,
        ),
        cmd("App", "Settings…", Some("mod+,"), |a| a.prefs.set(true)),
    ];
    for (i, f) in Frame::ALL.into_iter().enumerate() {
        const KEYS: [&str; 5] = ["alt+1", "alt+2", "alt+3", "alt+4", "alt+5"];
        out.push(cmd(
            "Frame",
            trf("Frame: {frame}", &[("frame", &f.name())]),
            Some(KEYS[i]),
            move |a| a.set_frame(f),
        ));
    }
    for n in NameMode::ALL {
        out.push(cmd(
            "View",
            trf("Names: {mode}", &[("mode", &n.name())]),
            None,
            move |a| a.set_names(n),
        ));
    }
    for l in crate::i18n::LangPref::ALL {
        out.push(cmd(
            "App",
            trf("Language: {lang}", &[("lang", &l.name())]),
            None,
            move |a| a.store.update(|s| s.settings.language = l),
        ));
    }
    for t in Tool::LAYOUTS
        .into_iter()
        .chain(Tool::TIDY)
        .chain(Tool::ALIGN)
    {
        out.push(cmd(
            "Arrange",
            trf("Arrange: {tool}", &[("tool", &t.name())]),
            None,
            move |a| a.arrange(t),
        ));
    }
    let walls = app.store.with_untracked(|s| {
        s.boards
            .iter()
            .map(|b| (b.id.clone(), b.name.clone()))
            .collect::<Vec<_>>()
    });
    for (id, name) in walls {
        out.push(cmd(
            "Walls",
            trf("Go to {name}", &[("name", &name)]),
            None,
            move |a| a.select_board(&id),
        ));
    }
    out
}

/// The commands whose titles hold every word of `query`, best first: those
/// that start with it, then the rest in order.
pub fn search(all: &[Command], query: &str) -> Vec<Command> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return all.to_vec();
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    let mut hits: Vec<(u8, usize, &Command)> = all
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let t = c.title.to_lowercase();
            words.iter().all(|w| t.contains(w)).then(|| {
                let rank = if t.starts_with(&q) {
                    0
                } else if t
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|w| w.starts_with(words[0]))
                {
                    1
                } else {
                    2
                };
                (rank, i, c)
            })
        })
        .collect();
    hits.sort_by_key(|h| (h.0, h.1));
    hits.into_iter().map(|h| h.2.clone()).collect()
}

/// The palette, while `app.palette` is on.
pub fn palette() -> impl IntoElement {
    let app = app();
    let all = commands(app);
    let query = signal(String::new());
    let at = signal(0usize);
    let shown = computed(move || search(&all, &query.get()));
    let run = move |i: usize| {
        let Some(c) = shown.with_untracked(|s| s.get(i).cloned()) else {
            return;
        };
        app.palette.set(false);
        (c.run)(app);
    };
    let step = move |by: isize| {
        let n = shown.with_untracked(Vec::len) as isize;
        if n > 0 {
            at.update(|a| *a = ((*a as isize + by).rem_euclid(n)) as usize);
        }
    };
    // Arrows move through the list while the field keeps the focus.
    let mut options = KeyOptions::default();
    options.when = When::Always;
    options.repeat = true;
    on_key_with("down", options.clone(), move |_| step(1));
    on_key_with("up", options, move |_| step(-1));
    nsh_base::dialog()
        // Not the phone's slide up from the bottom: it comes in with its own quick fade.
        .animation(nsh_core::ModalAnimation::None)
        .label(tr("Commands"))
        .on_cancel(move || app.palette.set(false))
        .child(
            view()
                .absolute()
                .inset(px(0.0))
                .items_center()
                .pt(px(96.0))
                .child(
                    view()
                        .absolute()
                        .inset(px(0.0))
                        .on_press(move || app.palette.set(false)),
                )
                .child(
                    ui::glass_panel()
                        .w(px(560.0))
                        .bind_motion(&motion().entering(ui::motion::appear(140.0)))
                        .shadow_2xl()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(10.0))
                                .h(px(52.0))
                                .px(px(16.0))
                                .text_color(move || theme().muted_foreground)
                                .child(ui::icon_sized(Icon::Search, 18.0))
                                .child(
                                    nsh_base::input()
                                        .flex_1()
                                        .text_size(px(17.0))
                                        .text_color(move || theme().foreground)
                                        .placeholder(tr("Type a command or a wall…"))
                                        .label(tr("Command"))
                                        .auto_focus(true)
                                        .value(move || query.get())
                                        .on_change(move |t: &str| {
                                            query.set(t.to_owned());
                                            at.set(0);
                                        })
                                        .on_focus(move || app.typing.set(true))
                                        .on_blur(move || app.typing.set(false))
                                        .on_submit(move |_: &str| run(at.get_untracked())),
                                ),
                        )
                        .child(
                            view()
                                .h(px(1.0))
                                .bg(move || theme().foreground.opacity(0.08)),
                        )
                        .child(
                            scroll().max_h(px(380.0)).child(
                                view()
                                    .p(px(6.0))
                                    .child(when(
                                        move || shown.with(Vec::is_empty),
                                        || {
                                            view()
                                                .p(px(14.0))
                                                .child(ui::caption(tr("No command matches.")))
                                        },
                                    ))
                                    .child(each(
                                        move || {
                                            shown.get().into_iter().enumerate().collect::<Vec<_>>()
                                        },
                                        |(i, c): &(usize, Command)| format!("{i}:{}", c.title),
                                        move |row, _| {
                                            let (i, c) = row.get_untracked();
                                            nsh_base::button()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(10.0))
                                                .h(px(34.0))
                                                .px(px(10.0))
                                                .rounded(px(8.0))
                                                .accessibility_label(c.title.clone())
                                                .selected(move || at.get() == i)
                                                .selected_style(|s| {
                                                    s.bg(move || theme().primary.opacity(0.16))
                                                })
                                                .on_mouse_enter(move |_: &MouseEvent| at.set(i))
                                                .on_press(move || run(i))
                                                .child(
                                                    text(c.title.clone())
                                                        .text_sm()
                                                        .flex_1()
                                                        .number_of_lines(1),
                                                )
                                                .child(ui::caption(tr(c.group)))
                                                .child(c.keys.map(|k| {
                                                    text(key_label(k))
                                                        .text_xs()
                                                        .px(px(6.0))
                                                        .py(px(2.0))
                                                        .rounded(px(5.0))
                                                        .bg(move || {
                                                            theme().foreground.opacity(0.08)
                                                        })
                                                        .text_color(move || {
                                                            theme().muted_foreground
                                                        })
                                                }))
                                        },
                                    )),
                            ),
                        ),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(titles: &[&str]) -> Vec<Command> {
        titles.iter().map(|t| cmd("G", *t, None, |_| {})).collect()
    }

    #[test]
    fn search_needs_every_word_and_ranks_prefixes_first() {
        let all = named(&["Send to Back", "Bring to Front", "Fit All", "Arrange: Fan"]);
        let titles = |q: &str| {
            search(&all, q)
                .into_iter()
                .map(|c| c.title)
                .collect::<Vec<_>>()
        };
        assert_eq!(titles("fit"), vec!["Fit All"]);
        assert_eq!(titles("to back"), vec!["Send to Back"]);
        assert_eq!(titles("fan"), vec!["Arrange: Fan"]);
        assert_eq!(
            titles("f"),
            vec!["Fit All", "Bring to Front", "Arrange: Fan"]
        );
        assert_eq!(titles("").len(), 4);
    }
}
