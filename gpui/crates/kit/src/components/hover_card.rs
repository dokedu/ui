//! A preview card that opens while the pointer rests on a link or name (a person, a team).
//!
//! Anchoring and window-edge snapping come from `gpui-base`'s Popup. The kit adds the open and close
//! delays, keeps the card open while the pointer is over it, and draws the panel. Keyboard focus also
//! previews the card. Keep its content optional.
//!
//! It opens by itself on hover; `open(true)` forces it open (pair with `on_open_change` to control it).
//!
//! ```ignore
//! HoverCard::new("team-card", Link::new("team-link", "design team"))
//!     .child(Stack::row().gap(Space::S3).child(...))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;
use std::time::Duration;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window, base, div, px,
};
use smallvec::SmallVec;

use gpui_kit::base::{ElementExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder as _;

use crate::components::hover_timing::{HoverIntent, OpenChange};
use crate::components::overlay::{COLLISION_PADDING, Flip, POP_IN, POP_OUT, presence};
use crate::components::popover::{Side, SideAlign, anchor};
use crate::theme::colors;
use crate::tokens::{Material, Radius};

/// Gap between the trigger and the card. It's padding on the card's hover area, so moving the pointer
/// across it doesn't close the card.
const OFFSET: f32 = 6.;

#[derive(IntoElement)]
pub struct HoverCard {
    id: ElementId,
    trigger: AnyElement,
    /// The trigger is a `HoverCardLink`: text in a line
    inline: bool,
    side: Side,
    align: SideAlign,
    width: Pixels,
    open_delay: Duration,
    close_delay: Duration,
    open: Option<bool>,
    on_open_change: Option<OpenChange>,
    children: SmallVec<[AnyElement; 2]>,
    layout: LayoutStyle,
}

impl HoverCard {
    pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement + 'static) -> Self {
        let inline = (&trigger as &dyn std::any::Any).is::<HoverCardLink>();
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            inline,
            side: Side::Bottom,
            align: SideAlign::Start,
            width: px(288.),
            open_delay: Duration::from_millis(500),
            close_delay: Duration::from_millis(200),
            open: None,
            on_open_change: None,
            children: SmallVec::new(),
            layout: LayoutStyle::default(),
        }
    }
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }
    pub fn align(mut self, align: SideAlign) -> Self {
        self.align = align;
        self
    }
    /// The card's width; 288px by default.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
    /// How long the pointer rests on the trigger before the card opens. 500ms by default.
    pub fn open_delay(mut self, delay: Duration) -> Self {
        self.open_delay = delay;
        self
    }
    /// How long the card stays after the pointer leaves. 200ms by default.
    pub fn close_delay(mut self, delay: Duration) -> Self {
        self.close_delay = delay;
        self
    }
    /// Forces the card open or closed instead of following the pointer.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }
    /// Called when hovering asks the card to open or close.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl Layout for HoverCard {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for HoverCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for HoverCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let part = |name: &'static str| ElementId::NamedChild(self.id.clone().into(), name.into());
        let state = window.use_keyed_state(part("hover"), cx, |_, cx| HoverIntent::new(cx));
        state.update(cx, |s, _| s.sync(self.open_delay, self.close_delay, self.on_open_change));
        let focus = state.read(cx).focus.clone();
        let focused = window.last_input_was_keyboard() && focus.contains_focused(window, cx);
        let open = self.open.unwrap_or(state.read(cx).open || focused);
        // Pops in and out (a fade; GPUI can't scale)
        let opacity = presence(part("motion"), open, POP_IN, POP_OUT, window, cx);
        // A link's box is an inline box, as in the browser: the text's 16px between ascender and descender,
        // centered in its 20px line. The card opens 6px below that and only that box opens it on hover; the
        // line still takes 20px.
        let inline = self.inline;
        let trigger =
            div()
                .id(part("trigger"))
                .track_focus(&focus)
                .test_support()
                .when(inline, |d| d.flex().flex_col().h_full())
                .on_hover(window.listener_for(&state, |state, hovered: &bool, window, cx| {
                    state.hover_trigger(*hovered, window, cx)
                }))
                .child(div().when(inline, |d| d.mt(px(-2.))).child(self.trigger));
        // On its own side, or the opposite one when there's no room. The gap is padding on the card's hover
        // area, so the positioner places the area flush against the trigger.
        let gap = px(OFFSET);
        let flip = Flip::new(part("flip"), window, cx);
        let preferred = self.side;
        let side = flip.side(preferred, px(0.), window);
        let record = flip.clone();
        let popup = base::Popup::new(self.id.clone(), trigger)
            .when(inline, |p| p.flex().h(px(16.)).my(px(2.)))
            .anchor(anchor(side, self.align))
            .on_position(move |resolved, trigger| record.record(trigger, resolved.bounds.size));
        let Some(opacity) = opacity else {
            return self.layout.apply(popup);
        };
        let area = div().id(part("card")).test_support().on_hover(
            window.listener_for(&state, |state, hovered: &bool, window, cx| state.hover_panel(*hovered, window, cx)),
        );
        let area = match side {
            Side::Bottom => area.pt(gap),
            Side::Top => area.pb(gap),
            Side::Right => area.pl(gap),
            Side::Left => area.pr(gap),
        };
        let card = area
            .opacity(opacity)
            .child(
                div()
                    .w(self.width)
                    .max_w(window.viewport_size().width - px(COLLISION_PADDING * 2.))
                    .p(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .rounded(Radius::Xl.px())
                    .bg(c.layer[2])
                    .relative()
                    .shadow(c.material_shadows(Material::Menu))
                    .child(c.material_edge(Radius::Xl.px(), None))
                    .body_text(crate::typography(cx))
                    .line_height(px(20.))
                    .text_color(c.fg)
                    .children(self.children),
            )
            .on_prepaint(move |_, window, _| flip.settle(preferred, px(0.), window));
        self.layout.apply(popup.content(card))
    }
}

/// The usual hover card trigger: a name in running text, strong and underlined.
///
/// ```ignore
/// HoverCard::new("team-card", HoverCardLink::new("team-link", "design team").on_click(...))
/// ```
#[derive(IntoElement)]
pub struct HoverCardLink {
    id: ElementId,
    label: SharedString,
    on_click: Option<ClickHandler>,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

impl HoverCardLink {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), on_click: None }
    }
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for HoverCardLink {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        // Dokedu's `underline underline-offset-4`: the line sits 4px under the baseline, at the bottom of the
        // 20px line box
        let link = base::Button::new(self.id)
            .body_text(crate::typography(cx))
            .line_height(px(20.))
            .text_color(c.fg_strong)
            .child(
                div()
                    .h(px(20.))
                    .border_b_1()
                    .border_color(c.fg_strong)
                    .child(crate::components::wrapped_text::label(self.label, false)),
            );
        match self.on_click {
            Some(handler) => link.on_click(move |e, w, cx| handler(e, w, cx)),
            None => link,
        }
    }
}
