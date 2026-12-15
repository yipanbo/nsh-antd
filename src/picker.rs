//! Ant Design ColorPicker, on `nsh/base`'s color area / slider / field parts.
//!
//! Colors cross the boundary as hex strings (`#1677ff`), AntD's familiar
//! format. The saturation area, hue/alpha sliders and hex field all come
//! from `nsh/base`; this module arranges them into an AntD panel.

use nsh_core::prelude::*;

use crate::tokens;

/// Props of [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorPickerProps {
    /// Controlled color as a hex string (`#rrggbb`).
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    /// Width of the popover panel.
    #[prop(default = 220.0)]
    pub width: Prop<f32>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events of [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorPickerEvent {
    /// The color as a hex string, while editing.
    #[args(value)]
    Change(SharedString),
    /// The color once the edit ended.
    #[args(value)]
    ChangeEnd(SharedString),
}

fn parse_hex(s: &str) -> Option<Hsla> {
    Hsla::parse_hex(s.trim()).ok()
}

fn swatch(color: Option<Hsla>) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .justify_center()
        .w(px(32.0))
        .h(px(32.0))
        .rounded(px(tokens::BORDER_RADIUS_SM))
        .border_1()
        .border_color(tokens::border())
        .bg(move || -> AdaptiveColor {
            color
                .map(Into::into)
                .unwrap_or_else(|| hsla(0.0, 0.0, 1.0, 1.0).into())
        })
}

/// AntD `ColorPicker`: an AntD panel built from `nsh/base` color parts.
#[component]
pub fn ColorPicker(props: ColorPickerProps, cx: Scope<ColorPickerEvent>) -> impl IntoElement {
    let value = props.value.get();
    let initial = value
        .as_ref()
        .and_then(|s| parse_hex(s))
        .unwrap_or_else(|| hsla(0.616, 0.9, 0.54, 1.0));

    nsh_base::color_picker()
        .value(value.as_ref().and_then(|s| parse_hex(s)))
        .default_value(initial)
        .disabled(props.disabled)
        .on_change(move |event: &nsh_base::ColorPickerEvent| {
            if let nsh_base::ColorPickerEvent::Change(_, formatted) = event {
                cx.emit(ColorPickerEvent::Change(formatted.clone()));
            }
        })
        .on_change_end(move |event: &nsh_base::ColorPickerEvent| {
            if let nsh_base::ColorPickerEvent::ChangeEnd(_, formatted) = event {
                cx.emit(ColorPickerEvent::ChangeEnd(formatted.clone()));
            }
        })
        .w(move || px(props.width.get()))
        .flex_col()
        .gap(px(10.0))
        .p(px(12.0))
        .bg(tokens::background_elevated())
        .rounded(px(tokens::BORDER_RADIUS))
        .child(
            nsh_base::color_area()
                .accessibility_label("Saturation and lightness")
                .w(move || px(props.width.get() - 24.0))
                .h(px(120.0))
                .rounded(px(tokens::BORDER_RADIUS_SM))
                .thumb_style(|s| s.size(px(12.0)).rounded_full()),
        )
        .child(
            nsh_base::color_slider()
                .color_space(nsh_base::ColorSpace::Hsb)
                .channel(nsh_base::ColorChannel::Hue)
                .accessibility_label("Hue")
                .w(move || px(props.width.get() - 24.0))
                .h(px(16.0))
                .track_style(|s| s.h(px(10.0)).rounded_full())
                .thumb_style(|s| s.size(px(12.0)).rounded_full()),
        )
        .child(
            nsh_base::color_slider()
                .channel(nsh_base::ColorChannel::Alpha)
                .accessibility_label("Alpha")
                .w(move || px(props.width.get() - 24.0))
                .h(px(16.0))
                .track_style(|s| s.h(px(10.0)).rounded_full())
                .thumb_style(|s| s.size(px(12.0)).rounded_full()),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(swatch(value.as_ref().and_then(|s| parse_hex(s))))
                .child(
                    nsh_base::color_field()
                        .accessibility_label("Hex color")
                        .w(px(120.0))
                        .h(px(tokens::CONTROL_HEIGHT))
                        .rounded(px(tokens::BORDER_RADIUS_SM))
                        .border_1()
                        .border_color(tokens::border())
                        .text_size(px(tokens::FONT_SIZE))
                        .text_color(tokens::text()),
                ),
        )
}
