//! The app's own controls, built once over `nsh_base`'s behavior: features
//! compose these and never style controls themselves. Surfaces over the wall
//! are the system's Liquid Glass; everything else takes the theme's tokens.

pub mod icons;

pub use icons::Icon;
use nsh_base::{ButtonElement, button, input, theme, tooltip};
use nsh_core::{GlassEffect, element::ImageSrc, prelude::*};

use crate::i18n::tr;

/// Motion tokens, in milliseconds.
pub mod motion {
    /// A hover wash, a color.
    pub const INSTANT: f32 = 120.0;
    /// A press, a control's state.
    pub const FAST: f32 = 180.0;
    /// Moving into place: a selection, a glyph swap.
    pub const BASE: f32 = 240.0;
    /// Reveals: a panel opening.
    pub const SLOW: f32 = 360.0;
}

/// Corner radii.
pub mod radius {
    pub const CONTROL: f32 = 8.0;
    pub const BAR: f32 = 22.0;
    pub const PANEL: f32 = 18.0;
}

/// An icon, 16 points, in the color of the text around it.
pub fn icon(i: Icon) -> Svg {
    icon_sized(i, 16.0)
}

pub fn icon_sized(i: Icon, size: f32) -> Svg {
    svg(ImageSrc::svg_markup(i.markup()))
        .size(px(size))
        .pointer_events(PointerEvents::None)
}

/// An icon that follows a signal (play / pause): it swaps with a fade.
pub fn icon_dyn(f: impl Fn() -> Icon + 'static, size: f32) -> Svg {
    svg(move || ImageSrc::svg_markup(f().markup()))
        .size(px(size))
        .pointer_events(PointerEvents::None)
}

/// A hint under a control, with its keys when it has some.
pub fn tip(label: &str, keys: Option<&str>) -> nsh_base::TooltipElement {
    let mut text_ = tr(label);
    if let Some(keys) = keys {
        text_.push_str("  ");
        text_.push_str(&key_label(keys));
    }
    tooltip()
        .placement(nsh_core::overlay::Placement::Bottom)
        .rounded(px(6.0))
        .px_2()
        .py_1()
        .bg(move || theme().popover)
        .shadow_md()
        .child(
            text(text_)
                .text_xs()
                .text_color(move || theme().popover_foreground),
        )
}

/// Washes and press feedback shared by the app's pressables.
fn feedback(b: ButtonElement) -> ButtonElement {
    b.transition()
        .duration(motion::INSTANT)
        .ease_out()
        .hover(|s| s.bg(move || theme().foreground.opacity(0.08)))
        .active(|s| s.scale(0.95).bg(move || theme().foreground.opacity(0.14)))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(move || theme().ring))
        .disabled_style(|s| s.opacity(0.35))
        .selected_style(|s| {
            s.bg(move || theme().primary.opacity(0.16))
                .text_color(move || theme().primary)
        })
}

/// A square button with an icon, named for screen readers and the hint.
pub fn icon_button(i: Icon, label: &str, keys: Option<&str>) -> ButtonElement {
    feedback(button())
        .accessibility_label(tr(label))
        .size(px(30.0))
        .rounded(px(radius::CONTROL))
        .items_center()
        .justify_center()
        .text_color(move || theme().foreground)
        .tooltip(tip(label, keys))
        .child(icon(i))
}

/// A button with a label, and an icon before it when given.
pub fn label_button(i: Option<Icon>, label: impl IntoReactive<SharedString>) -> ButtonElement {
    feedback(button())
        .h(px(30.0))
        .px(px(10.0))
        .gap(px(6.0))
        .flex_row()
        .items_center()
        .rounded(px(radius::CONTROL))
        .text_color(move || theme().foreground)
        .child(i.map(icon))
        .child(text(label).text_sm().font_weight(FontWeight::MEDIUM))
}

/// The prominent action of a surface.
pub fn primary_button(label: &str) -> ButtonElement {
    button()
        .h(px(32.0))
        .px(px(14.0))
        .items_center()
        .justify_center()
        .rounded(px(16.0))
        .bg(move || theme().primary)
        .transition()
        .duration(motion::FAST)
        .hover(|s| s.opacity(0.92))
        .active(|s| s.scale(0.97))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(move || theme().ring))
        .child(
            text(tr(label))
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().primary_foreground),
        )
}

/// A capsule of Liquid Glass holding a row of controls, floating over the wall.
pub fn glass_bar() -> View {
    view()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .p(px(5.0))
        .rounded(px(radius::BAR))
        .backdrop_blur(px(24.0))
        .glass_effect(GlassEffect::Regular)
        .text_color(move || theme().foreground)
}

/// A panel of Liquid Glass: the sidebar, the drawer, popovers.
pub fn glass_panel() -> View {
    view()
        .rounded(px(radius::PANEL))
        // Tinted to the background, so text reads over a busy wall.
        .bg(move || theme().background.opacity(0.55))
        .backdrop_blur(px(30.0))
        .glass_effect(GlassEffect::Regular)
        .text_color(move || theme().foreground)
}

/// A thin line between groups of a bar.
pub fn bar_separator() -> View {
    view()
        .w(px(1.0))
        .h(px(18.0))
        .mx(px(4.0))
        .bg(move || theme().foreground.opacity(0.15))
}

