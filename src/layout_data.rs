//! Ant Design data-display components implemented with plain `view`/`text`
//! layout and Ant Design tokens: Table, Descriptions, List, Timeline, Comment,
//! Segmented, QRCode.
//!
//! These have no behavioral layer in `nsh/base` (or AntD's behavior is pure
//! layout), so the visual structure lives here directly.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// Table
// ---------------------------------------------------------------------------

/// A column of [`Table`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TableColumn {
    pub title: SharedString,
    pub data_index: SharedString,
    #[prop(default = 120.0)]
    pub width: f32,
}

/// A row of [`Table`]: `values` are in the same order as the columns.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TableRow {
    pub key: SharedString,
    pub values: Vec<SharedString>,
}

/// Props of [`Table`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableProps {
    pub columns: Prop<Vec<TableColumn>>,
    pub data_source: Prop<Vec<TableRow>>,
    #[prop(default)]
    pub bordered: Prop<bool>,
}

#[component]
pub fn Table(props: TableProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let columns = props.columns.get();
    let rows = props.data_source.get();
    let bordered = props.bordered.get();
    let border = if bordered { px(1.0) } else { px(0.0) };
    let border_color = if bordered {
        tokens::border()
    } else {
        AdaptiveColor::TRANSPARENT
    };

    view()
        .flex_col()
        .w_full()
        .border(border)
        .border_color(border_color)
        .rounded_md()
        .overflow_hidden()
        // header
        .child({
            let mut header = view()
                .flex_row()
                .bg(tokens::fill())
                .border_b(px(1.0))
                .border_color(tokens::border());
            for col in &columns {
                header = header.child(
                    view()
                        .w(px(col.width))
                        .px(px(16.0))
                        .py(px(10.0))
                        .text_size(px(tokens::FONT_SIZE))
                        .text_color(tokens::text())
                        .child(nsh_core::element::text(col.title.clone())),
                );
            }
            header
        })
        .child({
            let mut body = view().flex_col();
            for (i, row) in rows.iter().enumerate() {
                let striped = i % 2 == 1;
                let mut line = view().flex_row().min_h(px(40.0));
                if striped {
                    line = line.bg(tokens::background());
                }
                for (j, value) in row.values.iter().enumerate() {
                    let width = columns.get(j).map(|c| c.width).unwrap_or(120.0);
                    line = line.child(
                        view()
                            .w(px(width))
                            .px(px(16.0))
                            .py(px(10.0))
                            .text_size(px(tokens::FONT_SIZE))
                            .text_color(tokens::text())
                            .child(nsh_core::element::text(value.clone())),
                    );
                }
                body = body.child(line);
            }
            body
        })
}

// ---------------------------------------------------------------------------
// Descriptions
// ---------------------------------------------------------------------------

/// One item of [`Descriptions`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct DescriptionsItem {
    pub label: SharedString,
    pub value: SharedString,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionsProps {
    pub items: Prop<Vec<DescriptionsItem>>,
    /// Items per row (AntD `column`).
    #[prop(default = 3)]
    pub column: Prop<u32>,
}

#[component]
pub fn Descriptions(props: DescriptionsProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let items = props.items.get();
    let per_row = props.column.get().max(1) as usize;
    let mut table = view()
        .flex_col()
        .w_full()
        .border(px(1.0))
        .border_color(tokens::border())
        .rounded_md();
    for chunk in items.chunks(per_row) {
        let mut row = view()
            .flex_row()
            .border_b(px(1.0))
            .border_color(tokens::border());
        for item in chunk {
            row = row
                .child(
                    view()
                        .flex_1()
                        .flex_row()
                        .min_w(px(160.0))
                        .border_r(px(1.0))
                        .border_color(tokens::border()),
                )
                .child(
                    view()
                        .w(px(100.0))
                        .px(px(12.0))
                        .py(px(8.0))
                        .bg(tokens::fill())
                        .text_size(px(tokens::FONT_SIZE))
                        .text_color(tokens::text_secondary())
                        .child(nsh_core::element::text(item.label.clone())),
                )
                .child(
                    view()
                        .flex_1()
                        .px(px(12.0))
                        .py(px(8.0))
                        .text_size(px(tokens::FONT_SIZE))
                        .text_color(tokens::text())
                        .child(nsh_core::element::text(item.value.clone())),
                );
        }
        table = table.child(row);
    }
    table
}

