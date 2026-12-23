//! A preview of an easing curve: a square that slides across its track over 700ms while the pointer is over
//! it (or while `playing`) and slides back when it leaves, for motion documentation.
//!
//! ```ignore
//! EasingPreview::new("out-quad", Easing::OutQuad)
//! ```

use std::time::Duration;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    StatefulInteractiveElement as _, Styled, Window, base, div, px, relative,
};

use crate::theme::colors;
use crate::tokens::{Easing, Radius};

#[derive(IntoElement)]
pub struct EasingPreview {
    id: ElementId,
    easing: Easing,
    playing: Option<bool>,
    layout: LayoutStyle,
}

impl EasingPreview {
    pub fn new(id: impl Into<ElementId>, easing: Easing) -> Self {
        Self { id: id.into(), easing, playing: None, layout: LayoutStyle::default() }
    }
    /// Plays from outside instead of on hovering the track, like a whole row that plays its preview while
    /// hovered (Dokedu's `group-hover`).
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = Some(playing);
        self
    }
}

impl Layout for EasingPreview {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for EasingPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let hovered =
            window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "hovered".into()), cx, |_, _| false);
        let at_end = self.playing.unwrap_or(*hovered.read(cx));
        // A 700ms CSS transition on the curve: an interrupted slide turns back from where it is
        let travel = if cx.reduce_motion() {
            if at_end { 1. } else { 0. }
        } else {
            base::transition(
                ElementId::NamedChild(self.id.clone().into(), "travel".into()),
                if at_end { 1f32 } else { 0. },
                self.easing.transition(Duration::from_millis(700)),
                window,
                cx,
            )
        };
        let square =
            div().absolute().top_0().left(relative(travel)).size(px(20.)).rounded(Radius::Sm.px()).bg(c.primary);
        let mut track = div().id(self.id.clone()).w_full().p(px(4.)).rounded(Radius::Md.px()).bg(c.tint_subtle);
        if self.playing.is_none() {
            track = track.on_hover(move |over, _, cx| {
                hovered.update(cx, |h, cx| {
                    if *h != *over {
                        *h = *over;
                        cx.notify();
                    }
                })
            });
        }
        // The square travels across the track minus its own width
        let track = track.child(div().relative().h(px(20.)).mr(px(20.)).child(square));
        self.layout.apply(track)
    }
}
