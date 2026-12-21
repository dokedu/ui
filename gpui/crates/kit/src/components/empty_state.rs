//! What a list or page shows when there's nothing in it yet: an icon, what's missing, and the action that
//! fills it.
//!
//! ```ignore
//! EmptyState::new("No messages")
//!     .icon(Icon::Inbox)
//!     .description("New messages show up here.")
//!     .action(Button::new("compose", "Compose").variant(Variant::Solid))
//! ```

use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled, Window, div, px,
    svg,
};
use smallvec::SmallVec;
use strata::{Layout, LayoutStyle};

use crate::components::icon::Icon;
use crate::components::wrapped_text::WrappedText;
use crate::theme::colors;
use crate::tokens::{Material, Radius};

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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let align = |d: gpui_kit::Div| if self.start { d.items_start() } else { d.items_center() };
        let mut top = align(div().flex().flex_col().gap(px(12.)));
        if let Some(icon) = self.icon {
            let radius = Radius::Lg.px();
            top = top.child(
                div()
                    .relative()
                    .size(px(40.))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(radius)
                    .bg(c.layer[2])
                    .shadow(c.material_shadows(Material::Small))
                    .child(c.material_edge(radius, None))
                    .child(svg().path(icon.path()).size(px(20.)).text_color(c.fg_subtle)),
            );
        }
        let mut text = align(div().flex().flex_col().gap(px(4.)));
        text = text.child(
            div()
                .text_size(px(16.))
                .line_height(px(24.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c.fg_strong)
                .when_center(!self.start)
                .child(self.title),
        );
        if let Some(description) = self.description {
            text =
                text.child(div().text_color(c.fg_subtle).when_center(!self.start).child(WrappedText::new(description)));
        }
        top = top.child(text);
        let mut root = align(div().flex().flex_col().w_full().max_w(px(384.)).gap(px(20.))).child(top);
        if !self.actions.is_empty() {
            root = root.child(div().flex().flex_wrap().items_center().gap(px(8.)).children(self.actions));
        }
        self.layout.apply(root)
    }
}

trait CenterText {
    fn when_center(self, center: bool) -> Self;
}

impl CenterText for gpui_kit::Div {
    fn when_center(self, center: bool) -> Self {
        if center { self.text_center() } else { self }
    }
}
