//! A floating panel next to its trigger, for small forms, filters and details.
//!
//! Positioning, outside-click and Escape dismissal, and focus capture and restore come from `gpui-base`'s
//! Popover. The kit adds the menu-material panel and placement by side and alignment.
//!
//! Leave it uncontrolled and it opens on a click of its trigger and closes on Escape or an outside click.
//! To close it from a button inside, control it: keep `open` in your view and update it from
//! `on_open_change`.
//!
//! ```ignore
//! Popover::new("invite", Button::new("invite-trigger", "Invite").leading(Icon::Users))
//!     .open(self.inviting)
//!     .on_open_change(cx.listener(|this, open, _, cx| { this.inviting = *open; cx.notify() }))
//!     .width(px(288.))
//!     .child(Input::new(&self.email))
//!     .child(Button::new("send", "Send invite").on_click(...))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    Anchor, AnyElement, App, ElementId, FocusHandle, InteractiveElement as _, IntoElement, ParentElement, Pixels,
    RenderOnce, StatefulInteractiveElement as _, Styled, Window, base, div, prelude::*, px,
};
use smallvec::SmallVec;

use gpui_kit::base::{ElementExt as _, TestSupportExt as _};

use crate::components::button::Button;
use crate::components::overlay::{COLLISION_PADDING, EntryFade, ExitFade, Flip};

use crate::tokens::{Material, Radius};

/// The side of its trigger a floating panel opens on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Side {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
}

impl Side {
    pub const ALL: [Side; 4] = [Side::Top, Side::Right, Side::Bottom, Side::Left];

    pub fn name(self) -> &'static str {
        match self {
            Side::Top => "top",
            Side::Right => "right",
            Side::Bottom => "bottom",
            Side::Left => "left",
        }
    }
}

/// How a floating panel lines up with its trigger along the side it opens on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SideAlign {
    #[default]
    Start,
    Center,
    End,
}

/// The corner of the panel that sits against the trigger. Panels on the left or right are centered.
pub(crate) fn anchor(side: Side, align: SideAlign) -> Anchor {
    match (side, align) {
        (Side::Bottom, SideAlign::Start) => Anchor::TopLeft,
        (Side::Bottom, SideAlign::Center) => Anchor::TopCenter,
        (Side::Bottom, SideAlign::End) => Anchor::TopRight,
        (Side::Top, SideAlign::Start) => Anchor::BottomLeft,
        (Side::Top, SideAlign::Center) => Anchor::BottomCenter,
        (Side::Top, SideAlign::End) => Anchor::BottomRight,
        (Side::Right, _) => Anchor::LeftCenter,
        (Side::Left, _) => Anchor::RightCenter,
    }
}

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    trigger: Button,
    side: Side,
    align: SideAlign,
    width: Option<Pixels>,
    open: Option<bool>,
    on_open_change: Option<OpenChange>,
    initial_focus: Option<FocusHandle>,
    children: SmallVec<[AnyElement; 2]>,
    layout: LayoutStyle,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>, trigger: Button) -> Self {
        Self {
            id: id.into(),
            trigger,
            side: Side::Bottom,
            align: SideAlign::Start,
            width: None,
            open: None,
            on_open_change: None,
            initial_focus: None,
            children: SmallVec::new(),
            layout: LayoutStyle::default(),
        }
    }
    /// Which side of the trigger it opens on. Bottom by default.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }
    /// How it lines up with the trigger on the top or bottom. Start by default.
    pub fn align(mut self, align: SideAlign) -> Self {
        self.align = align;
        self
    }
    /// The panel's width. Without one it fits its content.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }
    /// Controls the open state. Pair with `on_open_change`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }
    /// Called with the requested open state: `true` for a trigger click, `false` for Escape, an outside click
    /// or a second trigger click.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
    /// What takes focus when it opens, usually its first field (`input.focus_handle(cx)`). Without one the
    /// panel itself takes focus. Escape or an outside click hands focus back to what had it before.
    pub fn initial_focus(mut self, handle: FocusHandle) -> Self {
        self.initial_focus = Some(handle);
        self
    }
}

impl Layout for Popover {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for Popover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = crate::theme::colors_at(window, cx, 2);
        let typography = crate::typography(cx);
        let children = self.children;
        let width = self.width;
        let offset = px(6.);
        let preferred = self.side;
        let part = |name: &'static str| ElementId::NamedChild(self.id.clone().into(), name.into());
        let panel_id = part("panel");
        // Opens on the other side when there's no room on its own
        let flip = Flip::new(part("flip"), window, cx);
        let side = flip.side(preferred, offset, window);
        let fade = EntryFade::new(part("fade"), window, cx);
        // Base drops the panel as soon as it closes; a copy stays to fade out
        let exit = ExitFade::new(self.id.clone(), self.open, false, window, cx);
        let initial_focus = self.initial_focus;
        let record = flip.clone();
        let viewport = window.viewport_size();
        let margin = px(2. * COLLISION_PADDING);
        let panel = move |children: SmallVec<[AnyElement; 2]>| {
            div()
                .when_some(width, |d, w| d.w(w))
                .max_w(viewport.width - margin)
                .max_h(viewport.height - margin)
                .p(px(12.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .rounded(Radius::Xl.px())
                .bg(c.layer[2])
                .relative()
                .shadow(c.material_shadows(Material::Menu))
                .child(c.material_edge(Radius::Xl.px(), None))
                .body_text(typography)
                .line_height(px(20.))
                .text_color(c.fg)
                .children(children.into_iter().map(|child| crate::scope::wrap(2, child)))
        };
        if exit.leaving() {
            let ghost = exit.ghost(panel(children));
            let popover =
                base::Popover::new(self.id).anchor(anchor(side, self.align)).offset(offset).trigger(self.trigger);
            let popover = match self.open {
                Some(open) => popover.open(open),
                None => popover,
            };
            let popover = match self.on_open_change {
                Some(handler) => popover.on_open_change(move |open, window, cx| handler(open, window, cx)),
                None => popover,
            };
            return self.layout.apply(div().child(popover).children(ghost)).into_any_element();
        }
        let mut popover = base::Popover::new(self.id)
            .anchor(anchor(side, self.align))
            .offset(offset)
            .on_position(move |resolved, trigger| record.record(trigger, resolved.bounds.size))
            .trigger(self.trigger)
            .content(move |_, window, cx| {
                if fade.opening()
                    && let Some(focus) = initial_focus
                {
                    window.defer(cx, move |window, cx| window.focus(&focus, cx));
                }
                let opacity = fade.opacity(window, cx);
                panel(children).id(panel_id).overflow_y_scroll().test_support().opacity(opacity).on_prepaint(
                    move |bounds, window, _| {
                        exit.record(bounds);
                        flip.settle(preferred, offset, window)
                    },
                )
            });
        if let Some(open) = self.open {
            popover = popover.open(open);
        }
        if let Some(handler) = self.on_open_change {
            popover = popover.on_open_change(move |open, window, cx| handler(open, window, cx));
        }
        self.layout.apply(div().child(popover)).into_any_element()
    }
}
