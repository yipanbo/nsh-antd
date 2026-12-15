//! Ant Design `Button`, built on `nsh/base`'s behavior-only Button.

use nsh_core::prelude::*;

use crate::tokens;

/// AntD `type`: primary, default, dashed, text, link.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonVariant {
    /// White/neutral button with a border (AntD `default`).
    #[default]
    Default,
    /// Filled primary button (AntD `primary`).
    Primary,
    /// Dashed border (AntD `dashed`).
    Dashed,
    /// No border until hovered (AntD `text`).
    Text,
    /// Looks like a hyperlink (AntD `link`).
    Link,
}

/// AntD `size`: small / middle / large.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonSize {
    Small,
    #[default]
    Middle,
    Large,
}

/// AntD `shape`: default, circle, round.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonShape {
    #[default]
    Default,
    Circle,
    Round,
}

/// Props of [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// Visual variant. Default `default`.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Control height: 24 / 32 / 40 pt. Default `middle`.
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// Corner shape. Default `default`.
    #[prop(default)]
    pub shape: Prop<ButtonShape>,
    /// Danger tone (red instead of primary blue).
    #[prop(default)]
    pub danger: Prop<bool>,
    /// Refuses presses and dims the button.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Shows the busy state and refuses presses.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Fills the available width.
    #[prop(default)]
    pub block: Prop<bool>,
    /// Button text.
    pub label: Prop<SharedString>,
    /// Optional leading glyph (AntD icon slot).
    #[prop(default)]
    pub icon: Prop<Option<SharedString>>,
}

/// Events of [`Button`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// The button was pressed.
    Press,
}

fn height(size: ButtonSize) -> f32 {
    match size {
        ButtonSize::Small => 24.0,
        ButtonSize::Middle => 32.0,
        ButtonSize::Large => 40.0,
    }
}

fn font_size(size: ButtonSize) -> f32 {
    match size {
        ButtonSize::Small => 12.0,
        ButtonSize::Middle => 14.0,
        ButtonSize::Large => 16.0,
    }
}

/// Ant Design Button. Behavior (press, keyboard focus, disabled, a11y
/// role) comes from `nsh/base`; this component owns the AntD look.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let inactive = move || props.disabled.get() || props.loading.get();
    let accent = move || {
        if props.danger.get() {
            tokens::error()
        } else {
            tokens::primary()
        }
    };
    let filled = move || matches!(props.variant.get(), ButtonVariant::Primary);

    let mut body = view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .h(move || px(height(props.size.get())))
        .px(match props.shape.get() {
            ButtonShape::Circle => px(0.0),
            _ => px(15.0),
        })
        .rounded(move || match props.shape.get() {
            ButtonShape::Default => px(tokens::BORDER_RADIUS),
            ButtonShape::Round => px(height(props.size.get()) / 2.0),
            ButtonShape::Circle => px(height(props.size.get()) / 2.0),
        })
        .border_1()
        .border_color(move || {
            if filled()
                || matches!(
                    props.variant.get(),
                    ButtonVariant::Text | ButtonVariant::Link
                )
            {
                AdaptiveColor::TRANSPARENT
            } else if props.danger.get() {
                accent()
            } else {
                tokens::border()
            }
        })
        .bg(move || {
            if filled() {
                accent()
            } else {
                tokens::background()
            }
        })
        .hover(move |s| {
            if inactive() {
                return s;
            }
            if filled() {
                s.bg(accent().opacity(0.85))
            } else if props.variant.get() != ButtonVariant::Link {
                s.bg(tokens::hover_fill())
            } else {
                s
            }
        })
        .active(move |s| {
            if inactive() {
                return s;
            }
            if filled() {
                s.bg(accent().opacity(0.7))
            } else {
                s.bg(tokens::primary_tint())
            }
        })
        .focus_visible(|s| s.border_color(tokens::primary()).rounded(px(8.0)))
        .disabled_style(|s: nsh_core::element::StyleRefinement| s.opacity(0.5));

    if props.block.get() {
        body = body.w(px(f32::MAX));
    }

    nsh_base::button()
        .disabled(inactive)
        .on_press(move |_: &()| cx.emit(ButtonEvent::Press))
        .child(
            body.child(
                text(move || props.label.get())
                    .text_size(move || px(font_size(props.size.get())))
                    .text_color(move || {
                        if filled() {
                            tokens::text_inverse()
                        } else if props.danger.get() {
                            tokens::error()
                        } else {
                            tokens::text()
                        }
                    }),
            ),
        )
}
