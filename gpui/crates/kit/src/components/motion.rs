//! Motion shared by components: a pulse for placeholders and an animated height reveal for disclosures.
//! Every animation here honors the reduced-motion preference.

use std::time::Duration;

use gpui_kit::{
    AnimationExt as _, AnyElement, App, ElementId, IntoElement, ParentElement as _, Styled, Window, base, div,
};

/// Tailwind v4's `ease-out`, `cubic-bezier(0, 0, 0.2, 1)`: Dokedu's default for things entering.
pub(crate) fn ease_out() -> base::Easing {
    base::Easing::CubicBezier { x1: 0., y1: 0., x2: 0.2, y2: 1. }
}

/// Tailwind v4's `ease-in`, `cubic-bezier(0.4, 0, 1, 1)`: Dokedu's default for things leaving.
pub(crate) fn ease_in() -> base::Easing {
    base::Easing::CubicBezier { x1: 0.4, y1: 0., x2: 1., y2: 1. }
}

/// The opacity of a pulse `delta` (0 to 1) through its 2s cycle. The keyframe only sets 50% to 0.5, so the
/// element's own opacity holds at both ends, like CSS: a 0.6 bar pulses 0.6 → 0.5 → 0.6.
pub(crate) fn pulse_opacity(base_opacity: f32, delta: f32) -> f32 {
    let ease = base::animation::cubic_bezier(0.4, 0., 0.6, 1.);
    let wave = 1. - (2. * delta - 1.).abs();
    base_opacity + (0.5 - base_opacity) * ease(wave)
}

/// Tailwind's `animate-pulse`: toward opacity 0.5 and back every 2s. Still under reduced motion.
pub(crate) fn pulse<E: IntoElement + Styled + 'static>(
    id: impl Into<ElementId>,
    element: E,
    base_opacity: f32,
    cx: &App,
) -> AnyElement {
    if cx.reduce_motion() {
        return element.opacity(base_opacity).into_any_element();
    }
    element
        .with_animation(id, gpui_kit::Animation::new(Duration::from_secs(2)).repeat(), move |el, delta| {
            el.opacity(pulse_opacity(base_opacity, delta))
        })
        .into_any_element()
}

/// How far a disclosure is open, from 0 to 1, easing toward `open`: 200ms ease-out to open, 150ms ease-in
/// to close, Tailwind's curves like Dokedu's `animate-expand` and `animate-collapse`. The first render adopts
/// the state without animating.
pub(crate) fn openness(id: impl Into<ElementId>, open: bool, window: &mut Window, cx: &mut App) -> f32 {
    let policy = if open {
        base::Transition::new(Duration::from_millis(200)).easing(ease_out())
    } else {
        base::Transition::new(Duration::from_millis(150)).easing(ease_in())
    };
    let id: ElementId = id.into();
    base::transition(id, if open { 1.0_f32 } else { 0.0 }, policy, window, cx)
}

/// How far a disclosure chevron has turned, from 0 (pointing down) to 1 (up): 200ms either way on Tailwind's
/// default curve, like Dokedu's `transition-transform duration-200`. The first render adopts the state.
pub(crate) fn turn(id: impl Into<ElementId>, open: bool, window: &mut Window, cx: &mut App) -> f32 {
    let policy = base::Transition::new(Duration::from_millis(200)).easing(base::Easing::CubicBezier {
        x1: 0.4,
        y1: 0.,
        x2: 0.2,
        y2: 1.,
    });
    let id: ElementId = id.into();
    base::transition(id, if open { 1.0_f32 } else { 0.0 }, policy, window, cx)
}

/// Content that grows from zero height and fades in as `progress` goes from 0 to 1. Fully open content is
/// laid out normally; fully closed content isn't rendered, so it leaves the focus order.
pub(crate) fn reveal(id: impl Into<ElementId>, progress: f32, content: AnyElement) -> Option<AnyElement> {
    if progress <= 0. {
        None
    } else if progress >= 1. {
        Some(content)
    } else {
        let faded = div().w_full().opacity(progress).child(content).into_any_element();
        Some(base::MotionReveal::new(id, progress, faded).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::pulse_opacity;

    #[test]
    fn pulse_dips_to_half_and_returns() {
        // Skeleton: full opacity at the ends, 0.5 at the middle
        assert!((pulse_opacity(1., 0.) - 1.).abs() < 1e-4);
        assert!((pulse_opacity(1., 0.5) - 0.5).abs() < 1e-4);
        assert!((pulse_opacity(1., 1.) - 1.).abs() < 1e-4);
        // Indeterminate progress sits at 0.6 and only dips to 0.5, never 0.3
        assert!((pulse_opacity(0.6, 0.) - 0.6).abs() < 1e-4);
        assert!((pulse_opacity(0.6, 0.5) - 0.5).abs() < 1e-4);
        assert!((pulse_opacity(0.6, 0.25) - 0.55).abs() < 0.02);
    }
}
