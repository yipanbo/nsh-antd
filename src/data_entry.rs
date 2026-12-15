//! Ant Design data-entry components: Input, TextArea, Checkbox, Switch.

use nsh_core::prelude::*;

use crate::tokens;

/// Props of [`Input`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputProps {
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    #[prop(default)]
    pub placeholder: Prop<Option<SharedString>>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default)]
    pub masked: Prop<bool>,
    #[prop(default)]
    pub prefix: Prop<Option<SharedString>>,
}

/// Events of [`Input`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputEvent {
    /// The text changed.
    #[args(value)]
    Change(String),
}

/// AntD `Input`: the platform-native text field inside an AntD-styled frame.
#[component]
pub fn Input(props: InputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let field = nsh_core::element::input()
        .placeholder(move || {
            props
                .placeholder
                .get()
                .map(|s| s.to_string())
                .unwrap_or_default()
        })
        .masked(props.masked)
        .value(move || props.value.get().map(|s| s.to_string()).unwrap_or_default())
        .on_change(move |value: &str| cx.emit(InputEvent::Change(value.into())))
        .text_color(tokens::text())
        .placeholder_color(tokens::text().opacity(0.45).light)
        .flex_1()
        .bg(AdaptiveColor::TRANSPARENT);

    let mut frame = view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .h(px(tokens::CONTROL_HEIGHT))
        .px(px(11.0))
        .rounded(px(tokens::BORDER_RADIUS))
        .border_1()
        .border_color(tokens::border())
        .bg(tokens::background())
        .focus_within(|s| s.border_color(tokens::primary()))
        .disabled_style(|s: nsh_core::element::StyleRefinement| s.bg(tokens::fill()));

    if let Some(prefix) = props.prefix.get() {
        frame = frame.child(
            text(prefix)
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text().opacity(0.45)),
        );
    }
    frame.child(field)
}

/// Props of [`TextArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextAreaProps {
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    #[prop(default)]
    pub placeholder: Prop<Option<SharedString>>,
    #[prop(default = 80.0)]
    pub height: Prop<f32>,
}

/// Events of [`TextArea`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextAreaEvent {
    /// The text changed.
    #[args(value)]
    Change(String),
}

/// AntD `Input.TextArea`.
#[component]
pub fn TextArea(props: TextAreaProps, cx: Scope<TextAreaEvent>) -> impl IntoElement {
    view()
        .flex_col()
        .p(px(11.0))
        .rounded(px(tokens::BORDER_RADIUS))
        .border_1()
        .border_color(tokens::border())
        .bg(tokens::background())
        .child(
            nsh_core::element::input()
                .multiline(true)
                .placeholder(move || {
                    props
                        .placeholder
                        .get()
                        .map(|s| s.to_string())
                        .unwrap_or_default()
                })
                .value(move || props.value.get().map(|s| s.to_string()).unwrap_or_default())
                .on_change(move |value: &str| cx.emit(TextAreaEvent::Change(value.into())))
                .text_color(tokens::text())
                .h(px(props.height.get()))
                .bg(AdaptiveColor::TRANSPARENT),
        )
}

/// Props of [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub checked: Prop<bool>,
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events of [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// The requested value.
    #[args(checked)]
    Change(bool),
}

/// AntD `Checkbox`, on `nsh/base`'s behavior layer.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let color = tokens::primary();
    nsh_base::checkbox()
        .checked(props.checked)
        .indeterminate(props.indeterminate)
        .disabled(props.disabled)
        .indicator_style(move |s| {
            s.size(px(16.0))
                .rounded(px(4.0))
                .border_1()
                .border_color(tokens::border())
                .bg(tokens::background())
                .checked(|s| s.bg(color).border_color(color))
                .indeterminate(|s| s.bg(color).border_color(color))
        })
        .indicator(
            view().items_center().justify_center().child(
                text("✓")
                    .text_size(px(12.0))
                    .text_color(tokens::text_inverse()),
            ),
        )
        .on_change(move |checked: &bool| cx.emit(CheckboxEvent::Change(*checked)))
        .child(
            text(move || props.label.get())
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text()),
        )
}

/// Props of [`Switch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    #[prop(default)]
    pub checked: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Text shown after the track.
    #[prop(default)]
    pub label: Prop<Option<SharedString>>,
}

/// Events of [`Switch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchEvent {
    /// The requested value.
    #[args(checked)]
    Change(bool),
}

/// AntD `Switch`, on `nsh/base`'s behavior layer.
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<SwitchEvent>) -> impl IntoElement {
    let disabled = move || props.disabled.get() || props.loading.get();
    let on = tokens::primary();
    let off = tokens::border();
    nsh_base::switch()
        .checked(props.checked)
        .disabled(disabled)
        .on_change(move |checked: &bool| cx.emit(SwitchEvent::Change(*checked)))
        .track_style(move |s| {
            s.w(px(44.0))
                .h(px(22.0))
                .rounded_full()
                .bg(off)
                .checked(|s| s.bg(on))
        })
        .thumb_style(move |s| {
            s.size(px(18.0))
                .rounded_full()
                .bg(tokens::background_elevated())
                .checked(|s| s.translate_x(px(22.0)))
        })
        .child(
            text(move || props.label.get().unwrap_or_default())
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text()),
        )
}
