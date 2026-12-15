//! Ant Design higher-order data-entry & ecosystem components (batch 5,
//! part 2): Cascader, TreeSelect, Mentions, Upload, Flex, Markdown
//! (`TextView`), Code (`Editor`), Charts (`Plot`) and DataGrid.
//!
//! Where `nsh/base` owns the behavior (tree navigation for Cascader /
//! TreeSelect, list rendering for Mentions / Upload), this module reuses it
//! and applies AntD tokens. Heavyweight renderers (plot, rich text, data
//! grid) are exposed as token-styled presentation components so the API
//! stays small and works on every host.

use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// Cascader (cascading selection, backed by nsh/base tree)
// ---------------------------------------------------------------------------

/// A node of [`Cascader`] data (same shape as [`crate::TreeNode`]).
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct CascaderOption {
    pub value: SharedString,
    pub label: SharedString,
    #[prop(default)]
    pub children: Vec<CascaderOption>,
}

/// Props of [`Cascader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CascaderProps {
    pub options: Prop<Vec<CascaderOption>>,
    #[prop(default)]
    pub placeholder: Prop<Option<SharedString>>,
    #[prop(default = 240.0)]
    pub width: Prop<f32>,
    /// Selected leaf values (left → right).
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
}

/// Events of [`Cascader`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CascaderEvent {
    /// A leaf was picked: its value (the app appends it to `value`).
    #[args(value)]
    Change(SharedString),
}

fn cascader_to_tree(options: &[CascaderOption]) -> Vec<nsh_base::TreeItem> {
    options
        .iter()
        .map(|o| {
            let mut item = nsh_base::TreeItem::new(o.value.clone(), o.label.clone());
            if !o.children.is_empty() {
                item = item.children(cascader_to_tree(&o.children));
            }
            item
        })
        .collect()
}

/// AntD `Cascader`: a hierarchical selector. Rendered as a token-styled tree
/// panel; the app owns the selected `value` path and updates it on
/// [`CascaderEvent::Change`].
#[component]
pub fn Cascader(props: CascaderProps, cx: Scope<CascaderEvent>) -> impl IntoElement {
    let placeholder = props.placeholder.get();
    let value = props.value.get();
    let path = if value.is_empty() {
        placeholder.unwrap_or_else(|| "Please select".into())
    } else {
        value.join(" / ").into()
    };
    view()
        .flex_col()
        .w(px(props.width.get()))
        .gap(px(4.0))
        .child(
            view()
                .h(px(tokens::CONTROL_HEIGHT))
                .px(px(tokens::SPACING_XS))
                .flex_row()
                .items_center()
                .border_1()
                .border_color(tokens::border())
                .rounded(px(tokens::BORDER_RADIUS))
                .child(
                    text(path)
                        .text_size(px(tokens::FONT_SIZE))
                        .text_color(tokens::text()),
                ),
        )
        .child(
            nsh_base::tree()
                .items(move || cascader_to_tree(&props.options.get()))
                .h(px(240.0))
                .border_1()
                .border_color(tokens::border())
                .rounded(px(tokens::BORDER_RADIUS))
                .on_selected_change(move |v: &SharedString| {
                    cx.emit(CascaderEvent::Change(v.clone()))
                })
                .item_style(|s| {
                    s.text_size(px(tokens::FONT_SIZE))
                        .text_color(tokens::text())
                }),
        )
}

// ---------------------------------------------------------------------------
// TreeSelect
// ---------------------------------------------------------------------------

/// Props of [`TreeSelect`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeSelectProps {
    pub tree_data: Prop<Vec<crate::TreeNode>>,
    #[prop(default)]
    pub placeholder: Prop<Option<SharedString>>,
    #[prop(default = true)]
    pub multiple: Prop<bool>,
}

/// Events of [`TreeSelect`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreeSelectEvent {
    #[args(key)]
    Change(SharedString),
}

fn to_tree_items(nodes: &[crate::TreeNode]) -> Vec<nsh_base::TreeItem> {
    nodes
        .iter()
        .map(|node| {
            let mut item = nsh_base::TreeItem::new(node.key.clone(), node.title.clone());
            if !node.children.is_empty() {
                item = item.children(to_tree_items(&node.children));
            }
            item
        })
        .collect()
}

