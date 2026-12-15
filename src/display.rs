//! Ant Design data-display components: Badge, Tag, Empty, Statistic.

use nsh_core::prelude::*;

use crate::tokens;

/// Preset badge / tag colors (AntD preset palette).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PresetColor {
    #[default]
    Default,
    Blue,
    Green,
    Red,
    Orange,
    Gold,
    Purple,
    Cyan,
}

fn preset_color(color: PresetColor) -> AdaptiveColor {
    match color {
        PresetColor::Default => tokens::text().opacity(0.65),
        PresetColor::Blue => tokens::primary(),
        PresetColor::Green => tokens::success(),
        PresetColor::Red => tokens::error(),
        PresetColor::Orange => AdaptiveColor::rgb(0xfa8c16, 0xd46e0b),
        PresetColor::Gold => tokens::warning(),
        PresetColor::Purple => AdaptiveColor::rgb(0x722ed1, 0x9254de),
        PresetColor::Cyan => AdaptiveColor::rgb(0x13c2c2, 0x36cfc9),
    }
}

/// Props of [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// Badge text, e.g. `5` or `99+`. `None` hides it.
    #[prop(default)]
    pub count: Prop<Option<SharedString>>,
    /// A small dot instead of a count.
    #[prop(default)]
    pub dot: Prop<bool>,
    #[prop(default)]
    pub color: Prop<PresetColor>,
    pub children: Prop<Children>,
}

/// AntD `Badge`: a count or dot attached to its content.
#[component]
pub fn Badge(props: BadgeProps) -> impl IntoElement {
    let visible = props.dot.get() || props.count.get().is_some();
    let bubble = if props.dot.get() {
        view()
            .size(px(8.0))
            .rounded_full()
            .bg(preset_color(props.color.get()))
    } else {
        let count = props.count.get().unwrap_or_default();
        view()
            .h(px(20.0))
            .min_w(px(20.0))
            .px(px(6.0))
            .rounded_full()
            .bg(preset_color(props.color.get()))
            .items_center()
            .justify_center()
            .child(
                text(count)
                    .text_size(px(12.0))
                    .text_color(tokens::text_inverse()),
            )
    };

    view().relative().child(props.children).when(visible, |v| {
        v.child(bubble.absolute().top(px(-8.0)).right(px(-8.0)))
    })
}

/// Events of [`Tag`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TagEvent {
    /// The close mark was pressed.
    Close,
}

/// Props of [`Tag`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TagProps {
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub color: Prop<PresetColor>,
    #[prop(default)]
    pub closable: Prop<bool>,
}

/// AntD `Tag`: a compact colored label, optionally closable.
#[component]
pub fn Tag(props: TagProps, cx: Scope<TagEvent>) -> impl IntoElement {
    let color = preset_color(props.color.get());
    let mut row = view()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .h(px(24.0))
        .px(px(8.0))
        .rounded(px(tokens::BORDER_RADIUS_SM))
        .border_1()
        .border_color(color.opacity(0.35))
        .bg(color.opacity(0.1))
        .child(
            text(move || props.label.get())
                .text_size(px(tokens::FONT_SIZE_SM))
                .text_color(color),
        );
    if props.closable.get() {
        row = row.child(
            nsh_base::button()
                .on_press(move |_: &()| cx.emit(TagEvent::Close))
                .child(text("×").text_size(px(14.0)).text_color(color.opacity(0.7))),
        );
    }
    row
}

/// Props of [`Empty`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyProps {
    #[prop(default)]
    pub description: Prop<Option<SharedString>>,
}

/// AntD `Empty`: an empty-state placeholder.
#[component]
pub fn Empty(props: EmptyProps) -> impl IntoElement {
    view()
        .flex_col()
        .items_center()
        .gap(px(12.0))
        .py(px(32.0))
        .child(text("○").text_size(px(48.0)).text_color(tokens::border()))
        .child(
            text(move || props.description.get().unwrap_or_else(|| "No Data".into()))
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text().opacity(0.45)),
        )
}

/// Props of [`Statistic`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatisticProps {
    pub title: Prop<SharedString>,
    pub value: Prop<SharedString>,
    #[prop(default)]
    pub suffix: Prop<Option<SharedString>>,
}

/// AntD `Statistic`: a title and a prominent value.
#[component]
pub fn Statistic(props: StatisticProps) -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(4.0))
        .child(
            text(move || props.title.get())
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text().opacity(0.65)),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .child(
                    text(move || props.value.get())
                        .text_size(px(tokens::FONT_SIZE_3XL))
                        .font_weight(FontWeight(600))
                        .text_color(tokens::text()),
                )
                .child(
                    text(move || props.suffix.get().unwrap_or_default())
                        .text_size(px(tokens::FONT_SIZE_LG))
                        .text_color(tokens::text().opacity(0.65)),
                ),
        )
}
