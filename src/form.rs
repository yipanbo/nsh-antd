//! Ant Design form components: Form, Form.Item.
//!
//! Form is a vertical stack; Form.Item lays out a label, the control and an
//! optional help/error line. Field behavior stays with the individual
//! controls — this module is layout and AntD spacing only.

use nsh_core::prelude::*;

use crate::tokens;

/// How the label sits relative to the control.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FormLayout {
    /// Label above the control (AntD `vertical`).
    #[default]
    Vertical,
    /// Label to the left of the control (AntD `horizontal`).
    Horizontal,
    /// Label on the same row, right-aligned in a fixed gutter.
    Inline,
}

/// Props of [`Form`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormProps {
    #[prop(default)]
    pub layout: Prop<FormLayout>,
    /// Gap between form items.
    #[prop(default = 16.0)]
    pub gap: Prop<f32>,
    /// Label width in horizontal / inline layouts.
    #[prop(default = 100.0)]
    pub label_width: Prop<f32>,
    pub children: Prop<Children>,
}

/// AntD `Form`: a spaced stack of `Form.Item`s.
#[component]
pub fn Form(props: FormProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(props.gap.get()))
        .child(props.children)
}

/// Props of [`Form.Item`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormItemProps {
    /// The field label.
    #[prop(default)]
    pub label: Prop<Option<SharedString>>,
    /// Marks the field as required with AntD's red asterisk.
    #[prop(default)]
    pub required: Prop<bool>,
    /// Help text or validation message below the control.
    #[prop(default)]
    pub help: Prop<Option<SharedString>>,
    /// Shows the help text in the error tone.
    #[prop(default)]
    pub error: Prop<bool>,
    /// Overrides the form's layout for this item.
    #[prop(default)]
    pub layout: Prop<Option<FormLayout>>,
    #[prop(default = 100.0)]
    pub label_width: Prop<f32>,
    pub children: Prop<Children>,
}

fn label_view(text: SharedString, required: bool, width: Option<f32>) -> impl IntoElement {
    let el = nsh_core::element::text(move || text.clone())
        .text_size(px(tokens::FONT_SIZE))
        .text_color(tokens::text());
    let el = if let Some(w) = width { el.w(px(w)) } else { el };
    if required {
        el.child(
            nsh_core::element::text(" *")
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::error()),
        )
    } else {
        el
    }
}

/// AntD `Form.Item`: label + control + optional help line.
#[component]
pub fn FormItem(props: FormItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let horizontal = props.layout.get() == Some(FormLayout::Horizontal)
        || props.layout.get() == Some(FormLayout::Inline);
    let label = props.label.get();
    let label_node = label.map(|text| {
        label_view(
            text,
            props.required.get(),
            if horizontal {
                Some(props.label_width.get())
            } else {
                None
            },
        )
    });

    let control = view().flex_col().gap(px(4.0)).child(props.children);
    let help = props.help.get().map(|text| {
        nsh_core::element::text(move || text.clone())
            .text_size(px(tokens::FONT_SIZE_SM))
            .text_color(if props.error.get() {
                tokens::error()
            } else {
                tokens::text_secondary()
            })
    });

    let body = match help {
        Some(h) => control.child(h),
        None => control,
    };

    match (horizontal, label_node) {
        (true, Some(l)) => view()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .child(l)
            .child(body),
        (_, Some(l)) => view().flex_col().gap(px(6.0)).child(l).child(body),
        (_, None) => body,
    }
}
