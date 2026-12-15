//! Navigation and feedback components rendered with plain views (batch 4).
//!
//! These are AntD patterns that have no dedicated widget in `nsh/base`
//! (no DOM/CSS background-image concept in NSH), so they are laid out with
//! `view` + `text` and the AntD token palette.

use nsh_core::prelude::*;

use crate::tokens;

fn tone_color(tone: &str) -> AdaptiveColor {
    match tone {
        "success" => tokens::success(),
        "warning" => tokens::warning(),
        "error" => tokens::error(),
        "info" => tokens::info(),
        _ => tokens::primary(),
    }
}

fn tone_glyph(tone: &str) -> &'static str {
    match tone {
        "success" => "✓",
        "warning" => "!",
        "error" => "×",
        "info" => "i",
        _ => "i",
    }
}

// ---------------------------------------------------------------------------
// Breadcrumb
// ---------------------------------------------------------------------------

/// One crumb of [`Breadcrumb`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct BreadcrumbItem {
    pub title: SharedString,
    #[prop(default)]
    pub href: Option<SharedString>,
}

/// Props of [`Breadcrumb`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbProps {
    pub items: Prop<Vec<BreadcrumbItem>>,
    #[prop(default = "/".into())]
    pub separator: Prop<SharedString>,
}

#[component]
pub fn Breadcrumb(props: BreadcrumbProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let items = props.items.get();
    let separator = props.separator.get();
    let last = items.len().saturating_sub(1);
    let mut row = view().flex_row().items_center().gap(px(8.0));
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            row = row.child(
                text(separator.clone())
                    .text_size(px(12.0))
                    .text_color(tokens::text_tertiary()),
            );
        }
        let is_last = i == last;
        row = row.child(
            text(item.title.clone())
                .text_size(px(tokens::FONT_SIZE))
                .text_color(if is_last {
                    tokens::text()
                } else {
                    tokens::text_secondary()
                }),
        );
    }
    row
}

// ---------------------------------------------------------------------------
// Steps
// ---------------------------------------------------------------------------

/// One step of [`Steps`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct StepItem {
    pub title: SharedString,
    #[prop(default)]
    pub description: Option<SharedString>,
}

/// Layout of [`Steps`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StepsDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// Props of [`Steps`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepsProps {
    pub items: Prop<Vec<StepItem>>,
    #[prop(default = 0)]
    pub current: Prop<u32>,
    #[prop(default)]
    pub direction: Prop<StepsDirection>,
}

#[component]
pub fn Steps(props: StepsProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let items = props.items.get();
    let current = props.current.get() as usize;
    let vertical = props.direction.get() == StepsDirection::Vertical;
    let mut root = if vertical {
        view().flex_col().gap(px(16.0))
    } else {
        view().flex_row().items_center().gap(px(8.0))
    };
    for (i, item) in items.iter().enumerate() {
        let (dot_bg, dot_fg) = if i < current {
            (tokens::primary(), tokens::text_on_fill())
        } else if i == current {
            (tokens::primary().opacity(0.1), tokens::primary())
        } else {
            (tokens::fill(), tokens::text_tertiary())
        };
        let mut col = view().flex_col().gap(px(6.0));
        if vertical {
            col = col.flex_row().items_center().gap(px(12.0));
        } else {
            col = col.flex_1().items_center();
        }
        col = col.child(
            view()
                .size(px(28.0))
                .rounded_full()
                .bg(dot_bg)
                .items_center()
                .justify_center()
                .child(
                    text(if i < current {
                        SharedString::from("✓")
                    } else {
                        SharedString::from((i + 1).to_string())
                    })
                    .text_size(px(13.0))
                    .text_color(dot_fg),
                ),
        );
        let mut body = view().flex_col().gap(px(2.0));
        body = body.child(
            text(item.title.clone())
                .text_size(px(tokens::FONT_SIZE))
                .text_color(if i == current {
                    tokens::text()
                } else {
                    tokens::text_secondary()
                }),
        );
        if let Some(desc) = item.description.clone() {
            body = body.child(
                text(desc)
                    .text_size(px(tokens::FONT_SIZE_SM))
                    .text_color(tokens::text_tertiary()),
            );
        }
        col = col.child(body);
        root = root.child(col);
    }
    root
}

// ---------------------------------------------------------------------------
// Skeleton
// ---------------------------------------------------------------------------

/// Props of [`Skeleton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkeletonProps {
    #[prop(default = 3)]
    pub rows: Prop<u32>,
    #[prop(default = true)]
    pub avatar: Prop<bool>,
    #[prop(default = 14.0)]
    pub row_height: Prop<f32>,
}

