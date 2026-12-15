//! Ant Design feedback components: Alert, Progress, Spin, Result.

use nsh_core::prelude::*;

use crate::tokens;

/// AntD feedback tone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FeedbackTone {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

fn tone_color(tone: FeedbackTone) -> AdaptiveColor {
    match tone {
        FeedbackTone::Info => tokens::info(),
        FeedbackTone::Success => tokens::success(),
        FeedbackTone::Warning => tokens::warning(),
        FeedbackTone::Error => tokens::error(),
    }
}

fn tone_glyph(tone: FeedbackTone) -> &'static str {
    match tone {
        FeedbackTone::Info => "i",
        FeedbackTone::Success => "✓",
        FeedbackTone::Warning => "!",
        FeedbackTone::Error => "×",
    }
}

/// Props of [`Alert`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertProps {
    pub message: Prop<SharedString>,
    #[prop(default)]
    pub description: Prop<Option<SharedString>>,
    #[prop(default)]
    pub tone: Prop<FeedbackTone>,
    #[prop(default = true)]
    pub show_icon: Prop<bool>,
    #[prop(default)]
    pub closable: Prop<bool>,
}

/// Events of [`Alert`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertEvent {
    /// The close mark was pressed.
    Close,
}

/// AntD `Alert`: an inline contextual message.
#[component]
pub fn Alert(props: AlertProps, cx: Scope<AlertEvent>) -> impl IntoElement {
    let color = tone_color(props.tone.get());
    let mut row = view()
        .flex_row()
        .items_start()
        .gap(px(8.0))
        .p(px(12.0))
        .rounded(px(tokens::BORDER_RADIUS))
        .border_1()
        .border_color(color.opacity(0.35))
        .bg(color.opacity(0.08));

    if props.show_icon.get() {
        row = row.child(
            view()
                .size(px(18.0))
                .rounded_full()
                .bg(color)
                .items_center()
                .justify_center()
                .child(
                    text(tone_glyph(props.tone.get()))
                        .text_size(px(12.0))
                        .text_color(tokens::text_inverse()),
                ),
        );
    }

    let mut content = view().flex_1().flex_col().gap(px(4.0)).child(
        text(move || props.message.get())
            .text_size(px(tokens::FONT_SIZE))
            .font_weight(FontWeight(600))
            .text_color(tokens::text()),
    );
    if let Some(description) = props.description.get() {
        content = content.child(
            text(description)
                .text_size(px(tokens::FONT_SIZE_SM))
                .text_color(tokens::text().opacity(0.65)),
        );
    }
    row = row.child(content);

    if props.closable.get() {
        row = row.child(
            nsh_base::button()
                .on_press(move |_: &()| cx.emit(AlertEvent::Close))
                .child(
                    text("×")
                        .text_size(px(16.0))
                        .text_color(tokens::text().opacity(0.45)),
                ),
        );
    }
    row
}

/// AntD `Progress` status.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProgressStatus {
    #[default]
    Normal,
    Active,
    Success,
    Exception,
}

/// Props of [`Progress`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressProps {
    /// 0..100.
    pub percent: Prop<f32>,
    #[prop(default)]
    pub status: Prop<ProgressStatus>,
    #[prop(default = true)]
    pub show_info: Prop<bool>,
}

/// AntD `Progress`: a line progress bar.
#[component]
pub fn Progress(props: ProgressProps) -> impl IntoElement {
    let color = match props.status.get() {
        ProgressStatus::Exception => tokens::error(),
        ProgressStatus::Success => tokens::success(),
        _ => tokens::primary(),
    };
    let pct = move || props.percent.get().clamp(0.0, 100.0);
    let mut rail = view()
        .flex_1()
        .h(px(8.0))
        .rounded_full()
        .bg(tokens::fill())
        .overflow_hidden()
        .child(
            view()
                .h_full()
                .w(move || relative(pct() / 100.0))
                .rounded_full()
                .bg(color),
        );
    if props.show_info.get() {
        rail = rail.child(
            text(move || format!("{}%", pct() as i32))
                .text_size(px(tokens::FONT_SIZE_SM))
                .text_color(tokens::text().opacity(0.65)),
        );
    }
    view().flex_row().items_center().gap(px(8.0)).child(rail)
}

/// Props of [`Spin`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpinProps {
    #[prop(default)]
    pub tip: Prop<Option<SharedString>>,
    /// Indicator diameter. Default 20pt.
    #[prop(default = 20.0)]
    pub size: Prop<f32>,
}

/// AntD `Spin`: a simple loading indicator with an optional tip.
#[component]
pub fn Spin(props: SpinProps) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            view()
                .size(px(props.size.get()))
                .rounded_full()
                .border_2()
                .border_color(tokens::primary().opacity(0.2))
                .child(
                    text("◌")
                        .text_size(px(props.size.get()))
                        .text_color(tokens::primary()),
                ),
        )
        .child(
            text(move || props.tip.get().unwrap_or_default())
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text().opacity(0.65)),
        )
}

/// Props of [`Result`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResultProps {
    #[prop(default)]
    pub status: Prop<FeedbackTone>,
    pub title: Prop<SharedString>,
    #[prop(default)]
    pub sub_title: Prop<Option<SharedString>>,
    /// Extra actions / content below the description (AntD `extra`).
    pub extra: Prop<Option<Slot>>,
}

/// AntD `Result`: a centered outcome panel.
#[component]
pub fn Result(props: ResultProps) -> impl IntoElement {
    let color = tone_color(props.status.get());
    let mut root = view().flex_col().items_center().gap(px(12.0)).py(px(32.0));
    root = root.child(
        view()
            .size(px(64.0))
            .rounded_full()
            .bg(color.opacity(0.1))
            .items_center()
            .justify_center()
            .child(
                text(tone_glyph(props.status.get()))
                    .text_size(px(32.0))
                    .text_color(color),
            ),
    );
    root = root.child(
        text(move || props.title.get())
            .text_size(px(tokens::FONT_SIZE_XL))
            .font_weight(FontWeight(600))
            .text_color(tokens::text()),
    );
    root = root.child(
        text(move || props.sub_title.get().unwrap_or_default())
            .text_size(px(tokens::FONT_SIZE))
            .text_color(tokens::text().opacity(0.65)),
    );
    if let Some(extra) = props.extra.get() {
        root = root.child(extra.element());
    }
    root
}