// ---------------------------------------------------------------------------
// Timeline
// ---------------------------------------------------------------------------

/// One item of [`Timeline`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TimelineItem {
    pub label: SharedString,
    #[prop(skip_none)]
    pub color: Option<SharedString>,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimelineProps {
    pub items: Prop<Vec<TimelineItem>>,
}

#[component]
pub fn Timeline(props: TimelineProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let items = props.items.get();
    let mut col = view().flex_col().gap(px(0.0));
    for (i, item) in items.iter().enumerate() {
        let last = i + 1 == items.len();
        let mut row = view().flex_row().min_h(px(48.0));
        // rail: dot + connecting line
        row = row.child(
            view()
                .w(px(24.0))
                .flex_col()
                .items_center()
                .child(
                    view()
                        .size(px(10.0))
                        .rounded_full()
                        .bg(tokens::primary())
                        .mt(px(6.0)),
                )
                .child({
                    let line = view().w(px(2.0)).flex_1().bg(tokens::border());
                    if last { line.opacity(0.0) } else { line }
                }),
        );
        row = row.child(
            view()
                .flex_1()
                .pl(px(12.0))
                .pb(px(16.0))
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text())
                .child(nsh_core::element::text(item.label.clone())),
        );
        col = col.child(row);
    }
    col
}

// ---------------------------------------------------------------------------
// List
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ListItem {
    pub title: SharedString,
    #[prop(skip_none)]
    pub description: Option<SharedString>,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListProps {
    pub data_source: Prop<Vec<ListItem>>,
    #[prop(default)]
    pub bordered: Prop<bool>,
}

#[component]
pub fn List(props: ListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let items = props.data_source.get();
    let bordered = props.bordered.get();
    let mut col = view().flex_col().w_full().rounded_md();
    if bordered {
        col = col.border(px(1.0)).border_color(tokens::border());
    }
    for (i, item) in items.iter().enumerate() {
        let mut row = view().flex_col().px(px(16.0)).py(px(12.0));
        if i + 1 < items.len() {
            row = row.border_b(px(1.0)).border_color(tokens::split());
        }
        row = row.child(
            view()
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text())
                .child(nsh_core::element::text(item.title.clone())),
        );
        if let Some(desc) = item.description.clone() {
            row = row.child(
                view()
                    .mt(px(4.0))
                    .text_size(px(12.0))
                    .text_color(tokens::text_secondary())
                    .child(nsh_core::element::text(desc)),
            );
        }
        col = col.child(row);
    }
    col
}