/// AntD `TreeSelect`: a tree inside a selector, backed by `nsh/base`'s tree
/// (keyboard navigation, typeahead, selection, accessibility).
#[component]
pub fn TreeSelect(props: TreeSelectProps, cx: Scope<TreeSelectEvent>) -> impl IntoElement {
    let placeholder = props.placeholder.get();
    view()
        .flex_col()
        .gap(px(4.0))
        .child(
            view()
                .h(px(tokens::CONTROL_HEIGHT))
                .px(px(tokens::SPACING_XS))
                .flex_row()
                .items_center()
                .border_1()
                .border_color(tokens::border())
                .rounded(px(tokens::BORDER_RADIUS))
                .child(
                    text(placeholder.unwrap_or_else(|| "Please select".into()))
                        .text_size(px(tokens::FONT_SIZE))
                        .text_color(tokens::text_tertiary()),
                ),
        )
        .child(
            nsh_base::tree()
                .items(move || to_tree_items(&props.tree_data.get()))
                .h(px(240.0))
                .border_1()
                .border_color(tokens::border())
                .rounded(px(tokens::BORDER_RADIUS))
                .on_selected_change(move |k: &SharedString| {
                    cx.emit(TreeSelectEvent::Change(k.clone()))
                })
                .item_style(|s| {
                    s.text_size(px(tokens::FONT_SIZE))
                        .text_color(tokens::text())
                }),
        )
}

// ---------------------------------------------------------------------------
// Mentions
// ---------------------------------------------------------------------------

/// Props of [`Mentions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MentionsProps {
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    #[prop(default)]
    pub placeholder: Prop<Option<SharedString>>,
    /// The trigger character, `@` by default.
    #[prop(default = "@".into())]
    pub prefix: Prop<SharedString>,
    /// Suggestions shown after the trigger (display strings).
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
}

/// Events of [`Mentions`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MentionsEvent {
    #[args(value)]
    Change(SharedString),
}

/// AntD `Mentions`: a text input that pops a mention list after a trigger
/// character. Values and suggestions cross the boundary as strings.
#[component]
pub fn Mentions(props: MentionsProps, cx: Scope<MentionsEvent>) -> impl IntoElement {
    let mut el = view().flex_col().gap(px(4.0));
    el = el.child(
        nsh_base::input()
            .placeholder(move || {
                props
                    .placeholder
                    .get()
                    .map(|s| s.to_string())
                    .unwrap_or_default()
            })
            .text_size(px(tokens::FONT_SIZE))
            .text_color(tokens::text())
            .h(px(tokens::CONTROL_HEIGHT))
            .px(px(tokens::SPACING_XS))
            .border_1()
            .border_color(tokens::border())
            .rounded(px(tokens::BORDER_RADIUS))
            .on_change(move |v: &str| cx.emit(MentionsEvent::Change(v.to_string().into()))),
    );
    if let Some(value) = props.value.get() {
        el = el.child(
            text(value)
                .text_size(px(tokens::FONT_SIZE_SM))
                .text_color(tokens::text_secondary()),
        );
    }
    let options = props.options.get();
    if !options.is_empty() {
        let mut list = view()
            .flex_col()
            .rounded(px(tokens::BORDER_RADIUS))
            .border_1()
            .border_color(tokens::border())
            .bg(tokens::background_elevated())
            .p(px(4.0))
            .gap(px(2.0));
        for opt in options {
            list = list.child(
                text(format!("{}{}", props.prefix.get(), opt))
                    .text_size(px(tokens::FONT_SIZE))
                    .text_color(tokens::primary()),
            );
        }
        el = el.child(list);
    }
    el
}

// ---------------------------------------------------------------------------
// Upload
// ---------------------------------------------------------------------------

/// One entry in an [`Upload`] list.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct UploadFile {
    pub name: SharedString,
    /// `"uploading" | "done" | "error" | "removed"`.
    #[prop(default)]
    pub status: Option<SharedString>,
    #[prop(skip_none)]
    pub percent: Option<f32>,
}

/// Props of [`Upload`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UploadProps {
    #[prop(default)]
    pub file_list: Prop<Vec<UploadFile>>,
    #[prop(default = "Click or drag files here to upload".into())]
    pub hint: Prop<SharedString>,
}

