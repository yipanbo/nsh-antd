//! Ant Design data-display components backed by `nsh/base` behavior:
//! Avatar, Tabs, Collapse, Tooltip, Popover, Tree.
//!
//! Behavior (keyboard, focus, popup placement, a11y) comes from `nsh/base`;
//! this module supplies the Ant Design look via tokens.

use nsh_core::prelude::*;

use crate::tokens;

// ---------------------------------------------------------------------------
// Avatar / AvatarGroup
// ---------------------------------------------------------------------------

/// AntD `Avatar`: a person's picture with an initials fallback.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarProps {
    /// The person's name: drives the initials fallback and the a11y label.
    pub name: Prop<SharedString>,
    /// Avatar diameter in points (AntD default 32).
    #[prop(default = 32.0)]
    pub size: Prop<f32>,
}

#[component]
pub fn Avatar(props: AvatarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let size = props.size.get();
    nsh_base::avatar()
        .name(move || Some(props.name.get()))
        .size(px(size))
        .fallback_style(|s| {
            s.bg(tokens::primary())
                .text_color(tokens::text_on_fill())
                .text_size(px(size * 0.4))
                .rounded_full()
        })
}

/// Props of [`AvatarGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarGroupProps {
    #[prop(default = 32.0)]
    pub size: Prop<f32>,
    /// Overlap between avatars in points.
    #[prop(default = 8.0)]
    pub overlap: Prop<f32>,
    pub children: Prop<Children>,
}

#[component]
pub fn AvatarGroup(props: AvatarGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let overlap = props.overlap.get();
    nsh_base::avatar_group()
        .flex_row()
        .gap(px(-overlap))
        .child(props.children)
}

// ---------------------------------------------------------------------------
// Tabs / Tab
// ---------------------------------------------------------------------------

/// Props of [`Tab`] (AntD tab pane header).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabProps {
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub selected: Prop<bool>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events of [`Tab`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabEvent {
    Press,
}

#[component]
pub fn Tab(props: TabProps, cx: Scope<TabEvent>) -> impl IntoElement {
    let selected = props.selected.get();
    nsh_base::tab()
        .selected(props.selected)
        .disabled(props.disabled)
        .on_press(move |_: &()| cx.emit(TabEvent::Press))
        .px(px(16.0))
        .h(px(40.0))
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .text_size(px(tokens::FONT_SIZE))
        .text_color(move || if selected { tokens::primary() } else { tokens::text_secondary() })
        .child(nsh_core::element::text(move || props.label.get()))
}

/// Props of [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// AntD variant: "line" (underlined) or "pill".
    #[prop(default)]
    pub variant: Prop<TabsVariant>,
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TabsVariant {
    #[default]
    Line,
    Pill,
}

#[component]
pub fn Tabs(props: TabsProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let pill = props.variant.get() == TabsVariant::Pill;
    let mut el = nsh_base::tabs()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .border_b(px(1.0))
        .border_color(tokens::border());
    if !pill {
        el = el.indicator_style(|s| s.h(px(2.0)).bg(tokens::primary()).rounded_full());
    }
    el.child(props.children)
}

// ---------------------------------------------------------------------------
// Collapse (Accordion)
// ---------------------------------------------------------------------------

/// Props of [`Collapse`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapseProps {
    /// Open panel keys (controlled).
    pub value: Prop<Vec<SharedString>>,
    /// Allow several panels open at once.
    #[prop(default)]
    pub multiple: Prop<bool>,
    pub children: Prop<Children>,
}

/// Events of [`Collapse`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CollapseEvent {
    #[args(value)]
    Change(Vec<SharedString>),
}

#[component]
pub fn Collapse(props: CollapseProps, cx: Scope<CollapseEvent>) -> impl IntoElement {
    nsh_base::accordion()
        .value(props.value)
        .multiple(props.multiple)
        .on_change(move |v: &Vec<SharedString>| cx.emit(CollapseEvent::Change(v.clone())))
        .flex_col()
        .gap(px(8.0))
        .child(props.children)
}

