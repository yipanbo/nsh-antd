//! Ant Design higher-order layout & ecosystem components (batch 5, part 1):
//! ConfigProvider, Grid (Row/Col), Layout (Header/Sider/Content/Footer),
//! Splitter, Transfer, Statistic Countdown.
//!
//! ConfigProvider injects an [`AntdConfig`] through nsh-core's reactive
//! context; descendants read it to override the default AntD primary color.
//! Layout primitives are pure `view`s (NSH has no DOM/CSS grid); platform
//!
//! behavior that exists in `nsh/base` (resizable panels) is reused as-is.

use chrono::{NaiveDate, NaiveDateTime};
use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// ConfigProvider
// ---------------------------------------------------------------------------

/// Design configuration injected by [`ConfigProvider`] and read by context
/// consumers. Colors are stored as raw hex so they can cross the JS boundary
/// as strings while staying `Clone + 'static` for `provide_context`.
#[derive(Debug, Clone, PartialEq)]
pub struct AntdConfig {
    /// `#rrggbb` primary color override; `None` uses the AntD default.
    pub primary: Option<String>,
    /// Global component size.
    pub size: String,
}

impl Default for AntdConfig {
    fn default() -> Self {
        Self {
            primary: None,
            size: "middle".to_string(),
        }
    }
}

/// Resolve a `#rrggbb` string into a light/dark pair. Invalid input falls
/// back to the AntD default primary.
pub fn primary_from_hex(hex: Option<&str>) -> AdaptiveColor {
    let Some(hex) = hex else {
        return tokens::primary();
    };
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return tokens::primary();
    }
    match u32::from_str_radix(hex, 16) {
        Ok(rgb) => AdaptiveColor::rgb(rgb, rgb),
        Err(_) => tokens::primary(),
    }
}

/// The primary color of the nearest [`ConfigProvider`], or the AntD default.
pub fn current_primary() -> AdaptiveColor {
    let cfg = use_context::<AntdConfig>();
    primary_from_hex(cfg.as_ref().and_then(|c| c.primary.as_deref()))
}

/// Props of [`ConfigProvider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConfigProviderProps {
    /// `#rrggbb` primary color applied to descendant components.
    #[prop(default)]
    pub primary: Prop<Option<SharedString>>,
    /// Component size: `"small" | "middle" | "large"`.
    #[prop(default = "middle".into())]
    pub size: Prop<SharedString>,
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// AntD `ConfigProvider`: injects design tokens into its subtree via context.
/// Descendant nsh-antd components read the primary color through
/// [`current_primary`], so one provider re-themes a whole section.
#[component]
pub fn ConfigProvider(props: ConfigProviderProps) -> impl IntoElement {
    let cfg = AntdConfig {
        primary: props.primary.get().map(|s| s.to_string()),
        size: props.size.get().to_string(),
    };
    provide_context(cfg);
    view().child(props.children)
}

// ---------------------------------------------------------------------------
// Grid / Row / Col  (AntD 24-column grid)
// ---------------------------------------------------------------------------

/// AntD `Col` props. `span` (1..24) and `offset` are in grid columns.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColProps {
    #[prop(default = 24.0)]
    pub span: Prop<f32>,
    #[prop(default = 0.0)]
    pub offset: Prop<f32>,
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// AntD `Col`: a fraction of a 24-column row.
#[component]
pub fn Col(props: ColProps) -> impl IntoElement {
    let span = props.span.get().clamp(0.0, 24.0);
    let offset = props.offset.get().clamp(0.0, 24.0);
    let width = span / 24.0;
    let margin = offset / 24.0;
    view()
        .w(relative(width))
        .pl(relative(margin))
        .child(props.children)
}

/// Cross-axis alignment of a [`Row`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RowAlign {
    Top,
    #[default]
    Middle,
    Bottom,
}

/// Justification of a [`Row`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RowJustify {
    Start,
    End,
    Center,
    #[default]
    SpaceBetween,
    SpaceAround,
}

/// Props of [`Row`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RowProps {
    /// Gutter in points (AntD accepts a number for horizontal spacing).
    #[prop(default = 0.0)]
    pub gutter: Prop<f32>,
    #[prop(default)]
    pub align: Prop<RowAlign>,
    #[prop(default)]
    pub justify: Prop<RowJustify>,
    #[prop(default)]
    pub wrap: Prop<bool>,
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// AntD `Row`: a horizontal flex container for [`Col`] children.
#[component]
pub fn Row(props: RowProps) -> impl IntoElement {
    let mut row = view().flex_row().gap(px(props.gutter.get()));
    row = match props.align.get() {
        RowAlign::Top => row.items_start(),
        RowAlign::Middle => row.items_center(),
        RowAlign::Bottom => row.items_end(),
    };
    row = match props.justify.get() {
        RowJustify::Start => row.justify_start(),
        RowJustify::End => row.justify_end(),
        RowJustify::Center => row.justify_center(),
        RowJustify::SpaceBetween => row.justify_between(),
        RowJustify::SpaceAround => row.justify_around(),
    };
    if props.wrap.get() {
        row = row.flex_wrap();
    }
    row.child(props.children)
}

