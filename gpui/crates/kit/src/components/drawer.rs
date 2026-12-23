//! A panel that slides in from the edge of the window, for details and longer forms beside the page.
//!
//! It's a `gpui-base` Dialog laid out against an edge, so it traps focus and closes on Escape or an outside
//! click. The kit adds the panel: a header with title, description and close button, a scrolling body and
//! an optional footer pinned to the bottom. Controlled like `Dialog`.
//!
//! ```ignore
//! Drawer::new("team-settings", cx)
//!     .open(self.editing)
//!     .on_open_change(cx.listener(|this, open, _, cx| { this.editing = *open; cx.notify() }))
//!     .side(DrawerSide::Right)
//!     .size(DrawerSize::Md)
//!     .title("Team settings")
//!     .child(Input::new(&self.name))
//!     .footer(Stack::row().gap(Space::S2).child(...))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement as _, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window, base, div, prelude::*, px,
};
use smallvec::SmallVec;

use gpui_kit::base::TestSupportExt as _;

use crate::components::dialog::{close_button, footer_bar, heading, modal_focus, modal_motion, modal_stack};
use crate::components::overlay::{SLIDE_IN, SLIDE_OUT};
use crate::theme::colors;
use crate::tokens::{Material, Radius};

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// The window edge a drawer slides in from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerSide {
    Left,
    #[default]
    Right,
}

/// How wide a drawer is. It shrinks to fit small windows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerSize {
    /// 384px
    Sm,
    /// 448px
    #[default]
    Md,
    /// 640px
    Lg,
}

impl DrawerSize {
    pub const ALL: [DrawerSize; 3] = [DrawerSize::Sm, DrawerSize::Md, DrawerSize::Lg];

    pub fn label(self) -> &'static str {
        match self {
            DrawerSize::Sm => "Small",
            DrawerSize::Md => "Medium",
            DrawerSize::Lg => "Large",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            DrawerSize::Sm => "sm",
            DrawerSize::Md => "md",
            DrawerSize::Lg => "lg",
        }
    }

    fn width(self) -> Pixels {
        px(match self {
            DrawerSize::Sm => 384.,
            DrawerSize::Md => 448.,
            DrawerSize::Lg => 640.,
        })
    }
}

/// Space between the drawer and the window edges.
const INSET: f32 = 12.;

#[derive(IntoElement)]
pub struct Drawer {
    id: ElementId,
    base: base::Dialog,
    open: bool,
    initial_focus: Option<FocusHandle>,
    on_open_change: Option<OpenChange>,
    flush: bool,
    side: DrawerSide,
    size: DrawerSize,
    title: SharedString,
    description: Option<SharedString>,
    children: SmallVec<[AnyElement; 2]>,
    footer: Option<AnyElement>,
    footer_leading: Option<AnyElement>,
    layout: LayoutStyle,
}

