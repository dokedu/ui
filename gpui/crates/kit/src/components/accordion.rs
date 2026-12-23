//! Stacked sections that open in place, on gpui-base's Accordion. Single (the default) keeps one section
//! open at a time and lets it close again; `multiple()` allows any number. Controlled: pass the open values
//! and update them in `on_change`. Triggers open with a click, Enter or Space; Up and Down move between them,
//! Home and End jump to the ends; content grows in.
//!
//! ```ignore
//! Accordion::new("settings")
//!     .open(self.open.clone())
//!     .on_change(cx.listener(|this, open: &Vec<SharedString>, _, cx| { this.open = open.clone(); cx.notify() }))
//!     .item(AccordionItem::new("general", "General").child(Text::new("The workspace name and icon.")))
//!     .item(AccordionItem::new("members", "Members").leading(Icon::Users).trailing("12").child(...))
//!     .item(AccordionItem::new("danger", "Danger zone").disabled(true).child(...))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle, halo};
use gpui_kit::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement, RenderOnce, SharedString, Styled, Transformation, Window, base, base::TestSupportExt as _, div,
    percentage, px, svg,
};
use smallvec::SmallVec;

use crate::components::icon::{Chevron, ChevronDirection, ICON_SIZE, Icon};
use crate::components::motion::{openness, reveal, turn};
use crate::components::roving;
use crate::theme::colors;
use crate::tokens::Radius;

type ChangeHandler = Rc<dyn Fn(&Vec<SharedString>, &mut Window, &mut App)>;

/// One section: a trigger row and the content it shows.
pub struct AccordionItem {
    value: SharedString,
    title: SharedString,
    leading: Option<Icon>,
    trailing: Option<SharedString>,
    disabled: bool,
    children: SmallVec<[AnyElement; 2]>,
}

