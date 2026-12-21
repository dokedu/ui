//! Joins related buttons into one row, like text alignment, previous/next, or a split action. Only the
//! outer corners stay round. Buttons sit 1px apart, so the edges of neighbouring outline buttons meet in a
//! single line.
//!
//! ```ignore
//! ButtonGroup::new("alignment")
//!     .button(Button::new("left", "Left").selected(self.align == 0).on_click(...))
//!     .button(Button::new("center", "Center"))
//!     .button(Button::new("right", "Right"))
//!
//! // A split action: the main button and a menu of related ones
//! ButtonGroup::new("invite")
//!     .button(Button::new("invite", "Invite").variant(Variant::Solid))
//!     .dropdown(Dropdown::new("invite-more", Button::icon("invite-more-trigger", ...)).item(...))
//! ```

use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Styled, Window,
    div, px,
};
use strata::{Layout, LayoutStyle};

use crate::components::button::{Attached, Button};
use crate::components::dropdown::Dropdown;

enum Member {
    Button(Box<Button>),
    Dropdown(Box<Dropdown>),
}

#[derive(IntoElement)]
pub struct ButtonGroup {
    id: ElementId,
    members: Vec<Member>,
    layout: LayoutStyle,
}

impl ButtonGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), members: Vec::new(), layout: LayoutStyle::default() }
    }
    pub fn button(mut self, button: Button) -> Self {
        self.members.push(Member::Button(Box::new(button)));
        self
    }
    /// A dropdown whose trigger joins the group, for split actions.
    pub fn dropdown(mut self, dropdown: Dropdown) -> Self {
        self.members.push(Member::Dropdown(Box::new(dropdown)));
        self
    }
}

impl Layout for ButtonGroup {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let last = self.members.len().saturating_sub(1);
        let children: Vec<AnyElement> = self
            .members
            .into_iter()
            .enumerate()
            .map(|(ix, member)| {
                let attached = match (ix, last) {
                    (_, 0) => Attached::Alone,
                    (0, _) => Attached::Start,
                    (i, l) if i == l => Attached::End,
                    _ => Attached::Middle,
                };
                match member {
                    Member::Button(b) => (*b).attached(attached).into_any_element(),
                    Member::Dropdown(d) => (*d).map_trigger(|b| b.attached(attached)).into_any_element(),
                }
            })
            .collect();
        self.layout.apply(div().id(self.id).flex().flex_none().items_center().gap(px(1.)).children(children))
    }
}
