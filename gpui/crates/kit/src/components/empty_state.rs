//! What a list or page shows when there's nothing in it yet: an icon, what's missing, and the action that
//! fills it.
//!
//! ```ignore
//! EmptyState::new("No messages")
//!     .icon(Icon::Inbox)
//!     .description("New messages show up here.")
//!     .action(Button::new("compose", "Compose").variant(Variant::Solid))
//! ```

use foundation::{Layout, LayoutStyle};
use gpui_kit::{AnyElement, App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled, Window, div, px};
use smallvec::SmallVec;

use crate::components::{Icon, Text, ToneIcon, ToneIconSize, ToneIconVariant};
use crate::tokens::{Fg, TextSize, Weight};

#[derive(IntoElement)]
pub struct EmptyState {
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<Icon>,
    start: bool,
    actions: SmallVec<[AnyElement; 2]>,
    layout: LayoutStyle,
}

impl EmptyState {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            icon: None,
            start: false,
            actions: SmallVec::new(),
            layout: LayoutStyle::default(),
        }
    }
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// Shown in a small raised tile above the title.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Aligns everything to the start instead of centering it.
    pub fn align_start(mut self) -> Self {
        self.start = true;
        self
    }
    /// A button below the text. Call again for more.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl Layout for EmptyState {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let align = |d: gpui_kit::Div| if self.start { d.items_start() } else { d.items_center().text_center() };
        let mut top = align(div().flex().flex_col().gap(px(12.)));
        if let Some(icon) = self.icon {
            top = top.child(ToneIcon::new(icon).variant(ToneIconVariant::Outline).size(ToneIconSize::Lg));
        }
        let mut text = align(div().flex().flex_col().gap(px(4.)))
            .child(Text::new(self.title).pretty().size(TextSize::Base).weight(Weight::Medium).color(Fg::Strong));
        if let Some(description) = self.description {
            text = text.child(Text::new(description).pretty().color(Fg::Subtle));
        }
        top = top.child(text);
        let mut root = align(div().flex().flex_col().w_full().max_w(px(384.)).gap(px(20.))).child(top);
        if !self.actions.is_empty() {
            root = root.child(div().flex().flex_wrap().items_center().gap(px(8.)).children(self.actions));
        }
        self.layout.apply(root)
    }
}
