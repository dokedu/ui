//! Motion and placement shared by the floating surfaces (popovers, menus, tooltips, hover cards) and the
//! modal ones (dialogs, alert dialogs, drawers), after Dokedu's `animate-*` tokens.
//!
//! GPUI can't scale an element, so Dokedu's pop (opacity and scale) becomes a fade with the same timing.
//! Everything here honors the reduced-motion preference: surfaces appear and leave at once.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Size,
    Styled as _, Window, anchored, base, deferred, div, px,
};

use crate::components::popover::Side;

/// `animate-pop-in`: floating surfaces and modal panels appearing.
pub(crate) const POP_IN: Duration = Duration::from_millis(120);
/// `animate-pop-out`.
pub(crate) const POP_OUT: Duration = Duration::from_millis(80);
/// `animate-fade-in`: the dimmed backdrop behind a modal.
pub(crate) const FADE_IN: Duration = Duration::from_millis(150);
/// `animate-fade-out`.
pub(crate) const FADE_OUT: Duration = Duration::from_millis(100);
/// `animate-slide-in-*`: a drawer arriving from its edge.
pub(crate) const SLIDE_IN: Duration = Duration::from_millis(200);
/// `animate-slide-out-*`.
pub(crate) const SLIDE_OUT: Duration = Duration::from_millis(150);
/// The distance kept between a floating surface and the window edge (Dokedu's `collision-padding`).
pub(crate) const COLLISION_PADDING: f32 = 8.;

pub(crate) const ENTER_CURVE: [f32; 4] = [0., 0., 0.2, 1.];

/// Tailwind's `--ease-out`, which the entering animations use.
pub(crate) fn ease_out() -> base::Easing {
    let [x1, y1, x2, y2] = ENTER_CURVE;
    base::Easing::CubicBezier { x1, y1, x2, y2 }
}

/// Tailwind's `--ease-in`, which the leaving animations use.
pub(crate) fn ease_in() -> base::Easing {
    base::Easing::CubicBezier { x1: 0.4, y1: 0., x2: 1., y2: 1. }
}

/// How far a surface is shown, from 0 to 1: it enters over `enter` (ease-out) and leaves over `exit`
/// (ease-in). `None` once it has fully left, so the caller stops rendering it. A surface that's open on its
/// first render enters from 0.
pub(crate) fn presence(
    id: ElementId,
    open: bool,
    enter: Duration,
    exit: Duration,
    window: &mut Window,
    cx: &mut App,
) -> Option<f32> {
    let transition = if open {
        base::Transition::new(enter).easing(ease_out())
    } else {
        base::Transition::new(exit).easing(ease_in())
    };
    let sample = base::Presence::new(id, open).transition(transition).sample(window, cx);
    (sample.should_render() && (open || sample.progress > 0.)).then_some(sample.progress)
}

/// A value easing between 0 and 1 over `duration` (Tailwind's default `transition`: 150ms,
/// `cubic-bezier(0.4, 0, 0.2, 1)`), e.g. a dialog stepping back behind a nested one.
pub(crate) fn toward(id: ElementId, on: bool, window: &mut Window, cx: &mut App) -> f32 {
    let policy = base::Transition::new(Duration::from_millis(150)).easing(base::Easing::CubicBezier {
        x1: 0.4,
        y1: 0.,
        x2: 0.2,
        y2: 1.,
    });
    base::transition(id, if on { 1.0_f32 } else { 0.0 }, policy, window, cx)
}

/// The entering fade of a surface whose open state lives in `gpui-base` (a Popover renders its content
/// only while open). Create it every render with `new`; read `opacity` while building the content.
#[derive(Clone)]
pub(crate) struct EntryFade(Rc<EntryFadeState>);

struct EntryFadeState {
    opened_at: Cell<Option<Instant>>,
    /// Whether the content rendered since the last frame: if it didn't, the surface was closed.
    seen: Cell<bool>,
}