#[component]
pub fn Skeleton(props: SkeletonProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let shimmer = tokens::fill();
    let mut root = view().flex_col().gap(px(12.0));
    if props.avatar.get() {
        root = root.child(view().size(px(40.0)).rounded_full().bg(shimmer));
    }
    for _ in 0..props.rows.get() {
        root = root.child(
            view()
                .h(px(props.row_height.get()))
                .w(px(f32::MAX))
                .rounded_md()
                .bg(shimmer),
        );
    }
    root
}

// ---------------------------------------------------------------------------
// Message / Notification
// ---------------------------------------------------------------------------

/// Tone of a [`Message`] or [`Notification`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NoticeTone {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl NoticeTone {
    fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// Props of [`Message`] (AntD's top-centered message bar).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageProps {
    pub content: Prop<SharedString>,
    #[prop(default)]
    pub tone: Prop<NoticeTone>,
    #[prop(default = true)]
    pub show_icon: Prop<bool>,
}

#[component]
pub fn Message(props: MessageProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let tone = props.tone.get().as_str();
    let color = tone_color(tone);
    let mut row = view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .px(px(16.0))
        .py(px(10.0))
        .bg(tokens::background_elevated())
        .border(px(1.0))
        .border_color(tokens::border())
        .rounded_md()
        .shadow_lg();
    if props.show_icon.get() {
        row = row.child(
            view()
                .size(px(18.0))
                .rounded_full()
                .bg(color.opacity(0.12))
                .items_center()
                .justify_center()
                .child(text(tone_glyph(tone)).text_size(px(12.0)).text_color(color)),
        );
    }
    row.child(
        text(props.content.get())
            .text_size(px(tokens::FONT_SIZE))
            .text_color(tokens::text()),
    )
}

/// Props of [`Notification`] (AntD's corner notification card).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NotificationProps {
    pub title: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<Option<SharedString>>,
    #[prop(default)]
    pub tone: Prop<NoticeTone>,
    #[prop(default = 320.0)]
    pub width: Prop<f32>,
}

/// Events of [`Notification`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NotificationEvent {
    Close,
}

#[component]
pub fn Notification(props: NotificationProps, cx: Scope<NotificationEvent>) -> impl IntoElement {
    let tone = props.tone.get().as_str();
    let color = tone_color(tone);
    let mut card = view()
        .flex_col()
        .gap(px(6.0))
        .w(px(props.width.get()))
        .p(px(16.0))
        .bg(tokens::background_elevated())
        .border(px(1.0))
        .border_color(tokens::border())
        .rounded_lg()
        .shadow_lg();
    let mut head = view().flex_row().items_center().gap(px(8.0));
    head = head.child(
        view()
            .size(px(20.0))
            .rounded_full()
            .bg(color.opacity(0.12))
            .items_center()
            .justify_center()
            .child(text(tone_glyph(tone)).text_size(px(13.0)).text_color(color)),
    );
    head = head.child(
        view()
            .flex_1()
            .text_size(px(14.0))
            .font_weight(FontWeight(600))
            .text_color(tokens::text())
            .child(text(props.title.get())),
    );
    head = head.child(
        nsh_base::button()
            .on_press(move |_: &()| cx.emit(NotificationEvent::Close))
            .child(
                text("×")
                    .text_size(px(14.0))
                    .text_color(tokens::text_tertiary()),
            ),
    );
    card = card.child(head);
    if let Some(desc) = props.description.get() {
        card = card.child(
            text(desc)
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text_secondary()),
        );
    }
    card
}

// ---------------------------------------------------------------------------
// Anchor
// ---------------------------------------------------------------------------

/// One link of [`Anchor`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AnchorLink {
    pub key: SharedString,
    pub title: SharedString,
    #[prop(default)]
    pub href: Option<SharedString>,
}

/// Props of [`Anchor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AnchorProps {
    pub links: Prop<Vec<AnchorLink>>,
    #[prop(default)]
    pub active_key: Prop<Option<SharedString>>,
}

/// Events of [`Anchor`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AnchorEvent {
    #[args(key)]
    Click(SharedString),
}

#[component]
pub fn Anchor(props: AnchorProps, cx: Scope<AnchorEvent>) -> impl IntoElement {
    let links = props.links.get();
    let active = props.active_key.get();
    let mut col = view()
        .flex_col()
        .gap(px(4.0))
        .border_l(px(1.0))
        .border_color(tokens::border());
    for link in links.iter() {
        let key = link.key.clone();
        let selected = link.key == active.clone().unwrap_or_default();
        col = col.child(
            view()
                .px(px(12.0))
                .py(px(6.0))
                .border_l(if selected { px(2.0) } else { px(0.0) })
                .border_color(if selected {
                    tokens::primary()
                } else {
                    AdaptiveColor::TRANSPARENT
                })
                .on_press(move |_: &()| cx.emit(AnchorEvent::Click(key.clone())))
                .child(
                    text(link.title.clone())
                        .text_size(px(tokens::FONT_SIZE))
                        .text_color(if selected {
                            tokens::primary()
                        } else {
                            tokens::text_secondary()
                        }),
                ),
        );
    }
    col
}