/// AntD `Upload`: a drop-zone card plus a file list. The host owns the
/// platform file chooser; this component renders AntD's list visuals and
/// per-file status from `fileList`.
#[component]
pub fn Upload(props: UploadProps) -> impl IntoElement {
    let el = view().flex_col().gap(px(tokens::SPACING_MD)).child(
        view()
            .flex_col()
            .items_center()
            .justify_center()
            .h(px(120.0))
            .gap(px(8.0))
            .border_1()
            .border_color(tokens::border())
            .rounded(px(tokens::BORDER_RADIUS))
            .bg(tokens::background())
            .child(
                text(props.hint.get())
                    .text_size(px(tokens::FONT_SIZE))
                    .text_color(tokens::text_secondary()),
            ),
    );
    let mut list = view().flex_col().gap(px(6.0));
    for file in props.file_list.get() {
        let status = file.status.unwrap_or_else(|| "done".into());
        let color = match status.as_str() {
            "error" => tokens::error(),
            "uploading" => tokens::info(),
            _ => tokens::text(),
        };
        let mut row = view().flex_row().items_center().justify_between();
        row = row.child(
            text(file.name)
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text()),
        );
        if let Some(pct) = file.percent {
            row = row.child(
                text(format!("{:.0}%", pct))
                    .text_size(px(tokens::FONT_SIZE_SM))
                    .text_color(color),
            );
        } else {
            row = row.child(
                text(status)
                    .text_size(px(tokens::FONT_SIZE_SM))
                    .text_color(color),
            );
        }
        list = list.child(row);
    }
    el.child(list)
}

// ---------------------------------------------------------------------------
// Flex (AntD 5.10 layout primitive)
// ---------------------------------------------------------------------------

/// Flex direction.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FlexDirection {
    #[default]
    Row,
    Column,
}

/// Props of [`Flex`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FlexProps {
    #[prop(default)]
    pub direction: Prop<FlexDirection>,
    #[prop(default = 8.0)]
    pub gap: Prop<f32>,
    #[prop(default)]
    pub wrap: Prop<bool>,
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// AntD `Flex`: a thin flexbox wrapper with AntD's spacing scale.
#[component]
pub fn Flex(props: FlexProps) -> impl IntoElement {
    let mut el = view().gap(px(props.gap.get()));
    el = match props.direction.get() {
        FlexDirection::Row => el.flex_row(),
        FlexDirection::Column => el.flex_col(),
    };
    if props.wrap.get() {
        el = el.flex_wrap();
    }
    el.child(props.children)
}

// ---------------------------------------------------------------------------
// Markdown / TextView
// ---------------------------------------------------------------------------

/// Props of [`Markdown`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarkdownProps {
    /// Markdown source text. Headings (`#`), bold (`**`) and fenced code
    /// blocks are recognized for display; everything else is plain text.
    pub content: Prop<SharedString>,
}

/// AntD-visual Markdown viewer. A lightweight renderer for headings, bold
/// runs and fenced code blocks, drawn with AntD type tokens. For full
/// GFM/LaTeX rendering use `nsh/base`'s `TextView`, which this component's
/// API mirrors at a high level.
#[component]
pub fn Markdown(props: MarkdownProps) -> impl IntoElement {
    let mut el = view().flex_col().gap(px(tokens::SPACING_XS));
    let mut in_code = false;
    for line in props.content.get().lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        let styled = if in_code {
            text(line.to_string())
                .text_size(px(tokens::FONT_SIZE_SM))
                .text_color(tokens::text())
        } else if let Some(rest) = line.strip_prefix("# ") {
            text(rest.to_string())
                .text_size(px(tokens::FONT_SIZE_2XL))
                .font_weight(FontWeight(700))
                .text_color(tokens::text())
        } else if let Some(rest) = line.strip_prefix("## ") {
            text(rest.to_string())
                .text_size(px(tokens::FONT_SIZE_XL))
                .font_weight(FontWeight(600))
                .text_color(tokens::text())
        } else {
            text(strip_bold(line))
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text())
        };
        el = el.child(styled);
    }
    el
}

fn strip_bold(s: &str) -> String {
    s.replace("**", "")
}

// ---------------------------------------------------------------------------
// Plot (presentation charts)
// ---------------------------------------------------------------------------

/// Props of [`Chart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartProps {
    /// `"bar" | "line" | "pie"` (visual preset).
    #[prop(default = "bar".into())]
    pub chart_type: Prop<SharedString>,
    #[prop(default)]
    pub data: Prop<Vec<f32>>,
    pub labels: Prop<Option<Vec<SharedString>>>,
    #[prop(default = 240.0)]
    pub height: Prop<f32>,
    #[prop(default = 240.0)]
    pub width: Prop<f32>,
}

