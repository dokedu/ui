//! A pill: a sunken track of options where the selected one sits raised on it. It's the shared look of
//! `Segmented` and the pill variant of `Tabs`; apps usually reach for those two, which add their meaning.
//!
//! Arrow keys move focus between the items (Home and End jump to the ends); Enter or Space selects.
//!
//! ```ignore
//! Pill::new("view")
//!     .item(PillItem::new("Inbox").leading(Icon::Inbox))
//!     .item(PillItem::new("Invites").trailing("3"))
//!     .item(PillItem::icon(Icon::Users, "People"))
//!     .selected(self.view)
//!     .on_change(cx.listener(|this, ix: &usize, _, cx| { this.view = *ix; cx.notify() }))
//! ```

use std::rc::Rc;

use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled, Window,
    base, div, prelude::*, px,
};
use strata::{Layout, LayoutStyle, drop_shadow, halo};

use crate::components::icon::{Icon, icon_svg};
use crate::components::roving;
use crate::theme::colors;
use crate::tokens::{Radius, Size};

/// One option in a `Pill`, `Segmented` or pill `Tabs`.
pub struct PillItem {
    pub(crate) label: SharedString,
    pub(crate) leading: Option<Icon>,
    pub(crate) trailing: Option<SharedString>,
    pub(crate) icon_only: bool,
    pub(crate) disabled: bool,
}

impl PillItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), leading: None, trailing: None, icon_only: false, disabled: false }
    }
    /// Same as `new`; reads better for text-only options next to `icon(..)`.
    pub fn label(label: impl Into<SharedString>) -> Self {
        Self::new(label)
    }
    /// An icon-only, square option. The label is read to screen readers.
    pub fn icon(icon: Icon, label: impl Into<SharedString>) -> Self {
        Self { leading: Some(icon), icon_only: true, ..Self::new(label) }
    }
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    /// Quiet text after the label, like a count.
    pub fn trailing(mut self, text: impl Into<SharedString>) -> Self {
        self.trailing = Some(text.into());
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

pub(crate) type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Pill {
    id: ElementId,
    items: Vec<PillItem>,
    selected: usize,
    size: Size,
    disabled: bool,
    select_on_focus: bool,
    on_change: Option<ChangeHandler>,
    layout: LayoutStyle,
}

impl Pill {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selected: 0,
            size: Size::Md,
            disabled: false,
            select_on_focus: false,
            on_change: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn item(mut self, item: PillItem) -> Self {
        self.items.push(item);
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = PillItem>) -> Self {
        self.items.extend(items);
        self
    }
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }
    /// `Md` (28px items) or `Sm` (24px items).
    pub fn size(mut self, size: Size) -> Self {
        self.size = match size {
            Size::Lg => Size::Md,
            Size::Inline => Size::Sm,
            other => other,
        };
        self
    }
    /// Disables every item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Selects the item the arrow keys move to, like tabs. Off by default: Enter or Space selects.
    pub(crate) fn select_on_focus(mut self) -> Self {
        self.select_on_focus = true;
        self
    }
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
    pub(crate) fn on_change_rc(mut self, handler: Option<ChangeHandler>) -> Self {
        self.on_change = handler;
        self
    }
}

impl Layout for Pill {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Pill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let item_height = if self.size == Size::Sm { px(24.) } else { px(28.) };
        let pad = if self.size == Size::Sm { px(6.) } else { px(8.) };
        let enabled: Vec<bool> = self.items.iter().map(|i| !i.disabled && !self.disabled).collect();
        let handles = roving::handles(&self.id, &enabled, self.selected, window, cx);
        // Only report real changes: clicking the selected item again does nothing
        let selected_now = self.selected;
        let on_change: Option<ChangeHandler> = self.on_change.map(|h| {
            Rc::new(move |ix: &usize, w: &mut Window, cx: &mut App| {
                if *ix != selected_now {
                    h(ix, w, cx)
                }
            }) as ChangeHandler
        });

        let mut track = div()
            .id(self.id.clone())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.))
            .p(px(2.))
            .rounded(Radius::Lg.px())
            .bg(c.tint_subtle_solid)
            .on_key_down(roving::on_key(
                handles.clone(),
                enabled.clone(),
                if self.select_on_focus { on_change.clone() } else { None },
            ));

        for (ix, item) in self.items.into_iter().enumerate() {
            let selected = ix == self.selected;
            let disabled = !enabled[ix];
            let group = SharedString::from(format!("pill-{}-{ix}", self.id));
            let text = if selected { c.fg_strong } else { c.fg_subtle };
            let hover_text = c.fg_strong;
            let handler = on_change.clone();
            let focus = &handles[ix];
            let show_ring = focus.is_focused(window) && window.last_input_was_keyboard();

            let mut button =
                base::Button::new(ElementId::NamedChild(self.id.clone().into(), format!("item-{ix}").into()))
                    .track_focus(focus)
                    .tab_stop(focus.tab_stop)
                    .selected(selected)
                    .disabled(disabled)
                    .group(group.clone())
                    .relative()
                    .h(item_height)
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(4.))
                    .rounded(Radius::Md.px())
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .whitespace_nowrap()
                    .text_color(text)
                    .when(disabled, |b| b.opacity(0.4))
                    .when(!disabled, |b| b.hover(move |s| s.text_color(hover_text)))
                    .on_click(move |_, window, cx| {
                        if let Some(handler) = &handler {
                            handler(&ix, window, cx);
                        }
                    });
            if item.icon_only {
                button = button.w(item_height).accessibility_label(item.label.clone());
            } else {
                button = button.px(pad);
            }
            if selected {
                button = button
                    .bg(c.layer[3])
                    .shadow(vec![drop_shadow(1., 1., c.shadow_layer), drop_shadow(0.5, 1., c.shadow_layer)]);
            }
            if let Some(icon) = item.leading {
                let svg = icon_svg(icon.path(), text);
                button = button.child(if disabled {
                    svg
                } else {
                    svg.group_hover(group, move |s| s.text_color(hover_text))
                });
            }
            if !item.icon_only {
                button = button.child(div().px(px(2.)).child(super::wrapped_text::label(item.label, false)));
            }
            if let Some(trailing) = item.trailing {
                button = button.child(div().text_color(c.fg_weak).child(super::wrapped_text::label(trailing, false)));
            }
            if show_ring {
                button = button.child(halo(Radius::Md.px(), 0., 2., c.ring_strong));
            }
            track = track.child(button);
        }
        self.layout.apply(track)
    }
}