// ---------------------------------------------------------------------------
// Watermark
// ---------------------------------------------------------------------------

/// Props of [`Watermark`]. A tiled text watermark drawn as a view overlay.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WatermarkProps {
    pub content: Prop<SharedString>,
    #[prop(default = 4)]
    pub rows: Prop<u32>,
    #[prop(default = 6)]
    pub cols: Prop<u32>,
    #[prop(default = 0.06)]
    pub opacity: Prop<f32>,
    pub children: Prop<Children>,
}

#[component]
pub fn Watermark(props: WatermarkProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let content = props.content.get();
    let opacity = props.opacity.get();
    let mut overlay = view()
        .absolute()
        .inset(px(0.0))
        .flex_col()
        .justify_between();
    for _ in 0..props.rows.get() {
        let mut row = view().flex_row().justify_between();
        for _ in 0..props.cols.get() {
            row = row.child(
                text(content.clone())
                    .text_size(px(12.0))
                    .text_color(tokens::text().opacity(opacity)),
            );
        }
        overlay = overlay.child(row);
    }
    view().relative().child(props.children).child(overlay)
}

// ---------------------------------------------------------------------------
// Affix / FloatButton
// ---------------------------------------------------------------------------

/// Props of [`Affix`] (pins its content to a corner of its container).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AffixProps {
    #[prop(default = 16.0)]
    pub offset: Prop<f32>,
    pub children: Prop<Children>,
}

#[component]
pub fn Affix(props: AffixProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .absolute()
        .top(px(props.offset.get()))
        .right(px(props.offset.get()))
        .child(props.children)
}

/// Events of [`FloatButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FloatButtonEvent {
    Press,
}

/// Props of [`FloatButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FloatButtonProps {
    pub label: Prop<SharedString>,
}

#[component]
pub fn FloatButton(props: FloatButtonProps, cx: Scope<FloatButtonEvent>) -> impl IntoElement {
    view()
        .absolute()
        .bottom(px(24.0))
        .right(px(24.0))
        .size(px(48.0))
        .rounded_full()
        .bg(tokens::primary())
        .items_center()
        .justify_center()
        .shadow_lg()
        .on_press(move |_: &()| cx.emit(FloatButtonEvent::Press))
        .child(
            text(props.label.get())
                .text_size(px(18.0))
                .text_color(tokens::text_on_fill()),
        )
}

// ---------------------------------------------------------------------------
// Tour
// ---------------------------------------------------------------------------

/// One step of a [`Tour`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TourStep {
    pub title: SharedString,
    pub description: SharedString,
}

/// Props of [`Tour`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TourProps {
    pub steps: Prop<Vec<TourStep>>,
    #[prop(default = 0)]
    pub current: Prop<u32>,
    #[prop(default = 300.0)]
    pub width: Prop<f32>,
}

/// Events of [`Tour`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TourEvent {
    #[args(step)]
    Change(u32),
    Finish,
}

#[component]
pub fn Tour(props: TourProps, cx: Scope<TourEvent>) -> impl IntoElement {
    let steps = props.steps.get();
    let current = props.current.get() as usize;
    if current >= steps.len() {
        return view();
    }
    let step = &steps[current];
    view()
        .w(px(props.width.get()))
        .flex_col()
        .gap(px(12.0))
        .p(px(16.0))
        .bg(tokens::background_elevated())
        .border(px(1.0))
        .border_color(tokens::border())
        .rounded_lg()
        .shadow_lg()
        .child(
            text(step.title.clone())
                .text_size(px(15.0))
                .font_weight(FontWeight(600))
                .text_color(tokens::text()),
        )
        .child(
            text(step.description.clone())
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text_secondary()),
        )
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .child(
                    text(format!("{}/{}", current + 1, steps.len()))
                        .text_size(px(tokens::FONT_SIZE_SM))
                        .text_color(tokens::text_tertiary()),
                )
                .child(
                    nsh_base::button()
                        .on_press(move |_: &()| {
                            if current + 1 >= steps.len() {
                                cx.emit(TourEvent::Finish);
                            } else {
                                cx.emit(TourEvent::Change((current + 1) as u32));
                            }
                        })
                        .px(px(12.0))
                        .py(px(6.0))
                        .bg(tokens::primary())
                        .text_color(tokens::text_on_fill())
                        .rounded_md()
                        .child(text("Next").text_size(px(tokens::FONT_SIZE))),
                ),
        )
}
