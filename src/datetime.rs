//! Ant Design date/time components: DatePicker, TimePicker.
//!
//! The calendar, popup placement and time-field segments come from
//! `nsh/base`; this module supplies AntD-styled triggers and value strings.
//! Values cross the Rust/TSX boundary as ISO strings (`YYYY-MM-DD`,
//! `HH:mm`), matching AntD's `dayjs`-friendly API.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use nsh_base::{DatePickerValue, DateTime, PickedDate, TimeOfDay};
use nsh_core::prelude::*;

use crate::tokens;

fn parse_date(s: &str) -> Option<DateTime> {
    let s = s.trim();
    if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M") {
        return Some(DateTime::from(dt));
    }
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .ok()
        .map(DateTime::from)
}

fn parse_time(s: &str) -> Option<TimeOfDay> {
    let s = s.trim();
    NaiveTime::parse_from_str(s, "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(s, "%H:%M:%S"))
        .ok()
        .map(TimeOfDay::from)
}

// ---------------------------------------------------------------------------
// DatePicker
// ---------------------------------------------------------------------------

/// Props of [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerProps {
    /// Controlled date as `YYYY-MM-DD` or `YYYY-MM-DDTHH:mm`.
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    #[prop(default)]
    pub placeholder: Prop<Option<SharedString>>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Pick a start and end date.
    #[prop(default)]
    pub range: Prop<bool>,
    #[prop(default)]
    pub show_time: Prop<bool>,
    #[prop(default)]
    pub clearable: Prop<bool>,
    #[prop(default = 240.0)]
    pub width: Prop<f32>,
}

/// Events of [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DatePickerEvent {
    /// The chosen date, formatted as the `value` string.
    #[args(value)]
    Change(Option<SharedString>),
}

fn trigger_label(
    value: &Option<SharedString>,
    placeholder: &Option<SharedString>,
    range: bool,
) -> SharedString {
    if let Some(v) = value {
        return v.clone();
    }
    if let Some(p) = placeholder {
        return p.clone();
    }
    if range {
        "请选择日期区间".into()
    } else {
        "请选择日期".into()
    }
}

/// AntD `DatePicker`: calendar popup from `nsh/base`, AntD trigger look.
#[component]
pub fn DatePicker(props: DatePickerProps, cx: Scope<DatePickerEvent>) -> impl IntoElement {
    let parsed = move || props.value.get().and_then(|s| parse_date(&s));
    let picker_value = move || match parsed() {
        Some(dt) => DatePickerValue::Controlled(dt),
        None => DatePickerValue::Uncontrolled,
    };
    let label = trigger_label(
        &props.value.get(),
        &props.placeholder.get(),
        props.range.get(),
    );

    nsh_base::date_picker()
        .value(picker_value)
        .range(props.range)
        .disabled(props.disabled)
        .cleanable(props.clearable)
        .time_precision(if props.show_time.get() {
            Some(nsh_base::TimePrecision::Minute)
        } else {
            None
        })
        .popup_style(|s| {
            s.bg(tokens::background_elevated())
                .border_1()
                .border_color(tokens::border())
                .rounded(px(tokens::BORDER_RADIUS))
        })
        .on_change(move |picked: &PickedDate| {
            let text = picked
                .value
                .format(if props.show_time.get() {
                    "%Y-%m-%dT%H:%M"
                } else {
                    "%Y-%m-%d"
                })
                .map(|s| s.to_string())
                .or_else(|| None);
            cx.emit(DatePickerEvent::Change(text.map(Into::into)));
        })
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
                    nsh_core::element::text(move || label.clone())
                        .text_size(px(tokens::FONT_SIZE))
                        .text_color(tokens::text()),
                )
                .child(
                    nsh_core::element::text("▦")
                        .text_size(px(tokens::FONT_SIZE_SM))
                        .text_color(tokens::text_tertiary()),
                ),
        )
}

// ---------------------------------------------------------------------------
// TimePicker
// ---------------------------------------------------------------------------

/// Props of [`TimePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimePickerProps {
    /// Controlled time as `HH:mm` or `HH:mm:ss`.
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    #[prop(default)]
    pub placeholder: Prop<Option<SharedString>>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    #[prop(default = 120.0)]
    pub width: Prop<f32>,
}

/// Events of [`TimePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimePickerEvent {
    #[args(value)]
    Change(SharedString),
}

/// AntD `TimePicker`, on `nsh/base`'s segmented time field.
#[component]
pub fn TimePicker(props: TimePickerProps, cx: Scope<TimePickerEvent>) -> impl IntoElement {
    let value = move || props.value.get().and_then(|s| parse_time(&s));
    let label = props
        .value
        .get()
        .or_else(|| props.placeholder.get())
        .unwrap_or_else(|| "请选择时间".into());

    nsh_base::time_field()
        .value(value)
        .disabled(props.disabled)
        .segment_style(|s| {
            s.text_color(tokens::text())
                .text_size(px(tokens::FONT_SIZE))
                .bg(AdaptiveColor::TRANSPARENT)
        })
        .on_change(move |t: &TimeOfDay| {
            let text: SharedString = t.0.format("%H:%M").to_string().into();
            cx.emit(TimePickerEvent::Change(text));
        })
        .h(px(tokens::CONTROL_HEIGHT))
        .w(move || px(props.width.get()))
        .px(px(11.0))
        .rounded(px(tokens::BORDER_RADIUS))
        .border_1()
        .border_color(tokens::border())
        .bg(tokens::background())
        .child(
            nsh_core::element::text(move || label.clone())
                .text_size(px(tokens::FONT_SIZE_SM))
                .text_color(tokens::text_tertiary()),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_date_accepts_iso_date_and_datetime() {
        let day = parse_date("2026-12-15").unwrap();
        assert_eq!(
            day,
            DateTime::from(NaiveDate::from_ymd_opt(2026, 12, 15).unwrap())
        );

        let dt = parse_date("2026-12-15T09:30").unwrap();
        assert_eq!(
            dt,
            DateTime::from(
                NaiveDate::from_ymd_opt(2026, 12, 15)
                    .unwrap()
                    .and_hms_opt(9, 30, 0)
                    .unwrap()
            )
        );
    }

    #[test]
    fn parse_date_trims_and_rejects_invalid() {
        assert!(parse_date("  2026-01-02  ").is_some());
        assert!(parse_date("not-a-date").is_none());
        assert!(parse_date("2026-13-01").is_none());
        assert!(parse_date("").is_none());
    }

    #[test]
    fn parse_time_accepts_hm_and_hms() {
        assert_eq!(
            parse_time("09:05"),
            Some(TimeOfDay::from(NaiveTime::from_hms_opt(9, 5, 0).unwrap()))
        );
        assert_eq!(
            parse_time("23:59:58"),
            Some(TimeOfDay::from(
                NaiveTime::from_hms_opt(23, 59, 58).unwrap()
            ))
        );
    }

    #[test]
    fn parse_time_rejects_invalid() {
        assert!(parse_time("25:00").is_none());
        assert!(parse_time("9am").is_none());
        assert!(parse_time("").is_none());
    }

    #[test]
    fn trigger_label_prefers_value_then_placeholder_then_default() {
        let value: Option<SharedString> = Some("2026-12-15".into());
        let placeholder: Option<SharedString> = Some("Pick a day".into());
        assert_eq!(trigger_label(&value, &placeholder, false), "2026-12-15");
        assert_eq!(trigger_label(&None, &placeholder, false), "Pick a day");
        assert_eq!(trigger_label(&None, &None, false), "请选择日期");
        assert_eq!(trigger_label(&None, &None, true), "请选择日期区间");
    }
}
