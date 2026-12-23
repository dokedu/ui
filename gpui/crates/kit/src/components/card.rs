//! A raised box that groups related content, with an optional header (title, description, actions) and
//! footer. `flush()` drops the body padding for content that brings its own, like a list.
//!
//! ```ignore
//! Card::new()
//!     .title("Members")
//!     .description("People in this workspace")
//!     .action(Button::new("invite", "Invite").size(Size::Sm).leading(Icon::Plus))
//!     .child(Text::new("Invite people by email or share a link.").color(Fg::Subtle))
//!     .footer(Button::new("cancel", "Cancel"))
//!     .footer(Button::new("save", "Save").variant(Variant::Solid))
//! ```

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};
use smallvec::SmallVec;

use crate::components::wrapped_text::WrappedText;
use crate::theme::colors;
use crate::tokens::{Material, Radius};

#[derive(IntoElement)]
pub struct Card {
    header: Option<AnyElement>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    actions: SmallVec<[AnyElement; 2]>,
    footer: SmallVec<[AnyElement; 2]>,
    flush: bool,
    children: SmallVec<[AnyElement; 2]>,
    layout: LayoutStyle,
}

impl Card {
    pub fn new() -> Self {
        Self {
            header: None,
            title: None,
            description: None,
            actions: SmallVec::new(),
            footer: SmallVec::new(),
            flush: false,
            children: SmallVec::new(),
            layout: LayoutStyle::default(),
        }
    }
    /// Replace the title and description while keeping the actions beside them.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// A control at the end of the header, like a small button. Call again for more.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
    /// A control in the footer, right-aligned. Call again for more.
    pub fn footer(mut self, element: impl IntoElement) -> Self {
        self.footer.push(element.into_any_element());
        self
    }
    /// No body padding, and a line under the header, for lists and tables.
    pub fn flush(mut self) -> Self {
        self.flush = true;
        self
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for Card {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let radius = Radius::Xl.px();
        let line = || div().h(px(1.)).w_full().flex_none().bg(c.border_subtle);
        let has_header =
            self.header.is_some() || self.title.is_some() || self.description.is_some() || !self.actions.is_empty();

        let mut card = div()
            .relative()
            .flex()
            .flex_col()
            .min_w_0()
            .rounded(radius)
            .bg(c.layer[2])
            .shadow(c.material_shadows(Material::Large))
            .child(c.material_edge(radius, None));

        if has_header {
            let mut heading = div().flex().flex_col().min_w_0().gap(px(2.));
            if let Some(title) = self.title {
                heading = heading.child(
                    div().font_weight(FontWeight::MEDIUM).text_color(c.fg_strong).child(WrappedText::new(title)),
                );
            }
            if let Some(description) = self.description {
                heading = heading.child(div().text_color(c.fg_subtle).child(WrappedText::new(description)));
            }
            let mut header = div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(12.))
                .px(px(16.))
                .pt(px(16.))
                .child(self.header.unwrap_or_else(|| heading.into_any_element()));
            if self.flush {
                header = header.pb(px(12.));
            }
            if !self.actions.is_empty() {
                header = header
                    .child(div().my(px(-2.)).flex().flex_none().items_center().gap(px(8.)).children(self.actions));
            }
            card = card.child(header);
            if self.flush {
                card = card.child(line());
            }
        }

        if !self.children.is_empty() {
            let body = div().flex().flex_col().min_w_0().flex_1();
            let body = match (self.flush, has_header) {
                (true, _) => body,
                (false, true) => body.px(px(16.)).pt(px(12.)).pb(px(16.)),
                (false, false) => body.p(px(16.)),
            };
            card = card.child(body.children(self.children));
        }

        if !self.footer.is_empty() {
            card = card.child(line()).child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(8.))
                    .px(px(16.))
                    .py(px(12.))
                    .rounded_b(radius)
                    .bg(c.tint_subtle)
                    .children(self.footer),
            );
        }
        self.layout.apply(card)
    }
}