/// Props of [`CollapseItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapseItemProps {
    pub key: Prop<SharedString>,
    pub title: Prop<SharedString>,
    pub children: Prop<Children>,
}

#[component]
pub fn CollapseItem(props: CollapseItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::accordion_item()
        .value(props.key)
        .child(
            nsh_base::accordion_header()
                .child(
                    nsh_base::accordion_trigger()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .h(px(48.0))
                        .px(px(16.0))
                        .bg(tokens::fill())
                        .rounded_md()
                        .text_size(px(tokens::FONT_SIZE))
                        .text_color(tokens::text())
                        .child(nsh_core::element::text(move || props.title.get())),
                ),
        )
        .child(
            nsh_base::accordion_panel()
                .px(px(16.0))
                .py(px(12.0))
                .child(props.children),
        )
}

// ---------------------------------------------------------------------------
// Tooltip / Popover
// ---------------------------------------------------------------------------

/// Props of [`Tooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProps {
    /// Text shown in the bubble.
    pub title: Prop<SharedString>,
    /// Hover delay in milliseconds (AntD default 100).
    #[prop(default = 100.0)]
    pub delay: Prop<f64>,
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The trigger element.
    pub children: Prop<Children>,
}

#[component]
pub fn Tooltip(props: TooltipProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let title = props.title.get();
    view()
        .tooltip(
            nsh_base::tooltip()
                .delay(props.delay)
                .disabled(props.disabled)
                .child(
                    view()
                        .px(px(8.0))
                        .py(px(5.0))
                        .bg(tokens::background_elevated())
                        .text_color(tokens::text_on_fill())
                        .text_size(px(12.0))
                        .rounded_md()
                        .child(nsh_core::element::text(move || title.clone())),
                ),
        )
        .child(props.children)
}

/// Props of [`Popover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverProps {
    pub title: Prop<Option<SharedString>>,
    #[prop(default)]
    pub trigger: Prop<Option<Slot>>,
    pub children: Prop<Children>,
}

#[component]
pub fn Popover(props: PopoverProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let mut bubble = view()
        .min_w(px(177.0))
        .max_w(px(320.0))
        .bg(tokens::background_elevated())
        .rounded_md();
    if let Some(title) = props.title.get() {
        bubble = bubble.child(
            view()
                .px(px(16.0))
                .pt(px(12.0))
                .pb(px(8.0))
                .text_size(px(14.0))
                .text_color(tokens::text())
                .child(nsh_core::element::text(title)),
        );
    }
    let mut el = nsh_base::popover()
        .popup_style(|s| {
            s.shadow_lg()
                .border(px(1.0))
                .border_color(tokens::border())
        });
    if let Some(trigger) = props.trigger.get() {
        el = el.trigger(trigger.element());
    }
    el.child(bubble.px(px(16.0)).py(px(12.0)).child(props.children))
}

// ---------------------------------------------------------------------------
// Tree
// ---------------------------------------------------------------------------

/// A node of [`Tree`] data.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TreeNode {
    pub key: SharedString,
    pub title: SharedString,
    #[prop(default)]
    pub children: Vec<TreeNode>,
}

/// Props of [`Tree`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeProps {
    pub tree_data: Prop<Vec<TreeNode>>,
}

/// Events of [`Tree`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreeEvent {
    #[args(key)]
    Select(SharedString),
}

fn to_base_nodes(nodes: &[TreeNode]) -> Vec<nsh_base::TreeItem> {
    nodes
        .iter()
        .map(|node| {
            let mut item = nsh_base::TreeItem::new(node.key.clone(), node.title.clone());
            if !node.children.is_empty() {
                item = item.children(to_base_nodes(&node.children));
            }
            item
        })
        .collect()
}

#[component]
pub fn Tree(props: TreeProps, cx: Scope<TreeEvent>) -> impl IntoElement {
    nsh_base::tree()
        .items(move || to_base_nodes(&props.tree_data.get()))
        .h(px(320.0))
        .on_selected_change(move |key: &SharedString| cx.emit(TreeEvent::Select(key.clone())))
        .item_style(|s| s.text_size(px(tokens::FONT_SIZE)).text_color(tokens::text()))
}