/// A row of a sidebar list: icon, label and a quiet count.
pub fn sidebar_row(
    i: Icon,
    label: impl IntoReactive<SharedString>,
    count: impl IntoReactive<SharedString>,
    selected: impl Fn() -> bool + 'static,
) -> ButtonElement {
    feedback(button())
        .selected(selected)
        .h(px(30.0))
        .px(px(8.0))
        .gap(px(8.0))
        .flex_row()
        .items_center()
        .rounded(px(radius::CONTROL))
        .text_color(move || theme().foreground)
        .child(icon(i))
        .child(
            text(label)
                .text_sm()
                .flex_1()
                .min_w(px(0.0))
                .number_of_lines(1),
        )
        .child(
            text(count)
                .text_xs()
                .tabular_nums()
                .text_color(move || theme().muted_foreground),
        )
}

/// The title of a group of rows, with an action at its end.
pub fn section_label(label: &'static str, action: Option<ButtonElement>) -> View {
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .h(px(26.0))
        .pl(px(8.0))
        .mt(px(10.0))
        .child(
            text(tr(label))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || theme().muted_foreground),
        )
        .child(action.map(|a| a.size(px(22.0))))
}

/// A search field: the query, with `typing` set while it has the focus.
pub fn search_field(
    value: Signal<String>,
    placeholder: impl IntoReactive<String>,
    typing: Signal<bool>,
) -> View {
    view()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .h(px(30.0))
        .px(px(9.0))
        .rounded(px(15.0))
        .bg(move || theme().foreground.opacity(0.07))
        .text_color(move || theme().muted_foreground)
        .focus_within(|s| s.outline(px(2.0)).outline_color(move || theme().ring))
        .child(icon_sized(Icon::Search, 14.0))
        .child(
            input()
                .flex_1()
                .min_w(px(0.0))
                .text_sm()
                .text_color(move || theme().foreground)
                .placeholder(placeholder)
                .placeholder_color(|| color(theme().muted_foreground))
                .caret_color(|| color(theme().primary))
                .value(move || value.get())
                .on_change(move |t: &str| value.set(t.to_owned()))
                .on_focus(move || typing.set(true))
                .on_blur(move || typing.set(false))
                .label("Search"),
        )
}

/// A small label on a picture: a duration, a count.
pub fn badge(label: impl IntoReactive<SharedString>) -> View {
    view()
        .px(px(5.0))
        .py(px(1.0))
        .rounded(px(5.0))
        .bg(move || theme().background.opacity(0.7))
        .child(
            text(label)
                .text_xs()
                .tabular_nums()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().foreground),
        )
}

/// A muted line of text in a bar.
pub fn caption(label: impl IntoReactive<SharedString>) -> Text {
    text(label)
        .text_xs()
        .text_color(move || theme().muted_foreground)
}

/// A row of choices, one of them on: the system's segmented control.
pub fn segmented<T: Copy + PartialEq + 'static>(
    options: Vec<(T, String)>,
    current: impl Fn() -> T + Copy + 'static,
    choose: impl Fn(T) + Copy + 'static,
) -> View {
    view()
        .flex_row()
        .p(px(2.0))
        .gap(px(2.0))
        .rounded(px(radius::CONTROL))
        .bg(move || theme().foreground.opacity(0.07))
        .children(options.into_iter().map(move |(value, label)| {
            button()
                .h(px(24.0))
                .px(px(10.0))
                .items_center()
                .justify_center()
                .rounded(px(radius::CONTROL - 2.0))
                .selected(move || current() == value)
                .accessibility_label(label.clone())
                .transition()
                .duration(motion::FAST)
                .ease_out()
                .hover(|s| s.bg(move || theme().foreground.opacity(0.06)))
                .selected_style(|s| s.bg(move || theme().background).shadow_sm())
                .focus_visible(|s| s.outline(px(2.0)).outline_color(move || theme().ring))
                .on_press(move || choose(value))
                .child(text(label).text_xs().font_weight(FontWeight::MEDIUM))
        }))
}

/// A switch, the system's on/off control.
pub fn toggle(
    label: impl Into<String>,
    on: impl Fn() -> bool + 'static,
    set: impl Fn(bool) + 'static,
) -> nsh_base::SwitchElement {
    // NSH's switch has no look of its own: the system's, drawn here.
    nsh_base::switch()
        .track_class(
            "w-[38px] h-[22px] p-[2px] rounded-full bg-[#78788052] checked:bg-[#0a84ff] \
             transition-colors duration-200",
        )
        .thumb_class(
            "size-[18px] rounded-full bg-white shadow-sm checked:translate-x-[16px] \
             transition-transform duration-200 ease-out",
        )
        .checked(on)
        .accessibility_label(label.into())
        .on_change(move |v: &bool| set(*v))
}

/// A group of settings rows on a card, under a title.
pub fn settings_group(title: &'static str, rows: Vec<AnyElement>) -> View {
    let n = rows.len();
    view()
        .gap(px(6.0))
        .child(
            text(tr(title))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || theme().muted_foreground)
                .px(px(4.0)),
        )
        .child(
            view()
                .rounded(px(12.0))
                .bg(move || theme().foreground.opacity(0.045))
                .border_1()
                .border_color(move || theme().foreground.opacity(0.06))
                .children(rows.into_iter().enumerate().map(move |(i, row)| {
                    view()
                        .when(i + 1 < n, |v| {
                            v.border_b(px(1.0))
                                .border_color(move || theme().foreground.opacity(0.06))
                        })
                        .child(row)
                })),
        )
}

/// A settings row: what it sets on the left, its control on the right.
pub fn setting_row(
    label: impl IntoReactive<SharedString>,
    control: impl IntoElement,
) -> AnyElement {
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
