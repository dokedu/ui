//! A loading indicator: a turning spinner or a pulsing grid. Takes a text color; sits next to text or inside a control.
//!
//! ```ignore
//! Loader::new()
//! Loader::new().size(Size::Sm).color(Fg::Tone(Tone::Danger)).label("Saving")
//! Stack::row().gap(Space::S2).child(Loader::new()).child(Text::new("Loading members").color(Fg::Subtle))
//! ```

use std::time::Duration;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    Animation, AnimationExt as _, App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window, base, base::TestSupportExt as _,
    div, px,
};

use crate::components::icon::spinner_sized;
use crate::components::layout::fg_color;
use crate::theme::colors;
use crate::tokens::{Fg, Size};

#[derive(IntoElement)]
pub struct Loader {
    grid: bool,
    size: Size,
    color: Fg,
    label: SharedString,
    layout: LayoutStyle,
}

impl Loader {
    pub fn new() -> Self {
        Self {
            grid: false,
            size: Size::Md,
            color: Fg::Default,
            label: "Loading".into(),
            layout: LayoutStyle::default(),
        }
    }
    /// Nine dots that pulse diagonally from the top left.
    pub fn grid() -> Self {
        Self { grid: true, ..Self::new() }
    }

    /// `Lg` 20px, `Md` 16px, `Sm` 14px.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
    pub fn color(mut self, color: Fg) -> Self {
        self.color = color;
        self
    }
    /// What is loading, for screen readers. "Loading" unless set.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl Default for Loader {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for Loader {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Loader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = fg_color(&colors(window, cx), self.color);
        self.render_colored(color, cx.reduce_motion())
    }
}

impl Loader {
    pub(crate) fn render_colored(self, color: Hsla, reduced: bool) -> impl IntoElement {
        let side = match self.size {
            Size::Lg => px(20.),
            Size::Md => px(16.),
            Size::Sm | Size::Inline => px(14.),
        };
        // A still loader reads as stuck. Slow both animations for reduced motion.
        let content = if self.grid {
            let period = if reduced { 3000 } else { 1200 };
            let gap = if side == px(14.) { px(1.) } else { px(2.) };
            grid(color, side, gap, period)
        } else {
            let period = Duration::from_millis(if reduced { 2500 } else { 1000 });
            spinner_sized(color, side, period).into_any_element()
        };
        let el = div()
            .id(ElementId::Name(SharedString::from(format!("loader-{}", self.label))))
            .test_support()
            .flex()
            .flex_none()
            .size(side)
            .role(gpui_kit::Role::Status)
            .aria_label(self.label)
            .child(content);
        self.layout.apply(el)
    }
}

// One clock for all nine dots. Each diagonal trails the previous one by 100ms, even at reduced speed.
fn grid(color: Hsla, side: Pixels, gap: Pixels, period: u64) -> gpui_kit::AnyElement {
    let dot = (side - gap * 2.) / 3.;
    div()
        .flex()
        .flex_col()
        .gap(gap)
        .size(side)
        .with_animation("grid", Animation::new(Duration::from_millis(period)).repeat(), move |mut el, delta| {
            for row in 0..3 {
                let mut line = div().flex().gap(gap);
                for col in 0..3 {
                    let opacity = dot_opacity(delta, row + col, period);
                    line = line.child(div().size(dot).rounded(px(1.)).bg(color.opacity(opacity)));
                }
                el = el.child(line);
            }
            el
        })
        .into_any_element()
}

fn dot_opacity(delta: f32, diagonal: usize, period: u64) -> f32 {
    let phase = (delta - diagonal as f32 * 100. / period as f32).rem_euclid(1.);
    let wave = 1. - (2. * phase - 1.).abs();
    let ease = base::animation::cubic_bezier(0.42, 0., 0.58, 1.);
    0.15 + 0.85 * ease(wave)
}

#[cfg(test)]
mod tests {
    use super::dot_opacity;

    #[test]
    fn diagonal_delay_stays_at_100ms_when_motion_is_reduced() {
        for period in [1200, 3000] {
            for diagonal in 0..5 {
                let start = diagonal as f32 * 100. / period as f32;
                assert!((dot_opacity(start, diagonal, period) - 0.15).abs() < 0.001);
                assert!((dot_opacity(start + 0.5, diagonal, period) - 1.).abs() < 0.001);
                assert!((dot_opacity(0., diagonal, period) - dot_opacity(1., diagonal, period)).abs() < 0.001);
            }
        }
    }
}
