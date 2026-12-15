//! Ant Design Typography: Text, Title, Paragraph.

use nsh_core::prelude::*;

use crate::tokens;

/// Text tone, matching AntD's `type` / secondary / tertiary.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TextTone {
    #[default]
    Default,
    Secondary,
    Tertiary,
    Success,
    Warning,
    Danger,
}

/// Props of [`Text`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextProps {
    pub content: Prop<SharedString>,
    #[prop(default)]
    pub tone: Prop<TextTone>,
    #[prop(default)]
    pub strong: Prop<bool>,
    #[prop(default)]
    pub italic: Prop<bool>,
    #[prop(default)]
    pub underline: Prop<bool>,
    #[prop(default)]
    pub delete: Prop<bool>,
    #[prop(default)]
    pub code: Prop<bool>,
    #[prop(default)]
    pub size: Prop<Option<f32>>,
}

fn tone_color(tone: TextTone) -> AdaptiveColor {
    match tone {
        TextTone::Default => tokens::text(),
        TextTone::Secondary => tokens::text().opacity(0.65),
        TextTone::Tertiary => tokens::text().opacity(0.45),
        TextTone::Success => tokens::success(),
        TextTone::Warning => tokens::warning(),
        TextTone::Danger => tokens::error(),
    }
}

/// AntD `Typography.Text`.
#[component]
pub fn Text(props: TextProps) -> impl IntoElement {
    let mut el = nsh_core::element::text(move || props.content.get())
        .text_size(move || px(props.size.get().unwrap_or(tokens::FONT_SIZE)))
        .text_color(move || tone_color(props.tone.get()));
    if props.strong.get() {
        el = el.font_weight(FontWeight(600));
    }
    if props.italic.get() {
        el = nsh_core::element::Styled::italic(el);
    }
    if props.underline.get() {
        el = nsh_core::element::Styled::underline(el);
    }
    if props.delete.get() {
        el = nsh_core::element::Styled::line_through(el);
    }
    if props.code.get() {
        el = el.bg(tokens::fill()).rounded(px(tokens::BORDER_RADIUS_SM));
    }
    el
}

/// Heading level: AntD `Title level={1..5}`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TitleLevel {
    H1,
    H2,
    H3,
    #[default]
    H4,
    H5,
}

/// Props of [`Title`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TitleProps {
    pub content: Prop<SharedString>,
    #[prop(default)]
    pub level: Prop<TitleLevel>,
}

/// AntD `Typography.Title`.
#[component]
pub fn Title(props: TitleProps) -> impl IntoElement {
    let (size, weight) = match props.level.get() {
        TitleLevel::H1 => (38.0, 600),
        TitleLevel::H2 => (30.0, 600),
        TitleLevel::H3 => (24.0, 600),
        TitleLevel::H4 => (20.0, 600),
        TitleLevel::H5 => (16.0, 600),
    };
    nsh_core::element::text(move || props.content.get())
        .text_size(px(size))
        .font_weight(FontWeight(weight))
        .text_color(tokens::text())
}

/// Props of [`Paragraph`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ParagraphProps {
    pub content: Prop<SharedString>,
    #[prop(default)]
    pub tone: Prop<Option<TextTone>>,
}

/// AntD `Typography.Paragraph`.
#[component]
pub fn Paragraph(props: ParagraphProps) -> impl IntoElement {
    nsh_core::element::text(move || props.content.get())
        .text_size(px(tokens::FONT_SIZE))
        .text_color(move || {
            props
                .tone
                .get()
                .map(tone_color)
                .unwrap_or_else(tokens::text)
        })
}
