//! Navigation and overlay components (batch 4).
//!
//! Behavior (popup positioning, focus, Escape, backdrop) comes from
//! `nsh/base`; this module applies the Ant Design look and tokens.

use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// Menu / Dropdown
// ---------------------------------------------------------------------------

/// An item of [`Menu`] / [`Dropdown`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct MenuItem {
    /// Unique key reported to the parent `onSelect`.
    pub key: SharedString,
    pub label: SharedString,
    #[prop(default)]
    pub disabled: bool,
    #[prop(default)]
    pub danger: bool,
}

/// Events of [`Menu`] and [`Dropdown`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuEvent {
    #[args(key)]
    Select(SharedString),
    #[args(open)]
    OpenChange(bool),
}

fn menu_item_view(item: &MenuItem, cx: Scope<MenuEvent>) -> impl IntoElement {
    let key = item.key.clone();
    let danger = item.danger;
    let disabled = item.disabled;
    let label = item.label.clone();
    nsh_base::menu_item()
        .disabled(disabled)
        .accessibility_label(label.clone())
        .on_select(move |_: &()| cx.emit(MenuEvent::Select(key.clone())))
        .hover(move |s| {
            if disabled {
                s
            } else if danger {
                s.bg(tokens::error().opacity(0.08))
            } else {
                s.bg(tokens::fill())
            }
        })
        .child(
            view()
                .px(px(12.0))
                .py(px(8.0))
                .text_size(px(tokens::FONT_SIZE))
                .text_color(if danger && !disabled {
                    tokens::error()
                } else {
                    tokens::text()
                })
                .child(nsh_core::element::text(move || label.clone())),
        )
}

/// Props of [`Menu`] (inline application menu).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuProps {
    pub items: Prop<Vec<MenuItem>>,
    #[prop(default = 240.0)]
    pub width: Prop<f32>,
}

#[component]
pub fn Menu(props: MenuProps, cx: Scope<MenuEvent>) -> impl IntoElement {
    let items = props.items.get();
    let mut el = view()
        .flex_col()
        .w(px(props.width.get()))
        .py(px(4.0))
        .bg(tokens::background_elevated())
        .border(px(1.0))
        .border_color(tokens::border())
        .rounded_md();
    for item in items.iter() {
        el = el.child(menu_item_view(item, cx));
    }
    el
}

/// Props of [`Dropdown`] (a trigger with a popup menu).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownProps {
    pub items: Prop<Vec<MenuItem>>,
    /// The trigger element.
    pub trigger: Prop<Option<Slot>>,
    #[prop(default = 180.0)]
    pub min_width: Prop<f32>,
}

#[component]
pub fn Dropdown(props: DropdownProps, cx: Scope<MenuEvent>) -> impl IntoElement {
    let items = props.items.get();
    let min_width = props.min_width.get();
    let mut content = view()
        .flex_col()
        .min_w(px(min_width))
        .py(px(4.0))
        .bg(tokens::background_elevated())
        .border(px(1.0))
        .border_color(tokens::border())
        .rounded_md()
        .shadow_lg();
    for item in items.iter() {
        content = content.child(menu_item_view(item, cx));
    }
    let mut el = nsh_base::menu()
        .popup_style(|s| s.bg(tokens::background_elevated()).rounded_md())
        .on_open_change(move |e: &nsh_base::MenuEvent| {
            if let nsh_base::MenuEvent::OpenChange(open, _) = e {
                cx.emit(MenuEvent::OpenChange(*open));
            }
        });
    if let Some(trigger) = props.trigger.get() {
        el = el.trigger(trigger.element());
    }
    el.child(content)
}

// ---------------------------------------------------------------------------
// Drawer (base sheet)
// ---------------------------------------------------------------------------

/// Which edge a [`Drawer`] slides from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DrawerPlacement {
    Left,
    #[default]
    Right,
    Top,
    Bottom,
}