impl EntryFade {
    pub fn new(id: ElementId, window: &mut Window, cx: &mut App) -> Self {
        let state = window
            .use_keyed_state(id, cx, |_, _| {
                Rc::new(EntryFadeState { opened_at: Cell::new(None), seen: Cell::new(false) })
            })
            .read(cx)
            .clone();
        if !state.seen.replace(false) {
            state.opened_at.set(None);
        }
        Self(state)
    }

    /// True on the frame the surface opens, before `opacity` is read.
    pub fn opening(&self) -> bool {
        self.0.opened_at.get().is_none()
    }

    /// The content's opacity this frame: 0 to 1 over `POP_IN`, ease-out.
    pub fn opacity(&self, window: &mut Window, cx: &mut App) -> f32 {
        self.0.seen.set(true);
        if cx.reduce_motion() {
            return 1.;
        }
        let now = cx.background_executor().now();
        let opened = self.0.opened_at.get().unwrap_or(now);
        self.0.opened_at.set(Some(opened));
        let t = now.saturating_duration_since(opened).as_secs_f32() / POP_IN.as_secs_f32();
        if t >= 1. {
            return 1.;
        }
        window.request_animation_frame();
        ease_out().sample(t)
    }
}

/// The leaving fade of a surface whose open state lives in a `gpui-base` Popover, which drops the content
/// the moment it closes. While open, record the panel's bounds; for `POP_OUT` after it closes, `ghost`
/// draws a copy of the panel where it was, fading out (ease-in), in the popup layer.
#[derive(Clone)]
pub(crate) struct ExitFade {
    id: ElementId,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    open: bool,
    opacity: Option<f32>,
}

impl ExitFade {
    /// `id` is the base Popover's id: its open state is read from there.
    pub fn new(id: ElementId, open: Option<bool>, default_open: bool, window: &mut Window, cx: &mut App) -> Self {
        // GPUI renders each component under its type name, so base's state lives one level down
        let scope = ElementId::from(std::any::type_name::<base::Popover>());
        let state = window.with_id(scope, |window| {
            window.use_keyed_state(id.clone(), cx, |_, cx| base::PopoverState::new(default_open, cx))
        });
        let open = open.unwrap_or_else(|| state.read(cx).is_open());
        let part = |name: &'static str| ElementId::NamedChild(id.clone().into(), name.into());
        let bounds = window.use_keyed_state(part("exit-bounds"), cx, |_, _| Rc::new(Cell::new(None))).read(cx).clone();
        let opacity = presence(part("exit"), open, POP_IN, POP_OUT, window, cx);
        Self { id, bounds, open, opacity }
    }

    /// Remembers where the panel is; call it from the panel's `on_prepaint`.
    pub fn record(&self, panel: Bounds<Pixels>) {
        self.bounds.set(Some(panel));
    }

    /// Whether the panel just closed and is fading out.
    pub fn leaving(&self) -> bool {
        !self.open && self.opacity.is_some() && self.bounds.get().is_some()
    }

    /// The fading copy of the panel, while it's leaving.
    pub fn ghost(&self, panel: impl IntoElement) -> Option<AnyElement> {
        let (Some(opacity), Some(bounds)) = (self.opacity, self.bounds.get()) else {
            return None;
        };
        if self.open {
            return None;
        }
        let ghost = div()
            .id(ElementId::NamedChild(self.id.clone().into(), "leaving".into()))
            .test_support()
            .w(bounds.size.width)
            .opacity(opacity)
            .child(panel);
        Some(
            deferred(anchored().position(bounds.origin).child(ghost))
                .with_priority(base::POPUP_PRIORITY)
                .into_any_element(),
        )
    }
}

/// Picks the side a floating surface opens on: the preferred one, unless the surface doesn't fit there and
/// does on the opposite side (Dokedu's collision flip). It learns the trigger's bounds and the surface's
/// size from the positioner as it lays out, and redraws when that changes the side.
#[derive(Clone)]
pub(crate) struct Flip(Rc<FlipState>);

