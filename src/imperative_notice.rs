//! Imperative, app-level notices: AntD's `message.success("Saved")` and
//! `notification.open({...})` called from anywhere, rendered by a host placed
//! once near the app root.
//!
//! Built on `nsh/base`'s headless toast primitives (the same ones the
//! gallery's `toast.tsx` uses): a `ToastManager` keeps the ordered lifecycle,
//! a `ToastStack` lays the mounted notices out, and each `Toast` follows its
//! transition status. The visual layer — tone colors, icon glyphs, top-center
//! message vs. top-right notification card — is AntD's.
//!
//! # Usage (TSX)
//!
//! ```ts
//! import { message, notification, MessageHost, NotificationHost } from "nsh-antd";
//! // Place once, near the root:
//! // <MessageHost /><NotificationHost />
//! message.success("Saved");
//! message.error({ content: "Failed", duration: 5000 });
//! notification.open({ message: "New mail", description: "…", tone: "info" });
//! ```

use std::cell::RefCell;
use std::time::Duration;

use nsh_base::{
    Anchor, ToastManager, ToastMotion, ToastOptions, ToastStackState, ToastTransitionStatus, toast,
    toast_stack,
};
use nsh_core::{prelude::*, time::now};

use crate::navigation_view::NoticeTone;
use crate::tokens;

// ---------------------------------------------------------------------------
// Shared state: one manager per kind, process-wide (single UI thread).
// ---------------------------------------------------------------------------

/// A mounted notice's payload.
#[derive(Debug, Clone, PartialEq)]
struct NoticePayload {
    tone: NoticeTone,
    content: SharedString,
    description: Option<SharedString>,
}

fn new_manager() -> ToastManager<u64, NoticePayload> {
    ToastManager::new(ToastMotion::sonner())
}

thread_local! {
    static MESSAGE_MANAGER: RefCell<ToastManager<u64, NoticePayload>> = RefCell::new(new_manager());
    static NOTIFICATION_MANAGER: RefCell<ToastManager<u64, NoticePayload>> = RefCell::new(new_manager());
    static NEXT_ID: RefCell<u64> = const { RefCell::new(1) };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Message,
    Notification,
}

/// Run `f` with the manager of `kind`. Using `with` keeps the `LocalKey`
/// access in one place (a `thread_local` cannot be turned into `&'static`).
fn with_manager<R>(kind: Kind, f: impl FnOnce(&mut ToastManager<u64, NoticePayload>) -> R) -> R {
    let apply = |m: &RefCell<ToastManager<u64, NoticePayload>>| f(&mut *m.borrow_mut());
    match kind {
        Kind::Message => MESSAGE_MANAGER.with(apply),
        Kind::Notification => NOTIFICATION_MANAGER.with(apply),
    }
}

fn next_id() -> u64 {
    NEXT_ID.with(|id| {
        let mut id = id.borrow_mut();
        let value = *id;
        *id = id.wrapping_add(1);
        value
    })
}

/// Push a notice into a manager. Returns its id.
fn push(
    kind: Kind,
    tone: NoticeTone,
    content: SharedString,
    description: Option<SharedString>,
    duration: Option<f64>,
) -> u64 {
    let id = next_id();
    let timeout = duration
        .and_then(|ms| (ms.is_finite() && ms >= 0.0).then(|| Duration::from_secs_f64(ms / 1000.0)));
    with_manager(kind, |m| {
        m.push(
            id,
            NoticePayload {
                tone,
                content,
                description,
            },
            ToastOptions::timeout(timeout),
            now(),
        );
    });
    id
}

// ---------------------------------------------------------------------------
// Command options
// ---------------------------------------------------------------------------

/// Options for `message.open(...)` / `notification.open(...)`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct NoticeOptions {
    /// The main text (required in practice).
    #[prop(default)]
    pub content: SharedString,
    /// AntD tone: `"info"` (default), `"success"`, `"warning"`, `"error"`.
    #[prop(default)]
    pub tone: NoticeTone,
    /// Secondary text, used by notifications.
    pub description: Option<SharedString>,
    /// How long it stays, in milliseconds. `null`/omitted: 3s (message) or 4.5s (notification).
    pub duration: Option<f64>,
}

