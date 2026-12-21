//! The page area next to a `Sidebar`: a raised panel inset from the window edge, with a fixed header row
//! and a body that scrolls on its own (the page never scrolls as a whole).
//!
//! ```ignore
//! Stack::row().size_full()
//!     .child(Sidebar::new("main")...)
//!     .child(ContentShell::new("inbox")
//!         .header(Text::new("Inbox").weight(Weight::Medium).color(Fg::Strong).flex_1())
//!         .header(Button::new("new", "New").size(Size::Sm).variant(Variant::Solid))
//!         .child(Stack::column().p(Space::S4).gap(Space::S3).children(rows)))
//! ```

use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use smallvec::SmallVec;
use strata::{Layout, LayoutStyle};

use crate::theme::colors;
use crate::tokens::{Material, Radius};

#[derive(IntoElement)]
pub struct ContentShell {
    id: ElementId,
    inset_top: bool,
    inset_left: bool,
    corner: Radius,
    header: SmallVec<[AnyElement; 2]>,
    children: SmallVec<[AnyElement; 2]>,
    layout: LayoutStyle,
}

impl ContentShell {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            inset_top: true,
            inset_left: false,
            corner: Radius::None,
            header: SmallVec::new(),
            children: SmallVec::new(),
            layout: LayoutStyle::default(),
        }
    }
    /// Leaves a gap above the panel. On by default; turn it off when a toolbar sits above.
    pub fn inset_top(mut self, inset: bool) -> Self {
        self.inset_top = inset;
        self
    }
    /// Leaves a gap left of the panel. Off by default: a sidebar next to it brings its own.
    pub fn inset_left(mut self, inset: bool) -> Self {
        self.inset_left = inset;
        self
    }
    /// Rounds the outer corners, for a shell inside a framed preview: it follows the frame's corners
    /// instead of covering them. Square by default, against the window edge.
    pub fn radius(mut self, radius: Radius) -> Self {
        self.corner = radius;
        self
    }
    /// Adds to the 48px header row (items are centered, 8px apart). Without a header there's no row.
    pub fn header(mut self, element: impl IntoElement) -> Self {
        self.header.push(element.into_any_element());
        self
    }
}

impl Layout for ContentShell {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for ContentShell {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ContentShell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let radius = Radius::Xl.px();
        let mut panel = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .min_w_0()
            .rounded(radius)
            .bg(c.layer[1])
            .shadow(c.material_shadows(Material::Medium))
            .child(c.material_edge(radius, None));
        if !self.header.is_empty() {
            panel = panel.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .h(px(48.))
                    .px(px(16.))
                    .border_b_1()
                    .border_color(c.border_subtle)
                    .children(self.header),
            );
        }
        // The body clips to the panel's corners: scrolled content passes under the header, not over the edge
        panel = panel.child(
            div()
                .id(ElementId::NamedChild(self.id.clone().into(), "body".into()))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .rounded_b(radius)
                .children(self.children),
        );

        let main = div()
            .id(self.id)
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .min_w_0()
            .rounded(self.corner.px())
            .bg(c.layer[0])
            .pr(px(8.))
            .pb(px(8.))
            .pt(if self.inset_top { px(8.) } else { px(0.) })
            .pl(if self.inset_left { px(8.) } else { px(0.) })
            .child(panel);
        self.layout.apply(main)
    }
}