struct FlipState {
    trigger: Cell<Option<Bounds<Pixels>>>,
    size: Cell<Option<Size<Pixels>>>,
    side: Cell<Option<Side>>,
}

impl Flip {
    pub fn new(id: ElementId, window: &mut Window, cx: &mut App) -> Self {
        let state = window
            .use_keyed_state(id, cx, |_, _| {
                Rc::new(FlipState { trigger: Cell::new(None), size: Cell::new(None), side: Cell::new(None) })
            })
            .read(cx)
            .clone();
        Self(state)
    }

    /// The side to open on this frame.
    pub fn side(&self, preferred: Side, offset: Pixels, window: &Window) -> Side {
        let side = self.decide(preferred, offset, window.viewport_size());
        self.0.side.set(Some(side));
        side
    }

    /// The trigger's width as last laid out, for surfaces at least as wide as their trigger.
    pub fn trigger_width(&self) -> Option<Pixels> {
        self.0.trigger.get().map(|b| b.size.width)
    }

    /// For a positioner's `on_position`: records where the trigger is and how big the surface came out.
    pub fn record(&self, trigger: Bounds<Pixels>, size: Size<Pixels>) {
        self.0.trigger.set(Some(trigger));
        self.0.size.set(Some(size));
    }

    /// For the surface's prepaint: once the measurements say it belongs on the other side, draw again.
    pub fn settle(&self, preferred: Side, offset: Pixels, window: &mut Window) {
        let wanted = self.decide(preferred, offset, window.viewport_size());
        if self.0.side.get() != Some(wanted) {
            window.refresh();
        }
    }

    fn decide(&self, preferred: Side, offset: Pixels, viewport: Size<Pixels>) -> Side {
        let (Some(trigger), Some(size)) = (self.0.trigger.get(), self.0.size.get()) else { return preferred };
        flipped(preferred, trigger, size, offset, viewport)
    }
}

/// `preferred`, or its opposite when only the opposite side has room for `size`.
pub(crate) fn flipped(
    preferred: Side,
    trigger: Bounds<Pixels>,
    size: Size<Pixels>,
    offset: Pixels,
    viewport: Size<Pixels>,
) -> Side {
    let pad = px(COLLISION_PADDING);
    let fits = |side: Side| match side {
        Side::Bottom => trigger.bottom() + offset + size.height <= viewport.height - pad,
        Side::Top => trigger.top() - offset - size.height >= pad,
        Side::Right => trigger.right() + offset + size.width <= viewport.width - pad,
        Side::Left => trigger.left() - offset - size.width >= pad,
    };
    let opposite = match preferred {
        Side::Top => Side::Bottom,
        Side::Bottom => Side::Top,
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    };
    if !fits(preferred) && fits(opposite) { opposite } else { preferred }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{bounds, point, px, size};

    use super::*;

    #[test]
    fn flips_only_when_the_other_side_has_room() {
        let viewport = size(px(800.), px(600.));
        let panel = size(px(200.), px(150.));
        let near_bottom = bounds(point(px(100.), px(520.)), size(px(80.), px(32.)));
        assert_eq!(flipped(Side::Bottom, near_bottom, panel, px(6.), viewport), Side::Top);
        let near_top = bounds(point(px(100.), px(20.)), size(px(80.), px(32.)));
        assert_eq!(flipped(Side::Top, near_top, panel, px(6.), viewport), Side::Bottom);
        let middle = bounds(point(px(300.), px(250.)), size(px(80.), px(32.)));
        assert_eq!(flipped(Side::Bottom, middle, panel, px(6.), viewport), Side::Bottom);
        // Neither side fits: keep the preferred one
        let tall = size(px(200.), px(500.));
        assert_eq!(flipped(Side::Bottom, middle, tall, px(6.), viewport), Side::Bottom);
        let near_right = bounds(point(px(700.), px(250.)), size(px(80.), px(32.)));
        assert_eq!(flipped(Side::Right, near_right, panel, px(6.), viewport), Side::Left);
    }
}
