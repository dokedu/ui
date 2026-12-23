//! The page area next to a `Sidebar`: a raised panel inset from the window edge, with a fixed header row
//! and a body that scrolls on its own (the page never scrolls as a whole).
//!
//! ```ignore
//! AppShell::new("app", Sidebar::new("main"), ContentShell::new("inbox")
//!         .title("Inbox")
//!         .header(Button::new("new", "New").size(Size::Sm).variant(Variant::Solid))
//!         .child(Stack::column().p(Space::S4).gap(Space::S3).children(rows)))
//! ```

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, base::ElementExt as _, div, prelude::*, px,
};
use smallvec::SmallVec;

use crate::theme::colors;
use crate::tokens::{Material, Radius};

#[derive(IntoElement)]
pub struct ContentShell {
    id: ElementId,
    inset_top: bool,
    pub(super) inset_left: f32,
    corner: Radius,
    pub(super) flat: bool,
    pub(super) trigger: f32,
    scroll: bool,
    padded: bool,
    readable: bool,
    toolbar: Vec<AnyElement>,
    footer: Vec<AnyElement>,
    aside: Option<AnyElement>,
    header: SmallVec<[AnyElement; 2]>,
    children: SmallVec<[AnyElement; 2]>,
    layout: LayoutStyle,
}

impl ContentShell {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            inset_top: true,
            inset_left: 1.,
            flat: false,
            trigger: 0.,
            scroll: true,
            padded: false,
            readable: false,
            toolbar: vec![],
            footer: vec![],
            aside: None,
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
    /// Leaves a gap left of the panel. AppShell removes it beside a visible sidebar.
    pub fn inset_left(mut self, inset: bool) -> Self {
        self.inset_left = if inset { 1. } else { 0. };
        self
    }
    /// Rounds the outer corners, for a shell inside a framed preview: it follows the frame's corners
    /// instead of covering them. Square by default, against the window edge.
    pub fn radius(mut self, radius: Radius) -> Self {
        self.corner = radius;
        self
    }
    pub fn title(self, title: impl Into<SharedString>) -> Self {
        self.header(
            super::Stack::row()
                .min_w_0()
                .flex_1()
                .px(crate::Space::S2)
                .child(super::Text::new(title).weight(crate::Weight::Medium).color(crate::Fg::Strong).truncate()),
        )
    }
    pub fn toolbar(mut self, el: impl IntoElement) -> Self {
        self.toolbar.push(el.into_any_element());
        self
    }
    pub fn footer(mut self, el: impl IntoElement) -> Self {
        self.footer.push(el.into_any_element());
        self
    }
    pub fn aside(mut self, el: impl IntoElement) -> Self {
        self.aside = Some(el.into_any_element());
        self
    }
    pub fn padded(mut self) -> Self {
        self.padded = true;
        self
    }
    pub fn readable(mut self) -> Self {
        self.readable = true;
        self
    }
    pub fn scroll(mut self, on: bool) -> Self {
        self.scroll = on;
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
        let radius = Radius::Lg.px();
        let child_id = |name: &'static str| ElementId::NamedChild(self.id.clone().into(), name.into());
        let row = || {
            div().flex().flex_none().items_center().gap(px(8.)).min_h(px(48.)).px(px(8.)).border_color(c.border_subtle)
        };
        let mut panel =
            div().relative().flex().flex_col().flex_1().min_h_0().w_full().min_w_0().overflow_hidden().bg(c.layer[1]);
        if !self.header.is_empty() || self.trigger > 0. {
            panel = panel.child(
                row()
                    .h(px(48.))
                    .border_b_1()
                    .when(self.trigger > 0., |d| d.child(div().flex_none().w(px(40. * self.trigger)).mr(px(-8.))))
                    .children(self.header),
            );
        }
        if !self.toolbar.is_empty() {
            panel = panel.child(row().flex_wrap().py(px(8.)).border_b_1().children(self.toolbar));
        }
        let body = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .when(self.scroll, |d| d.flex_none())
            .when(!self.scroll, |d| d.flex_1().min_h_0())
            .when(self.readable, |d| d.max_w(px(768.)))
            .children(self.children);
        let body = div()
            .flex()
            .flex_col()
            .items_center()
            .w_full()
            .min_w_0()
            .when(self.scroll, |d| d.flex_none())
            .when(!self.scroll, |d| d.flex_1().min_h_0())
            .when(self.padded, |d| {
                d.py(px(24.)).px(px(if window.viewport_size().width < px(640.) { 16. } else { 24. }))
            })
            .child(body);
        let mut split = div().flex().flex_1().min_h_0().min_w_0();
        if self.scroll {
            split = split.child(super::ScrollArea::new(child_id("body")).flex_1().min_w_0().child(body));
        } else {
            split = split.child(body);
        }
        if let Some(aside) = self.aside {
            let wide = window.use_keyed_state(child_id("wide"), cx, |_, _| false);
            if *wide.read(cx) {
                split = split.child(
                    div()
                        .w(px(352.))
                        .flex_none()
                        .flex()
                        .border_l_1()
                        .border_color(c.border_subtle)
                        .child(super::ScrollArea::new(child_id("aside")).flex_1().child(aside)),
                );
            }
            split = split.on_prepaint(move |bounds, _, cx| {
                let next = bounds.size.width >= px(672.);
                if next != *wide.read(cx) {
                    wide.update(cx, |s, cx| {
                        *s = next;
                        cx.notify()
                    });
                }
            });
        }
        panel = panel.child(split);
        if !self.footer.is_empty() {
            panel = panel.child(row().py(px(8.)).border_t_1().children(self.footer));
        }
        let mut main = div()
            .id(self.id)
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .min_w_0()
            .rounded(self.corner.px())
            .bg(c.layer[0]);
        if !self.flat {
            main = main.pr(px(6.)).pb(px(6.)).when(self.inset_top, |d| d.pt(px(6.))).pl(px(6. * self.inset_left));
            panel = div()
                .relative()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .rounded(radius)
                .shadow(c.material_shadows(Material::Small))
                .child(c.material_edge(radius, None))
                .child(panel.rounded(radius));
        }
        self.layout.apply(main.child(panel))
    }
}
