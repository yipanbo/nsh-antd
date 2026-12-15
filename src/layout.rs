//! Ant Design layout helpers: Space, Divider, Card.

use nsh_core::prelude::*;

use crate::tokens;

/// AntD `Space.Direction`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpaceDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// AntD `Space.Size` (`small` 8pt, `middle` 16pt, `large` 24pt).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpaceSize {
    Small,
    #[default]
    Middle,
    Large,
}

/// Cross-axis alignment of [`Space`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpaceAlign {
    Start,
    #[default]
    Center,
    End,
}

/// Props of [`Space`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpaceProps {
    #[prop(default)]
    pub direction: Prop<SpaceDirection>,
    #[prop(default)]
    pub size: Prop<SpaceSize>,
    #[prop(default)]
    pub align: Prop<SpaceAlign>,
    pub children: Prop<Children>,
}

fn gap(size: SpaceSize) -> f32 {
    match size {
        SpaceSize::Small => 8.0,
        SpaceSize::Middle => 16.0,
        SpaceSize::Large => 24.0,
    }
}

/// AntD `Space`: a row or column with AntD's spacing scale.
#[component]
pub fn Space(props: SpaceProps) -> impl IntoElement {
    let mut el = view().gap(px(gap(props.size.get())));
    match props.direction.get() {
        SpaceDirection::Horizontal => el = el.flex_row(),
        SpaceDirection::Vertical => el = el.flex_col(),
    }
    el = match props.align.get() {
        SpaceAlign::Start => el.items_start(),
        SpaceAlign::Center => el.items_center(),
        SpaceAlign::End => el.items_end(),
    };
    el.child(props.children)
}

/// Props of [`Divider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DividerProps {
    #[prop(default)]
    pub vertical: Prop<bool>,
    #[prop(default)]
    pub dashed: Prop<bool>,
    /// Optional label, drawn in the middle of the line.
    #[prop(default)]
    pub label: Prop<Option<SharedString>>,
}

/// AntD `Divider`: a hairline separator with optional text.
#[component]
pub fn Divider(props: DividerProps) -> impl IntoElement {
    let line = view()
        .bg(tokens::split())
        .flex_1()
        .h(px(if props.vertical.get() { 0.0 } else { 1.0 }))
        .w(px(if props.vertical.get() { 1.0 } else { 0.0 }));

    if props.vertical.get() {
        view().flex_col().items_center().gap(px(8.0)).child(line)
    } else {
        let label = props.label.get();
        let mut row = view().flex_row().items_center().gap(px(16.0)).py(px(8.0));
        row = row.child(line.clone());
        if let Some(label) = label {
            row = row.child(
                text(label)
                    .text_size(px(tokens::FONT_SIZE))
                    .text_color(tokens::text().opacity(0.45)),
            );
        }
        row.child(line)
    }
}

/// Props of [`Card`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    /// Card title.
    #[prop(default)]
    pub title: Prop<Option<SharedString>>,
    /// Content shown at the end of the title row.
    #[prop(default)]
    pub extra: Prop<Option<SharedString>>,
    /// Whether to draw the outer border. Default `true`.
    #[prop(default = true)]
    pub bordered: Prop<bool>,
    pub children: Prop<Children>,
}

/// AntD `Card`: a surface with an optional head and body.
#[component]
pub fn Card(props: CardProps) -> impl IntoElement {
    let mut outer = view()
        .bg(tokens::background())
        .rounded(px(tokens::BORDER_RADIUS))
        .overflow_hidden();
    if props.bordered.get() {
        outer = outer.border_1().border_color(tokens::border());
    }

    let head = if props.title.get().is_some() || props.extra.get().is_some() {
        let mut row = view()
            .flex_row()
            .items_center()
            .justify_between()
            .px(px(24.0))
            .py(px(12.0))
            .border_b_1()
            .border_color(tokens::split());
        if let Some(title) = props.title.get() {
            row = row.child(
                text(title)
                    .text_size(px(tokens::FONT_SIZE_LG))
                    .font_weight(FontWeight(600))
                    .text_color(tokens::text()),
            );
        }
        if let Some(extra) = props.extra.get() {
            row = row.child(
                text(extra)
                    .text_size(px(tokens::FONT_SIZE))
                    .text_color(tokens::primary()),
            );
        }
        Some(row)
    } else {
        None
    };

    let body = view().px(px(24.0)).py(px(16.0)).child(props.children);
    match head {
        Some(head) => outer.child(head).child(body),
        None => outer.child(body),
    }
}