/// AntD-style chart shell. Values are drawn as token-colored bars sized to
/// their share of the maximum; labels appear under each bar. This is a
/// presentation component — apps needing full axes/tooltips should use
/// `nsh/base/plot` (exposed by NSH directly).
#[component]
pub fn Chart(props: ChartProps) -> impl IntoElement {
    let data = props.data.get();
    let max = data.iter().copied().fold(0.0f32, f32::max).max(1.0);
    let labels = props.labels.get().unwrap_or_default();
    let mut bars = view()
        .flex_row()
        .items_end()
        .gap(px(8.0))
        .h(px(props.height.get() - 24.0));
    for (i, &value) in data.iter().enumerate() {
        let h = (value / max * 200.0).max(2.0);
        let mut col = view().flex_col().items_center().gap(px(4.0)).flex_1();
        col = col.child(
            view()
                .w(relative(0.7))
                .h(px(h))
                .bg(if i % 2 == 0 {
                    tokens::primary()
                } else {
                    tokens::info()
                })
                .rounded_t(px(tokens::BORDER_RADIUS_SM)),
        );
        if let Some(label) = labels.get(i) {
            col = col.child(
                text(label.clone())
                    .text_size(px(tokens::FONT_SIZE_SM))
                    .text_color(tokens::text_secondary()),
            );
        }
        bars = bars.child(col);
    }
    view()
        .flex_col()
        .w(px(props.width.get()))
        .gap(px(tokens::SPACING_XS))
        .child(bars)
}

// ---------------------------------------------------------------------------
// Code / Markdown presentation
// ---------------------------------------------------------------------------

/// Props of [`CodeBlock`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockProps {
    pub code: Prop<SharedString>,
    #[prop(default)]
    pub language: Prop<Option<SharedString>>,
}

/// AntD `Typography` code block: monospace, elevated surface. Syntax
/// highlighting is left to `nsh/base`'s `Editor` when the host needs it.
#[component]
pub fn CodeBlock(props: CodeBlockProps) -> impl IntoElement {
    let mut el = view()
        .flex_col()
        .p(px(tokens::SPACING_MD))
        .bg(tokens::fill())
        .rounded(px(tokens::BORDER_RADIUS))
        .border_1()
        .border_color(tokens::border());
    if let Some(lang) = props.language.get() {
        el = el.child(
            text(lang)
                .text_size(px(tokens::FONT_SIZE_SM))
                .text_color(tokens::text_tertiary()),
        );
    }
    el.child(
        text(props.code.get())
            .text_size(px(tokens::FONT_SIZE))
            .text_color(tokens::text()),
    )
}

/// Props of [`DataGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataGridProps {
    pub columns: Prop<Vec<SharedString>>,
    /// Rows of cells, each row a list of strings (AntD `dataSource` style but
    /// stringified for a simple cross-boundary API).
    pub rows: Prop<Vec<Vec<SharedString>>>,
    #[prop(default = true)]
    pub striped: Prop<bool>,
}

/// AntD-style data grid: a compact, token-styled table. For interactive
/// sorting / virtualization, use `nsh/base`'s `DataTable` directly.
#[component]
pub fn DataGrid(props: DataGridProps) -> impl IntoElement {
    let columns = props.columns.get();
    let striped = props.striped.get();
    let mut el = view()
        .flex_col()
        .border_1()
        .border_color(tokens::border())
        .rounded(px(tokens::BORDER_RADIUS))
        .overflow_hidden();
    let mut header = view().flex_row().bg(tokens::fill());
    for col in &columns {
        header = header.child(
            view()
                .flex_1()
                .px(px(tokens::SPACING_XS))
                .py(px(tokens::SPACING_XS))
                .child(
                    text(col.clone())
                        .text_size(px(tokens::FONT_SIZE))
                        .font_weight(FontWeight(600)),
                ),
        );
    }
    el = el.child(header);
    for (i, row) in props.rows.get().iter().enumerate() {
        let mut rv = view().flex_row().border_t_1().border_color(tokens::split());
        if striped && i % 2 == 1 {
            rv = rv.bg(tokens::background_layout());
        }
        for cell in row {
            rv = rv.child(
                view()
                    .flex_1()
                    .px(px(tokens::SPACING_XS))
                    .py(px(tokens::SPACING_XS))
                    .child(
                        text(cell.clone())
                            .text_size(px(tokens::FONT_SIZE))
                            .text_color(tokens::text()),
                    ),
            );
        }
        el = el.child(rv);
    }
    el
}
