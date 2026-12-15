//! Ant Design Calendar and Carousel, thin wrappers over `nsh/base`.
//!
//! Complex base widgets (calendar's date model, carousel's parts) keep their
//! behavior as-is; this module applies Ant Design tokens and gives them
//! string/simple APIs that cross the Rust/TSX boundary cleanly.

use chrono::NaiveDate;
use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// Calendar
// ---------------------------------------------------------------------------

/// Props of [`Calendar`]. Dates are ISO `YYYY-MM-DD` strings.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalendarProps {
    /// Selected date, ISO `YYYY-MM-DD` (controlled). Empty = uncontrolled.
    pub value: Prop<Option<SharedString>>,
    #[prop(default = 1.0)]
    pub number_of_months: Prop<f32>,
}

/// Events of [`Calendar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CalendarEvent {
    /// A date was picked, as ISO `YYYY-MM-DD`.
    #[args(value)]
    Change(SharedString),
}

fn parse_iso(s: &SharedString) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok()
}

#[component]
pub fn Calendar(props: CalendarProps, cx: Scope<CalendarEvent>) -> impl IntoElement {
    let value = props.value.get();
    let cal_value = match value.as_ref().and_then(|v| parse_iso(v)) {
        Some(date) => nsh_base::CalendarValue::Controlled(nsh_base::Date::Single(Some(date))),
        None => nsh_base::CalendarValue::Uncontrolled,
    };
    nsh_base::calendar()
        .value(cal_value)
        .header_style(|s| s.text_color(tokens::text()).text_size(px(16.0)))
        .item_style(|s| {
            s.text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text())
        })
        .on_change(move |date: &nsh_base::Date| {
            if let nsh_base::Date::Single(Some(d)) = date {
                cx.emit(CalendarEvent::Change(SharedString::from(
                    d.format("%Y-%m-%d").to_string(),
                )));
            }
        })
}

// ---------------------------------------------------------------------------
// Carousel
// ---------------------------------------------------------------------------

/// Props of [`Carousel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselProps {
    /// Current slide index (controlled).
    pub index: Prop<Option<u32>>,
    #[prop(default = true)]
    pub looping: Prop<bool>,
    pub children: Prop<Children>,
}

/// Events of [`Carousel`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarouselEvent {
    #[args(index)]
    Change(u32),
}

#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    nsh_base::carousel()
        .index(props.index)
        .looping(props.looping)
        .on_change(move |index: &u32| cx.emit(CarouselEvent::Change(*index)))
        .child(nsh_base::carousel_content().child(props.children))
}