impl AccordionItem {
    /// `value` identifies the section in the open list and is its trigger's id.
    pub fn new(value: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            title: title.into(),
            leading: None,
            trailing: None,
            disabled: false,
            children: SmallVec::new(),
        }
    }
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    /// Quiet text before the chevron, like a count.
    pub fn trailing(mut self, text: impl Into<SharedString>) -> Self {
        self.trailing = Some(text.into());
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for AccordionItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    items: Vec<AccordionItem>,
    open: Vec<SharedString>,
    multiple: bool,
    collapsible: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
    layout: LayoutStyle,
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            open: Vec::new(),
            multiple: false,
            collapsible: true,
            disabled: false,
            on_change: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn item(mut self, item: AccordionItem) -> Self {
        self.items.push(item);
        self
    }
    /// The values of the open sections.
    pub fn open<S: Into<SharedString>>(mut self, open: impl IntoIterator<Item = S>) -> Self {
        self.open = open.into_iter().map(Into::into).collect();
        self
    }
    /// Lets any number of sections be open.
    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }
    /// In single mode, allow closing the current item without opening another (default true).
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// The id of a section's content, for tests. The trigger's id is the section's value.
    pub fn panel_id(id: impl Into<ElementId>, value: impl Into<SharedString>) -> ElementId {
        ElementId::NamedChild(std::sync::Arc::new(id.into()), format!("{}-panel", value.into()).into())
    }
    /// Called with the open values after a trigger is used.
    pub fn on_change(mut self, handler: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Layout for Accordion {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let radius = Radius::Lg.px();
        let count = self.items.len();
        let focus_key = |value: &SharedString| {
            ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), format!("{value}-focus").into())
        };
        let handles: Vec<FocusHandle> = self
            .items
            .iter()
            .map(|item| window.use_keyed_state(focus_key(&item.value), cx, |_, cx| cx.focus_handle()).read(cx).clone())
            .collect();
        let enabled: Vec<bool> = self.items.iter().map(|item| !(self.disabled || item.disabled)).collect();
        // Like reka-ui: Up and Down move between the enabled triggers and wrap, Home and End jump to the ends
        let on_key = {
            let (handles, enabled) = (handles.clone(), enabled.clone());
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let key = event.keystroke.key.as_str();
                if !matches!(key, "up" | "down" | "home" | "end") {
                    return;
                }
                let Some(from) = handles.iter().position(|h| h.is_focused(window)) else { return };
                let Some(to) = roving::step(&enabled, from, key) else { return };
                cx.stop_propagation();
                handles[to].focus(window, cx);
            }
        };
        let mut root = base::Accordion::new(self.id.clone()).flex().flex_col().on_key_down(on_key);

        for (ix, item) in self.items.into_iter().enumerate() {
            let open = self.open.contains(&item.value);
            let disabled = self.disabled || item.disabled;
            let key = |part: &str| {
                ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), format!("{}-{part}", item.value).into())
            };
            let progress = openness(key("open"), open, window, cx);
            let turned = turn(key("turn"), open, window, cx);

            let focus = handles[ix].clone();
            let show_ring = focus.is_focused(window) && window.last_input_was_keyboard();

            let next = {
                let (value, current, multiple) = (item.value.clone(), self.open.clone(), self.multiple);
                move |open: bool| -> Vec<SharedString> {
                    match (multiple, open) {
                        (true, true) => current.iter().cloned().chain([value.clone()]).collect(),
                        (true, false) => current.iter().filter(|v| **v != value).cloned().collect(),
                        (false, true) => vec![value.clone()],
                        (false, false) => Vec::new(),
                    }
                }
            };
            let handler = self.on_change.clone().filter(|_| self.multiple || self.collapsible || !open);

            let mut trigger = base::AccordionTrigger::new(ElementId::Name(item.value.clone()))
                .open(open)
                .disabled(disabled)
                .on_change(move |open, _, window, cx| {
                    if let Some(handler) = &handler {
                        handler(&next(open), window, cx);
                    }
                })
                .relative()
                .flex()
                .flex_1()
                .items_center()
                .gap(px(8.))
                .min_h(px(40.))
                .py(px(8.))
                .rounded(radius)
                .body_text(crate::typography(cx))
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c.fg_strong);
            if !disabled {
                trigger = trigger.track_focus(&focus.clone().tab_stop(true));
            } else {
                trigger = trigger.opacity(0.4);
            }
            if let Some(icon) = item.leading {
                trigger = trigger.child(svg().path(icon.path()).size(ICON_SIZE).flex_none().text_color(c.fg_subtle));
            }
            trigger = trigger
                .child(div().flex_1().min_w_0().child(crate::components::wrapped_text::WrappedText::new(item.title)));
            if let Some(trailing) = item.trailing {
                trigger = trigger.child(
                    div()
                        .flex_none()
                        .font_weight(FontWeight::NORMAL)
                        .text_color(c.fg_subtle)
                        .child(crate::components::wrapped_text::label(trailing, false)),
                );
            }
            // The chevron turns over as the section opens
            trigger = trigger.child(
                svg()
                    .path(Chevron::path(ChevronDirection::Down))
                    .size(ICON_SIZE)
                    .flex_none()
                    .text_color(c.fg_weak)
                    .with_transformation(Transformation::rotate(percentage(turned * 0.5))),
            );
            if show_ring {
                trigger = trigger.child(halo(radius, 0., 2., c.ring_strong));
            }

            let content = div()
                .id(Self::panel_id(self.id.clone(), item.value.clone()))
                .test_support()
                .pb(px(12.))
                .body_text(crate::typography(cx))
                .line_height(px(20.))
                .text_color(c.fg_subtle)
                .children(item.children)
                .into_any_element();
            let panel = reveal(key("reveal"), progress, content);

            let mut section = div().flex().flex_col().child(base::AccordionHeader::new(trigger).flex());
            if let Some(panel) = panel {
                section = section.child(panel);
            }
            if ix + 1 < count {
                section = section.child(div().h(px(1.)).w_full().bg(c.border_subtle));
            }
            root = root.child(section);
        }
        self.layout.apply(root)
    }
}
