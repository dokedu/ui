//! Joins related buttons into one row, like text alignment, previous/next, or a split action. Only the
//! outer corners stay round. Adjacent members overlap by a pixel and share one edge.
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

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Styled, Window,
    div, prelude::*, px,
};

use crate::components::button::{Attached, Button};
use crate::components::dropdown::Dropdown;
use crate::tokens::{Material, Radius};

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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let last = self.members.len().saturating_sub(1);
        let mut outline = false;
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
                let mut join = |b: Button| {
                    outline |= attached != Attached::Alone && b.is_outline();
                    b.attached(attached)
                };
                let child = match member {
                    Member::Button(b) => join(*b).into_any_element(),
                    Member::Dropdown(d) => (*d).map_trigger(join).into_any_element(),
                };
                if ix == 0 { child } else { div().flex().flex_none().ml(px(-1.)).child(child).into_any_element() }
            })
            .collect();
        let c = crate::theme::colors(window, cx);
        let radius = Radius::Lg.px();
        let group = div()
            .id(self.id)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .when(outline, |d| {
                d.rounded(radius)
                    .bg(c.layer[2])
                    .shadow(c.material_shadows(Material::Small))
                    .child(c.material_edge(radius, None))
            })
            .children(children);
        self.layout.apply(group)
    }
}