impl Drawer {
    /// The id keeps the drawer's focus state across renders.
    pub fn new(id: impl Into<ElementId>, cx: &mut App) -> Self {
        Self {
            id: id.into(),
            base: base::Dialog::new(cx),
            open: false,
            initial_focus: None,
            on_open_change: None,
            flush: false,
            side: DrawerSide::Right,
            size: DrawerSize::Md,
            title: SharedString::default(),
            description: None,
            children: SmallVec::new(),
            footer: None,
            footer_leading: None,
            layout: LayoutStyle::default(),
        }
    }
    /// Focus a control in the panel when it opens.
    pub fn initial_focus(mut self, focus: FocusHandle) -> Self {
        self.initial_focus = Some(focus);
        self
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    /// Called with the requested open state: `false` for Escape, an outside click or the close button.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
    /// Let the content supply its own padding and scrolling, e.g. a sidebar.
    /// Right by default.
    /// For edge-to-edge content that supplies its own padding and scrolling.
    pub fn flush(mut self) -> Self {
        self.flush = true;
        self
    }
    pub fn side(mut self, side: DrawerSide) -> Self {
        self.side = side;
        self
    }
    /// `Md` by default.
    pub fn size(mut self, size: DrawerSize) -> Self {
        self.size = size;
        self
    }
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// Actions, right-aligned in a bar pinned to the bottom while the body scrolls.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
    /// A secondary action on the footer's left, like "Export".
    pub fn footer_leading(mut self, leading: impl IntoElement) -> Self {
        self.footer_leading = Some(leading.into_any_element());
        self
    }
}

impl Layout for Drawer {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for Drawer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let stacking = modal_stack(&self.id, self.open, window, cx);
        let close_focus = super::dialog::close_focus(&self.id, window, cx);
        let initial = self.initial_focus.or(Some(close_focus.clone()));
        let handle = modal_focus(&self.id, self.open, stacking.nested, initial, window, cx);
        let motion = modal_motion(&self.id, self.open, stacking.nested, SLIDE_IN, SLIDE_OUT, window, cx);
        let viewport = window.viewport_size();
        let radius = Radius::Xl.px();
        let Some(motion) = motion else {
            return self.base.focus_handle(handle).open(false).into_any_element();
        };

        let header = div()
            .flex_none()
            .flex()
            .items_start()
            .gap(px(12.))
            .px(px(20.))
            .py(px(16.))
            .border_b_1()
            .border_color(c.border_subtle)
            .child(heading(&c, Some(self.title), self.description))
            .child(
                div().flex_none().mr(px(-6.)).child(
                    close_button(
                        ElementId::NamedChild(self.id.clone().into(), "close".into()),
                        self.on_open_change.clone(),
                    )
                    .focus_handle(&close_focus),
                ),
            );
        let body = div()
            .id(ElementId::NamedChild(self.id.clone().into(), "body".into()))
            .test_support()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .when(!self.flush, |body| body.overflow_y_scroll().gap(px(12.)).p(px(20.)))
            .when(self.flush, |body| body.overflow_hidden().rounded_b(radius))
            .children(self.children);

        let mut panel = base::DialogPopup::new()
            .w(self.size.width())
            .max_w(viewport.width - px(INSET * 2.))
            .h_full()
            .flex()
            .flex_col()
            .rounded(radius)
            .bg(c.layer[2])
            .relative()
            .shadow(c.material_shadows(Material::Modal))
            .child(c.material_edge(radius, None))
            .text_color(c.fg)
            .body_text(crate::typography(cx))
            .line_height(px(20.))
            .child(header)
            .child(body);
        if let Some(footer) = self.footer {
            panel = panel.child(footer_bar(&c, self.footer_leading, footer).rounded_b(radius));
        }
        let panel = self.layout.apply(panel);

        // Slides in from its edge, its own width plus the inset (Dokedu's `slide-in-*`); GPUI animates
        // position, not scale, so the panel moves on a wrapper
        let from = if self.side == DrawerSide::Right { 1. } else { -1. };
        let distance = self.size.width().min(viewport.width - px(INSET * 2.)) + px(INSET);
        let slide = div()
            .id(ElementId::NamedChild(self.id.clone().into(), "slide".into()))
            .h_full()
            .relative()
            .left(distance * (from * (1. - motion.panel)))
            .child(panel);

        let mut drawer = self
            .base
            .focus_handle(handle)
            .layer(stacking.level, !stacking.nested)
            .open(true)
            .items_stretch()
            .p(px(INSET))
            .map(|d| if self.side == DrawerSide::Right { d.justify_end() } else { d.justify_start() })
            .backdrop(base::DialogBackdrop::new().absolute().inset_0().bg(c.overlay).opacity(motion.backdrop))
            .popup(slide);
        if let Some(handler) = self.on_open_change {
            drawer = drawer.on_open_change(move |open, _, window, cx| handler(&open, window, cx));
        }
        drawer.into_any_element()
    }
}