// ---------------------------------------------------------------------------
// Layout / Header / Sider / Content / Footer
// ---------------------------------------------------------------------------

/// Props of [`Layout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LayoutProps {
    /// Give the root the AntD layout background.
    #[prop(default = true)]
    pub background: Prop<bool>,
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// AntD `Layout`: a vertical flex container. Use `Sce` with `Header`/`Sider`/
/// `Content`/`Footer` children to build the classic admin shell.
#[component]
pub fn Layout(props: LayoutProps) -> impl IntoElement {
    let mut el = view().flex_col().flex_1().min_h(px(0.0));
    if props.background.get() {
        el = el.bg(tokens::background_layout());
    }
    el.child(props.children)
}

/// Props of [`Header`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HeaderProps {
    #[prop(default = 64.0)]
    pub height: Prop<f32>,
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// AntD `Header`: a fixed-height top bar.
#[component]
pub fn Header(props: HeaderProps) -> impl IntoElement {
    view()
        .h(px(props.height.get()))
        .flex_row()
        .items_center()
        .px(px(tokens::SPACING_LG as f32))
        .bg(tokens::background())
        .border_b_1()
        .border_color(tokens::border())
        .child(props.children)
}

/// Props of [`Sider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SiderProps {
    #[prop(default = 200.0)]
    pub width: Prop<f32>,
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// AntD `Sider`: a fixed-width side rail. Place it next to a `Content` in a
/// horizontal `view().flex_row()` inside a `Layout`.
#[component]
pub fn Sider(props: SiderProps) -> impl IntoElement {
    view()
        .w(px(props.width.get()))
        .flex_col()
        .bg(tokens::background())
        .border_r_1()
        .border_color(tokens::border())
        .child(props.children)
}

/// Props of [`Content`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContentProps {
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// AntD `Content`: the flexible main region.
#[component]
pub fn Content(props: ContentProps) -> impl IntoElement {
    view()
        .flex_1()
        .min_h(px(0.0))
        .p(px(tokens::SPACING_LG as f32))
        .child(props.children)
}

/// Props of [`Footer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FooterProps {
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// AntD `Footer`: a bottom bar.
#[component]
pub fn Footer(props: FooterProps) -> impl IntoElement {
    view()
        .py(px(tokens::SPACING_MD))
        .px(px(tokens::SPACING_LG as f32))
        .text_center()
        .text_color(tokens::text_secondary())
        .child(props.children)
}

// ---------------------------------------------------------------------------
// Splitter (backed by nsh/base resizable panels)
// ---------------------------------------------------------------------------

/// Props of a [`Splitter`] pane.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SplitterPaneProps {
    /// Initial size in points.
    #[prop(default)]
    pub size: Prop<Option<f32>>,
    #[prop(default = 100.0)]
    pub min: Prop<f32>,
    /// Keep this pane's size when the group resizes.
    #[prop(default)]
    pub fixed: Prop<bool>,
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// AntD `Splitter.Panel`: a resizable pane. Use as a direct child of
/// [`Splitter`].
#[component]
pub fn SplitterPane(props: SplitterPaneProps) -> impl IntoElement {
    let size = props.size.get().map(px);
    nsh_base::resizable_panel()
        .size(size)
        .min_size(px(props.min.get()))
        .fixed(props.fixed)
        .p(px(tokens::SPACING_MD))
        .bg(tokens::background())
        .child(props.children)
}

/// Props of [`Splitter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SplitterProps {
    #[prop(default)]
    pub vertical: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// AntD `Splitter`: draggable dividers between panes. Backed by `nsh/base`'s
/// resizable panel group (pointer drag, touch, screen-reader adjustable).
#[component]
pub fn Splitter(props: SplitterProps) -> impl IntoElement {
    let group = if props.vertical.get() {
        nsh_base::v_resizable()
    } else {
        nsh_base::h_resizable()
    };
    group
        .disabled(props.disabled)
        .handle_style(|s| s.bg(tokens::border()))
        .handle_thumb_style(|s| s.bg(tokens::text_tertiary()).rounded_full().opacity(0.0))
        .h(px(320.0))
        .border_1()
        .border_color(tokens::border())
        .rounded(px(tokens::BORDER_RADIUS))
        .child(props.children)
}

// ---------------------------------------------------------------------------
// Transfer
// ---------------------------------------------------------------------------

