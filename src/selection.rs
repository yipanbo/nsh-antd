//! Ant Design selection components: Radio, RadioGroup, Select, AutoComplete.
//!
//! Behavior (press, roving focus, popup placement, a11y) comes from
//! `nsh/base`; this module supplies the Ant Design look.

use nsh_base::{SelectItem, SelectValue};
use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// Radio / RadioGroup
// ---------------------------------------------------------------------------

/// Props of [`Radio`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioProps {
    /// Label shown next to the dot.
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub checked: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events of [`Radio`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioEvent {
    /// This radio asked to be checked.
    #[args(checked)]
    Change(bool),
}

/// AntD `Radio`, on `nsh/base`'s radio behavior (roving focus in a group).
#[component]
pub fn Radio(props: RadioProps, cx: Scope<RadioEvent>) -> impl IntoElement {
    let checked = move || props.checked.get();
    nsh_base::radio()
        .checked(props.checked)
        .disabled(props.disabled)
        .on_change(move |c: &bool| cx.emit(RadioEvent::Change(*c)))
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            view()
                .size(px(16.0))
                .rounded_full()
                .border_1()
                .border_color(move || {
                    if checked() {
                        tokens::primary()
                    } else {
                        tokens::border()
                    }
                })
                .bg(AdaptiveColor::TRANSPARENT)
                .items_center()
                .justify_center()
                .child(view().size(px(8.0)).rounded_full().bg(move || {
                    if checked() {
                        tokens::primary()
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })),
        )
        .child(
            nsh_core::element::text(move || props.label.get())
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text()),
        )
}

/// Layout direction of a [`RadioGroup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RadioDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// Props of [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioGroupProps {
    #[prop(default)]
    pub direction: Prop<RadioDirection>,
    /// Accessible name of the set.
    #[prop(default)]
    pub label: Prop<Option<SharedString>>,
    pub children: Prop<Children>,
}

/// AntD `Radio.Group`: `nsh/base`'s group gives the radios one Tab stop and
/// arrow-key roving; this component supplies the layout.
#[component]
pub fn RadioGroup(props: RadioGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let vertical = move || props.direction.get() == RadioDirection::Vertical;
    let group = nsh_base::radio_group()
        .accessibility_label(props.label)
        .gap(px(8.0));
    if vertical() {
        group.flex_col()
    } else {
        group.flex_row()
    }
    .child(props.children)
}

// ---------------------------------------------------------------------------
// Select
// ---------------------------------------------------------------------------

/// Props of [`Select`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectProps {
    /// Options as `{ value, title, disabled?, group? }`.
    #[prop(default)]
    pub options: Prop<Vec<SelectItem>>,
    /// Controlled value (the selected option's `value`).
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    #[prop(default)]
    pub placeholder: Prop<Option<SharedString>>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Show a search field above the options.
    #[prop(default)]
    pub show_search: Prop<bool>,
    /// Width of the trigger.
    #[prop(default = 240.0)]
    pub width: Prop<f32>,
    /// Accessible name of the choice.
    #[prop(default)]
    pub label: Prop<Option<SharedString>>,
}

/// Events of [`Select`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectEvent {
    /// The chosen value, or `None` when cleared.
    #[args(value)]
    Change(Option<SharedString>),
}

/// AntD `Select`: `nsh/base` owns the popup, keyboard and platform sheet.
#[component]
pub fn Select(props: SelectProps, cx: Scope<SelectEvent>) -> impl IntoElement {
    let value = props.value.get();
    let title = props
        .options
        .get()
        .into_iter()
        .find(|item| Some(item.value.clone()) == value)
        .map(|item| item.title.clone());
    let shown = title
        .or_else(|| value.clone())
        .or_else(|| props.placeholder.get())
        .unwrap_or_default();

    nsh_base::select()
        .items(props.options)
        .value(SelectValue::Controlled(value.clone()))
        .placeholder(props.placeholder)
        .disabled(props.disabled)
        .searchable(props.show_search)
        .accessibility_label(props.label)
        .popup_style(|s| {
            s.bg(tokens::background_elevated())
                .border_1()
                .border_color(tokens::border())
                .rounded(px(tokens::BORDER_RADIUS))
        })
        .item_style(|s| {
            s.text_color(tokens::text())
                .text_size(px(tokens::FONT_SIZE))
        })
        .on_change(move |v: &Option<SharedString>| cx.emit(SelectEvent::Change(v.clone())))
        .trigger(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .h(px(tokens::CONTROL_HEIGHT))
                .w(move || px(props.width.get()))
                .px(px(11.0))
                .rounded(px(tokens::BORDER_RADIUS))
                .border_1()
                .border_color(tokens::border())
                .bg(tokens::background())
                .disabled_style(|s| s.bg(tokens::fill()))
                .child(
                    nsh_core::element::text(move || shown.clone())
                        .text_size(px(tokens::FONT_SIZE))
                        .text_color(tokens::text()),
                )
                .child(
                    nsh_core::element::text("▾")
                        .text_size(px(tokens::FONT_SIZE_SM))
                        .text_color(tokens::text_tertiary()),
                ),
        )
}

// ---------------------------------------------------------------------------
// AutoComplete
// ---------------------------------------------------------------------------

/// Props of [`AutoComplete`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AutoCompleteProps {
    #[prop(default)]
    pub options: Prop<Vec<SelectItem>>,
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    #[prop(default)]
    pub placeholder: Prop<Option<SharedString>>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default = 240.0)]
    pub width: Prop<f32>,
}

/// Events of [`AutoComplete`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AutoCompleteEvent {
    /// The chosen value.
    #[args(value)]
    Change(Option<SharedString>),
    /// The text the user typed.
    #[args(query)]
    QueryChange(SharedString),
}

/// AntD `AutoComplete`, on `nsh/base`'s Combobox (typing filters the options).
#[component]
pub fn AutoComplete(props: AutoCompleteProps, cx: Scope<AutoCompleteEvent>) -> impl IntoElement {
    let value = move || props.value.get().into_iter().collect::<Vec<_>>();
    nsh_base::combobox()
        .items(props.options)
        .value(move || Some(value()))
        .placeholder(props.placeholder)
        .disabled(props.disabled)
        .cleanable(true)
        .w(move || px(props.width.get()))
        .popup_style(|s| {
            s.bg(tokens::background_elevated())
                .border_1()
                .border_color(tokens::border())
                .rounded(px(tokens::BORDER_RADIUS))
        })
        .on_change(move |v: &Vec<SharedString>| {
            cx.emit(AutoCompleteEvent::Change(v.first().cloned()))
        })
        .on_query_change(move |q: &SharedString| cx.emit(AutoCompleteEvent::QueryChange(q.clone())))
}