impl NoticeOptions {
    fn new(content: impl Into<SharedString>, tone: NoticeTone) -> Self {
        Self {
            content: content.into(),
            tone,
            description: None,
            duration: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Command modules: `message.*`, `notification.*`
// ---------------------------------------------------------------------------

/// AntD's imperative `message` API (a top-center notice). Place a
/// [`MessageHost`] once in the tree to render the messages it emits.
#[allow(non_camel_case_types)]
#[module]
#[derive(Debug)]
pub struct message;

#[module]
impl message {
    /// Show an informational message: `message.info("text")`.
    pub fn info(content: SharedString) {
        push(Kind::Message, NoticeTone::Info, content, None, None);
    }

    /// Show a success message.
    pub fn success(content: SharedString) {
        push(Kind::Message, NoticeTone::Success, content, None, None);
    }

    /// Show a warning message.
    pub fn warning(content: SharedString) {
        push(Kind::Message, NoticeTone::Warning, content, None, None);
    }

    /// Show an error message.
    pub fn error(content: SharedString) {
        push(Kind::Message, NoticeTone::Error, content, None, None);
    }

    /// Show a loading message (styled as `info`; pair with a later update).
    pub fn loading(content: SharedString) {
        push(Kind::Message, NoticeTone::Info, content, None, None);
    }

    /// Show a message with full options: `message.open({ content, tone, duration })`.
    pub fn open(options: NoticeOptions) {
        let default = 3000.0;
        push(
            Kind::Message,
            options.tone,
            options.content,
            options.description,
            Some(options.duration.unwrap_or(default)),
        );
    }

    /// Begin the exit transition of every mounted message.
    pub fn destroy() {
        with_manager(Kind::Message, |m| {
            m.dismiss_all(now());
        });
    }
}

/// AntD's imperative `notification` API (a top-right card). Place a
/// [`NotificationHost`] once in the tree to render the notices it emits.
#[allow(non_camel_case_types)]
#[module]
#[derive(Debug)]
pub struct notification;

#[module]
impl notification {
    /// Show an informational notification.
    pub fn info(content: SharedString) {
        push(Kind::Notification, NoticeTone::Info, content, None, None);
    }

    /// Show a success notification.
    pub fn success(content: SharedString) {
        push(Kind::Notification, NoticeTone::Success, content, None, None);
    }

    /// Show a warning notification.
    pub fn warning(content: SharedString) {
        push(Kind::Notification, NoticeTone::Warning, content, None, None);
    }

    /// Show an error notification.
    pub fn error(content: SharedString) {
        push(Kind::Notification, NoticeTone::Error, content, None, None);
    }

    /// Show a notification with full options, including a `description`.
    pub fn open(options: NoticeOptions) {
        let default = 4500.0;
        push(
            Kind::Notification,
            options.tone,
            options.content,
            options.description,
            Some(options.duration.unwrap_or(default)),
        );
    }

    /// Begin the exit transition of every mounted notification.
    pub fn destroy() {
        with_manager(Kind::Notification, |m| {
            m.dismiss_all(now());
        });
    }
}

// ---------------------------------------------------------------------------
// Host components: render the managers into a toast stack
// ---------------------------------------------------------------------------

/// How many notices show at once.
const LIMIT: usize = 3;
/// Lifecycle advance interval, matching the gallery's toast tick.
const TICK_MS: u64 = 50;

/// A snapshot row used by the reactive `each`.
#[derive(Debug, Clone, PartialEq)]
struct VisibleNotice {
    id: u64,
    tone: NoticeTone,
    content: SharedString,
    description: Option<SharedString>,
    status: ToastTransitionStatus,
}

fn tone_color(tone: NoticeTone) -> AdaptiveColor {
    match tone {
        NoticeTone::Info => tokens::info(),
        NoticeTone::Success => tokens::success(),
        NoticeTone::Warning => tokens::warning(),
        NoticeTone::Error => tokens::error(),
    }
}

fn tone_glyph(tone: NoticeTone) -> &'static str {
    match tone {
        NoticeTone::Info => "i",
        NoticeTone::Success => "✓",
        NoticeTone::Warning => "!",
        NoticeTone::Error => "×",
    }
}

/// Render one notice as an AntD-styled card inside a `Toast`.
fn notice_toast(
    item: ReadSignal<VisibleNotice>,
    kind: Kind,
    notification_style: bool,
) -> impl IntoElement {
    let id = item.get().id;
    let tone = item.get().tone;
    let color = tone_color(tone);
    let has_description = notification_style && item.get().description.is_some();

    let mut card = toast()
        .transition_status(move || item.get().status)
        .accessibility_label(move || {
            let n = item.get();
            Some(match &n.description {
                Some(d) => format!("{}: {}", n.content, d).into(),
                None => n.content.clone(),
            })
        })
        .on_dismiss_request(move || {
            with_manager(kind, |m| {
                m.dismiss(&id, now());
            });
        })
        .flex_row()
        .items_start()
        .gap(px(10.0))
        .max_w(px(if notification_style { 380.0 } else { 480.0 }))
        .px(px(16.0))
        .py(px(12.0))
        .bg(tokens::background_elevated())
        .border(px(1.0))
        .border_color(tokens::border())
        .rounded_lg()
        .shadow_lg();

    card = card.child(
        view()
            .size(px(20.0))
            .flex_shrink(0.0)
            .rounded_full()
            .bg(color.opacity(0.12))
            .items_center()
            .justify_center()
            .child(text(tone_glyph(tone)).text_size(px(12.0)).text_color(color)),
    );

    let content = item.get().content.clone();
    let description = item.get().description.clone();
    let mut body = view().flex_col().gap(px(2.0)).flex_1();
    body = body.child(
        text(content)
            .text_size(px(tokens::FONT_SIZE))
            .text_color(tokens::text()),
    );
    if has_description {
        if let Some(desc) = description {
            body = body.child(
                text(desc)
                    .text_size(px(tokens::FONT_SIZE_SM))
                    .text_color(tokens::text_secondary()),
            );
        }
    }
    card.child(body)
}

/// Build a host element for one kind. The returned element owns its signal and
/// a 50ms lifecycle tick, following `nsh/base`'s toast example.
fn host(kind: Kind, notification_style: bool) -> impl IntoElement {
    let state = ToastStackState::new();
    let shown = signal(Vec::<VisibleNotice>::new());

    let sync = {
        let shown = shown;
        move || {
            let rows: Vec<VisibleNotice> = with_manager(kind, |m| {
                m.visible(LIMIT)
                    .map(|(id, payload, status)| VisibleNotice {
                        id: *id,
                        tone: payload.tone,
                        content: payload.content.clone(),
                        description: payload.description.clone(),
                        status,
                    })
                    .collect()
            });
            shown.set(rows);
        }
    };

    set_interval(Duration::from_millis(TICK_MS), move || {
        let changed = with_manager(kind, |m| m.advance(now(), false).changed);
        if changed {
            sync();
        }
    });
    sync();

    toast_stack()
        .placement(if notification_style {
            Anchor::TopRight
        } else {
            Anchor::TopCenter
        })
        .state(state)
        .w(px(if notification_style { 400.0 } else { 520.0 }))
        .child(each(
            shown,
            |n: &VisibleNotice| n.id,
            move |item, _| notice_toast(item, kind, notification_style),
        ))
}

/// Props of [`MessageHost`] (no fields).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageHostProps {}

/// Renders messages emitted by [`Message`]. Place once near the app root.
#[component]
pub fn MessageHost(_props: MessageHostProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    host(Kind::Message, false)
}

/// Props of [`NotificationHost`] (no fields).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NotificationHostProps {}

/// Renders notifications emitted by [`Notification`]. Place once near the app root.
#[component]
pub fn NotificationHost(_props: NotificationHostProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    host(Kind::Notification, true)
}

// Keep `NoticeOptions::new` available to Rust callers even though the command
// modules build options from JS objects.
#[allow(dead_code)]
fn _notice_options_new() -> NoticeOptions {
    NoticeOptions::new("Saved", NoticeTone::Success)
}