/// Props of [`Drawer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerProps {
    pub open: Prop<Option<bool>>,
    #[prop(default)]
    pub placement: Prop<DrawerPlacement>,
    #[prop(default = 360.0)]
    pub width: Prop<f32>,
    #[prop(default = true)]
    pub closable: Prop<bool>,
    pub title: Prop<Option<SharedString>>,
    pub footer: Prop<Option<Slot>>,
    pub children: Prop<Children>,
}

/// Events of [`Drawer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrawerEvent {
    #[args(open)]
    OpenChange(bool),
}

fn placement(p: DrawerPlacement) -> Placement {
    match p {
        DrawerPlacement::Left => Placement::Left,
        DrawerPlacement::Right => Placement::Right,
        DrawerPlacement::Top => Placement::Top,
        DrawerPlacement::Bottom => Placement::Bottom,
    }
}

#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<DrawerEvent>) -> impl IntoElement {
    let mut panel = view().flex_col().bg(tokens::background_elevated());
    let title = props.title.get();
    if let Some(title) = title {
        panel = panel.child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(24.0))
                .py(px(16.0))
                .border_b(px(1.0))
                .border_color(tokens::border())
                .child(
                    view()
                        .text_size(px(16.0))
                        .font_weight(FontWeight(600))
                        .text_color(tokens::text())
                        .child(nsh_core::element::text(title)),
                ),
        );
    }
    panel = panel.child(
        view()
            .flex_1()
            .px(px(24.0))
            .py(px(16.0))
            .child(props.children),
    );
    if let Some(footer) = props.footer.get() {
        panel = panel.child(
            view()
                .flex_row()
                .justify_end()
                .gap(px(8.0))
                .px(px(24.0))
                .py(px(16.0))
                .border_t(px(1.0))
                .border_color(tokens::border())
                .child(footer.element()),
        );
    }
    nsh_base::sheet()
        .open(props.open)
        .side(placement(props.placement.get()))
        .popup_style(|s| s.bg(tokens::background_elevated()))
        .on_open_change(move |e: &nsh_base::SheetEvent| {
            if let nsh_base::SheetEvent::OpenChange(open, _) = e {
                cx.emit(DrawerEvent::OpenChange(*open));
            }
        })
        .child(panel)
}

// ---------------------------------------------------------------------------
// Modal (centered overlay view)
// ---------------------------------------------------------------------------

/// Props of [`Modal`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ModalProps {
    pub open: Prop<Option<bool>>,
    pub title: Prop<Option<SharedString>>,
    pub footer: Prop<Option<Slot>>,
    #[prop(default = 520.0)]
    pub width: Prop<f32>,
    #[prop(default = true)]
    pub closable: Prop<bool>,
    #[prop(default = true)]
    pub mask_closable: Prop<bool>,
    pub children: Prop<Children>,
}

/// Events of [`Modal`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModalEvent {
    #[args(open)]
    OpenChange(bool),
    Ok,
    Cancel,
}

#[component]
pub fn Modal(props: ModalProps, cx: Scope<ModalEvent>) -> impl IntoElement {
    let open = props.open.get().unwrap_or(false);
    if !open {
        return view();
    }
    let width = props.width.get();
    let mask_closable = props.mask_closable.get();
    let mut card = view()
        .flex_col()
        .w(px(width))
        .max_w(px(width))
        .bg(tokens::background_elevated())
        .rounded_lg()
        .shadow_lg();
    if let Some(title) = props.title.get() {
        card = card.child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(24.0))
                .pt(px(20.0))
                .child(
                    view()
                        .text_size(px(16.0))
                        .font_weight(FontWeight(600))
                        .text_color(tokens::text())
                        .child(nsh_core::element::text(title)),
                ),
        );
    }
    card = card.child(view().px(px(24.0)).py(px(16.0)).child(props.children));
    if let Some(footer) = props.footer.get() {
        card = card.child(
            view()
                .flex_row()
                .justify_end()
                .gap(px(8.0))
                .px(px(24.0))
                .pb(px(20.0))
                .child(footer.element()),
        );
    }
    let mut mask = view()
        .absolute()
        .inset(px(0.0))
        .bg(AdaptiveColor::rgb(0x000000, 0x000000).opacity(0.45))
        .items_center()
        .justify_center();
    if mask_closable {
        mask = mask.on_press(move |_: &()| cx.emit(ModalEvent::OpenChange(false)));
    }
    mask.child(card)
}