/// One item in a [`Transfer`] list.
#[derive(Debug, Clone, PartialEq, Eq, JsObject)]
pub struct TransferItem {
    pub key: String,
    pub title: String,
    #[prop(skip_none)]
    pub description: Option<String>,
}

/// Props of [`Transfer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TransferProps {
    pub data_source: Prop<Vec<TransferItem>>,
    /// Keys currently in the right-hand (selected) list.
    #[prop(default)]
    pub target_keys: Prop<Vec<String>>,
    pub titles: Prop<Option<Vec<String>>>,
}

fn render_transfer_column(title: &str, items: &[TransferItem], selected: bool) -> impl IntoElement {
    let mut col = view()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(200.0))
        .border_1()
        .border_color(tokens::border())
        .rounded(px(tokens::BORDER_RADIUS))
        .overflow_hidden();
    let head = view()
        .px(px(tokens::SPACING_MD))
        .py(px(tokens::SPACING_XS))
        .bg(tokens::fill())
        .border_b_1()
        .border_color(tokens::split())
        .child(
            text(title.to_string())
                .text_size(px(tokens::FONT_SIZE))
                .font_weight(FontWeight(600)),
        );
    col = col.child(head);
    let list = view().flex_col().p(px(tokens::SPACING_XS)).gap(px(4.0));
    let mut list = list;
    for item in items {
        list = list.child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(tokens::SPACING_XS))
                .py(px(6.0))
                .rounded(px(tokens::BORDER_RADIUS_SM))
                .bg(if selected {
                    tokens::primary_tint()
                } else {
                    AdaptiveColor::TRANSPARENT
                })
                .child(text(item.title.clone()).text_size(px(tokens::FONT_SIZE))),
        );
    }
    col.child(list)
}

/// AntD `Transfer`: a dual-list selection box. This is a presentational view —
/// the app owns `targetKeys` and updates it from its own move buttons; item
/// rows reuse the same tokens as the rest of the library.
#[component]
pub fn Transfer(props: TransferProps) -> impl IntoElement {
    let ds = props.data_source.get();
    let targets = props.target_keys.get();
    let is_target = move |k: &str| targets.iter().any(|t| t == k);
    let (left, right): (Vec<_>, Vec<_>) =
        ds.iter().cloned().partition(|item| !is_target(&item.key));

    let titles = props
        .titles
        .get()
        .unwrap_or_else(|| vec!["Source".to_string(), "Target".to_string()]);
    let l_title = titles.first().cloned().unwrap_or_else(|| "Source".into());
    let r_title = titles.get(1).cloned().unwrap_or_else(|| "Target".into());

    view()
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACING_MD))
        .child(render_transfer_column(&l_title, &left, false))
        .child(
            view()
                .flex_col()
                .gap(px(tokens::SPACING_XS))
                .child(nsh_base::button().child(text(">")))
                .child(nsh_base::button().child(text("<"))),
        )
        .child(render_transfer_column(&r_title, &right, true))
}

// ---------------------------------------------------------------------------
// Statistic Countdown
// ---------------------------------------------------------------------------

/// Props of [`StatisticCountdown`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatisticCountdownProps {
    /// Target time as an ISO-8601 string (AntD uses dayjs; ISO keeps the
    /// Rust/TSX boundary simple).
    pub value: Prop<SharedString>,
    #[prop(default)]
    pub title: Prop<Option<SharedString>>,
}

/// AntD `Statistic.Countdown`: displays the time left until an ISO timestamp.
/// The value is computed once when the view is built; apps that tick should
/// drive a signal and rebuild this component.
/// Format the interval between now and an ISO timestamp as `DD:HH:mm:ss`.
fn countdown_label(target: &str) -> String {
    let s = target.trim();
    let parsed = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M"))
        .or_else(|_| {
            NaiveDate::parse_from_str(s, "%Y-%m-%d").map(|d| d.and_hms_opt(0, 0, 0).unwrap())
        });
    let Ok(target) = parsed else {
        return "--:--:--:--".to_string();
    };
    let now = chrono::Local::now().naive_local();
    let secs = (target - now).num_seconds().max(0);
    let days = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let minutes = (secs % 3600) / 60;
    let seconds = secs % 60;
    format!("{days:02}:{hours:02}:{minutes:02}:{seconds:02}")
}

#[component]
pub fn StatisticCountdown(props: StatisticCountdownProps) -> impl IntoElement {
    let label = countdown_label(&props.value.get());
    let mut el = view().flex_col().gap(px(4.0));
    if let Some(title) = props.title.get() {
        el = el.child(
            text(title)
                .text_size(px(tokens::FONT_SIZE_SM))
                .text_color(tokens::text_secondary()),
        );
    }
    el.child(
        text(label)
            .text_size(px(tokens::FONT_SIZE_2XL))
            .font_weight(FontWeight(600))
            .text_color(tokens::text()),
    )
}
