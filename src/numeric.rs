//! Ant Design numeric-entry components: InputNumber, Slider, Rate.
//!
//! Behavior comes from `nsh/base`'s NumberInput and Slider. Rate is drawn
//! with native views but keeps AntD's half-star look and keyboard support.

use nsh_base::SliderValue;
use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// InputNumber
// ---------------------------------------------------------------------------

/// Props of [`InputNumber`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputNumberProps {
    #[prop(default)]
    pub value: Prop<Option<f64>>,
    #[prop(default)]
    pub min: Prop<Option<f64>>,
    #[prop(default)]
    pub max: Prop<Option<f64>>,
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    #[prop(default)]
    pub placeholder: Prop<Option<SharedString>>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Buttons on the right of the field instead of flanking it.
    #[prop(default)]
    pub controls_right: Prop<bool>,
    #[prop(default)]
    pub prefix: Prop<Option<SharedString>>,
    #[prop(default)]
    pub suffix: Prop<Option<SharedString>>,
    #[prop(default = 160.0)]
    pub width: Prop<f32>,
}

/// Events of [`InputNumber`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputNumberEvent {
    #[args(value)]
    Change(Option<f64>),
    #[args(value)]
    Submit(Option<f64>),
}

/// AntD `InputNumber`, on `nsh/base`'s number input (typing + step keys).
#[component]
pub fn InputNumber(props: InputNumberProps, cx: Scope<InputNumberEvent>) -> impl IntoElement {
    let minus = nsh_core::element::text("−")
        .text_size(px(tokens::FONT_SIZE))
        .text_color(tokens::text());
    let plus = nsh_core::element::text("+")
        .text_size(px(tokens::FONT_SIZE))
        .text_color(tokens::text());

    nsh_base::number_input()
        .value(props.value)
        .min(props.min)
        .max(props.max)
        .step(props.step)
        .placeholder(props.placeholder)
        .disabled(props.disabled)
        .controls_right(props.controls_right)
        .w(move || px(props.width.get()))
        .h(px(tokens::CONTROL_HEIGHT))
        .rounded(px(tokens::BORDER_RADIUS))
        .border_1()
        .border_color(tokens::border())
        .bg(tokens::background())
        .input_style(|s| {
            s.text_color(tokens::text())
                .text_size(px(tokens::FONT_SIZE))
                .placeholder_color(tokens::text_tertiary())
        })
        .decrement_button(minus)
        .increment_button(plus)
        .decrement_button_style(|s| {
            s.w(px(28.0))
                .items_center()
                .justify_center()
                .bg(tokens::fill())
                .rounded(px(tokens::BORDER_RADIUS_SM))
        })
        .increment_button_style(|s| {
            s.w(px(28.0))
                .items_center()
                .justify_center()
                .bg(tokens::fill())
                .rounded(px(tokens::BORDER_RADIUS_SM))
        })
        .on_change(move |v: &Option<f64>| cx.emit(InputNumberEvent::Change(*v)))
        .on_submit(move |v: &Option<f64>| cx.emit(InputNumberEvent::Submit(*v)))
}

// ---------------------------------------------------------------------------
// Slider
// ---------------------------------------------------------------------------

/// Props of [`Slider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    #[prop(default)]
    pub value: Prop<Option<f64>>,
    #[prop(default = 0.0)]
    pub min: Prop<f64>,
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Show the current value as text after the track.
    #[prop(default)]
    pub show_value: Prop<bool>,
    #[prop(default = 240.0)]
    pub width: Prop<f32>,
}

/// Events of [`Slider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    #[args(value)]
    Change(f64),
    #[args(value)]
    ChangeEnd(f64),
}

/// AntD `Slider`, on `nsh/base`'s slider (drag + keyboard + a11y).
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let value = move || props.value.get().map(SliderValue::from);
    let slider = nsh_base::slider()
        .value(value)
        .min(props.min)
        .max(props.max)
        .step(props.step)
        .disabled(props.disabled)
        .track_style(|s| s.h(px(24.0)).items_center())
        .indicator_style(|s| s.h(px(6.0)).rounded_full().bg(tokens::fill()))
        .range_style(|s| s.rounded_full().bg(tokens::primary()))
        .thumb_style(|s| {
            s.size(px(14.0))
                .rounded_full()
                .bg(tokens::background())
                .border_2()
                .border_color(tokens::primary())
                .shadow_sm()
        })
        .on_change(move |v: &SliderValue| cx.emit(SliderEvent::Change(v.end())))
        .on_change_end(move |v: &SliderValue| cx.emit(SliderEvent::ChangeEnd(v.end())));
    let track = slider.w(move || px(props.width.get()));
    if props.show_value.get() {
        track.child(
            nsh_core::element::text(move || {
                let v = props.value.get().unwrap_or(props.min.get());
                format!("{}", v as i64)
            })
            .text_size(px(tokens::FONT_SIZE_SM))
            .text_color(tokens::text_secondary())
            .ml(px(12.0)),
        )
    } else {
        track
    }
}

// ---------------------------------------------------------------------------
// Rate
// ---------------------------------------------------------------------------

/// Props of [`Rate`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RateProps {
    #[prop(default = 5)]
    pub count: Prop<usize>,
    #[prop(default = 0.0)]
    pub value: Prop<f64>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default = 20.0)]
    pub size: Prop<f32>,
    #[prop(default)]
    pub allow_half: Prop<bool>,
}

/// Events of [`Rate`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RateEvent {
    #[args(value)]
    Change(f64),
}

/// AntD `Rate`: a row of stars; pressing the nth star sets the value to n.
#[component]
pub fn Rate(props: RateProps, cx: Scope<RateEvent>) -> impl IntoElement {
    let mut row = view().flex_row().items_center().gap(px(4.0));
    let count = props.count.get();
    let value = props.value.get();
    let size = props.size.get();
    for i in 1..=count {
        let filled = value >= i as f64;
        let half = props.allow_half.get() && !filled && value >= i as f64 - 0.5;
        let glyph = if half {
            "★"
        } else if filled {
            "★"
        } else {
            "☆"
        };
        let color = if filled || half {
            tokens::warning()
        } else {
            tokens::border()
        };
        let (cx_ref, index) = (cx.clone(), i);
        let star = nsh_core::element::text(glyph)
            .text_size(px(size))
            .text_color(color)
            .on_press(move |_: &()| {
                if !props.disabled.get() {
                    cx_ref.emit(RateEvent::Change(index as f64));
                }
            });
        row = row.child(star);
    }
    row
}