// ---------------------------------------------------------------------------
// Popconfirm
// ---------------------------------------------------------------------------

/// Props of [`Popconfirm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopconfirmProps {
    pub title: Prop<SharedString>,
    #[prop(default = "OK".into())]
    pub ok_text: Prop<SharedString>,
    #[prop(default = "Cancel".into())]
    pub cancel_text: Prop<SharedString>,
    #[prop(default = "primary".into())]
    pub ok_type: Prop<SharedString>,
    pub trigger: Prop<Option<Slot>>,
}

/// Events of [`Popconfirm`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PopconfirmEvent {
    Confirm,
    Cancel,
}

#[component]
pub fn Popconfirm(props: PopconfirmProps, cx: Scope<PopconfirmEvent>) -> impl IntoElement {
    let title = props.title.get();
    let ok_text = props.ok_text.get();
    let cancel_text = props.cancel_text.get();
    let bubble = view()
        .flex_col()
        .gap(px(12.0))
        .w(px(240.0))
        .bg(tokens::background_elevated())
        .border(px(1.0))
        .border_color(tokens::border())
        .rounded_md()
        .shadow_lg()
        .p(px(16.0))
        .child(
            view()
                .text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text())
                .child(nsh_core::element::text(move || title.clone())),
        )
        .child(
            view()
                .flex_row()
                .justify_end()
                .gap(px(8.0))
                .child(
                    nsh_base::button()
                        .child(nsh_core::element::text(ok_text.clone()))
                        .on_press(move |_: &()| cx.emit(PopconfirmEvent::Confirm))
                        .py(px(4.0))
                        .px(px(12.0))
                        .bg(tokens::primary())
                        .text_color(tokens::text_on_fill())
                        .rounded_md(),
                )
                .child(
                    nsh_base::button()
                        .child(nsh_core::element::text(cancel_text.clone()))
                        .on_press(move |_: &()| cx.emit(PopconfirmEvent::Cancel))
                        .py(px(4.0))
                        .px(px(12.0))
                        .bg(tokens::fill())
                        .text_color(tokens::text())
                        .rounded_md(),
                ),
        );
    let mut el =
        nsh_base::popover().popup_style(|s| s.bg(tokens::background_elevated()).rounded_md());
    if let Some(trigger) = props.trigger.get() {
        el = el.trigger(trigger.element());
    }
    el.child(bubble)
}

// ---------------------------------------------------------------------------
// Pagination (base pagination)
// ---------------------------------------------------------------------------

/// Props of [`Pagination`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationProps {
    pub page: Prop<u32>,
    pub total: Prop<u32>,
    #[prop(default = 5)]
    pub visible_pages: Prop<u32>,
    #[prop(default = false)]
    pub compact: Prop<bool>,
}

/// Events of [`Pagination`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaginationEvent {
    #[args(page)]
    Change(u32),
}

#[component]
pub fn Pagination(props: PaginationProps, cx: Scope<PaginationEvent>) -> impl IntoElement {
    nsh_base::pagination()
        .page(props.page)
        .total_pages(props.total)
        .visible_pages(props.visible_pages)
        .compact(props.compact)
        .item_style(|s| {
            s.text_size(px(tokens::FONT_SIZE))
                .text_color(tokens::text())
                .px(px(10.0))
                .py(px(6.0))
                .rounded_md()
        })
        .on_change(move |p: &u32| cx.emit(PaginationEvent::Change(*p)))
}