// ---------------------------------------------------------------------------
// Comment
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommentProps {
    pub author: Prop<SharedString>,
    pub content: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[component]
pub fn Comment(props: CommentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .flex_row()
        .gap(px(12.0))
        .child(
            view()
                .size(px(40.0))
                .rounded_full()
                .bg(tokens::primary_tint())
                .items_center()
                .justify_center()
                .text_color(tokens::primary())
                .child({
                    let author = props.author.get();
                    let initial: String = author.chars().take(1).collect();
                    nsh_core::element::text(initial.to_uppercase())
                }),
        )
        .child(
            view()
                .flex_1()
                .flex_col()
                .child(
                    view()
                        .text_size(px(12.0))
                        .text_color(tokens::text_secondary())
                        .child(nsh_core::element::text(move || props.author.get())),
                )
                .child(
                    view()
                        .mt(px(4.0))
                        .p(px(12.0))
                        .bg(tokens::fill())
                        .rounded_md()
                        .text_size(px(tokens::FONT_SIZE))
                        .text_color(tokens::text())
                        .child(nsh_core::element::text(move || props.content.get())),
                )
                .child(props.children),
        )
}

// ---------------------------------------------------------------------------
// Segmented
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedProps {
    pub options: Prop<Vec<SharedString>>,
    #[prop(default = 0)]
    pub value: Prop<usize>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum SegmentedEvent {
    #[args(index)]
    Change(usize),
}

#[component]
pub fn Segmented(props: SegmentedProps, cx: Scope<SegmentedEvent>) -> impl IntoElement {
    let options = props.options.get();
    let selected = props.value.get();
    let mut row = view()
        .flex_row()
        .p(px(3.0))
        .bg(tokens::fill())
        .rounded_md()
        .gap(px(2.0));
    for (i, option) in options.iter().enumerate() {
        let active = i == selected;
        let label = option.clone();
        let mut seg = view()
            .px(px(12.0))
            .py(px(5.0))
            .rounded(px(4.0))
            .text_size(px(tokens::FONT_SIZE))
            .on_press(move |_: &()| cx.emit(SegmentedEvent::Change(i)));
        seg = if active {
            seg.bg(tokens::background_elevated())
                .text_color(tokens::primary())
        } else {
            seg.text_color(tokens::text_secondary())
        };
        row = row.child(seg.child(nsh_core::element::text(label)));
    }
    row
}

// ---------------------------------------------------------------------------
// QRCode
// ---------------------------------------------------------------------------

/// Error-correction level of a [`QRCode`] (AntD `errorLevel`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QRErrorLevel {
    /// ~7% recovery.
    L,
    /// ~15% recovery (QR default).
    #[default]
    M,
    /// ~25% recovery.
    Q,
    /// ~30% recovery.
    H,
}

impl QRErrorLevel {
    fn to_ec(self) -> qrcode::EcLevel {
        match self {
            Self::L => qrcode::EcLevel::L,
            Self::M => qrcode::EcLevel::M,
            Self::Q => qrcode::EcLevel::Q,
            Self::H => qrcode::EcLevel::H,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct QRCodeProps {
    /// Value to encode (a URL, text, etc.).
    pub value: Prop<SharedString>,
    /// Size in points (AntD default 160).
    #[prop(default = 160.0)]
    pub size: Prop<f32>,
    /// Error-correction level (default `M`).
    #[prop(default)]
    pub error_level: Prop<QRErrorLevel>,
    /// Include the 4-module quiet zone (default `true`, required by spec).
    #[prop(default = true)]
    pub include_margin: Prop<bool>,
}

/// A real QR code, encoded with the `qrcode` crate. The matrix is rendered as
/// a grid of themed black/white modules; a 4-module quiet zone is added unless
/// disabled. Any encoding failure falls back to a blank framed square.
#[component]
pub fn QRCode(props: QRCodeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let size = props.size.get();
    let value = props.value.get();
    let white = AdaptiveColor::rgb(0xffffff, 0xffffff);
    let black = AdaptiveColor::rgb(0x000000, 0x000000);

    let code = qrcode::QrCode::with_error_correction_level(
        value.as_bytes(),
        props.error_level.get().to_ec(),
    );
    let (modules, cells): (usize, Vec<bool>) = match code {
        Ok(c) => {
            let colors = c.to_colors();
            let n = (colors.len() as f64).sqrt().round() as usize;
            (
                n,
                colors
                    .into_iter()
                    .map(|x| x == qrcode::Color::Dark)
                    .collect(),
            )
        }
        Err(_) => (0, Vec::new()),
    };

    let margin = if props.include_margin.get() {
        4usize
    } else {
        0
    };
    let side = modules + margin * 2;
    let cell = if side > 0 { size / side as f32 } else { size };

    let mut grid = view().flex_col().bg(white);
    for row in 0..side {
        let mut line = view().flex_row();
        for col in 0..side {
            let mr = row as isize - margin as isize;
            let mc = col as isize - margin as isize;
            let dark = if modules > 0 && mr >= 0 && mc >= 0 {
                let (mr, mc) = (mr as usize, mc as usize);
                cells.get(mr * modules + mc).copied().unwrap_or(false)
            } else {
                false
            };
            line = line.child(view().size(px(cell)).bg(if dark { black } else { white }));
        }
        grid = grid.child(line);
    }
    view().p(px(8.0)).bg(white).rounded_md().child(grid)
}

// ---------------------------------------------------------------------------
// Image
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageProps {
    /// Image URL, `asset:` URI or `data:` URI.
    pub src: Prop<SharedString>,
    #[prop(default = 200.0)]
    pub width: Prop<f32>,
    #[prop(default = 150.0)]
    pub height: Prop<f32>,
    #[prop(default = 6.0)]
    pub radius: Prop<f32>,
    /// Alternative text for screen readers.
    pub alt: Prop<Option<SharedString>>,
}

#[component]
pub fn Image(props: ImageProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let src = props.src.get();
    nsh_core::element::image(move || ImageSrc::from(src.clone()))
        .w(px(props.width.get()))
        .h(px(props.height.get()))
        .rounded(px(props.radius.get()))
        .bg(tokens::fill())
}
