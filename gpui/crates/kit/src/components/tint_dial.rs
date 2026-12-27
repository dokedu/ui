//! Rotary tint control. Hosts supply tracking and the elapsed fraction of
//! a single full-strength pulse; no idle timer or texture assets needed.
use super::swatch::Swatch;
use crate::{Fg, Layout, Material, Neutral, Radius, Surface, Text, TextSize, Weight, theme::colors};
use foundation::edge;
use gpui_kit::{
    App, BoxShadow, Div, Hsla, IntoElement, ParentElement as _, RenderOnce, Styled, Window, div, linear_color_stop,
    linear_gradient, point, prelude::*, px,
};

impl Swatch {
    pub const DIAL_SIZE: f32 = 176.;
    pub const DIAL_CENTER_Y: f32 = 81.;
    pub const HUE_INSET: f32 = 22.;
    pub const HUE_TOP: f32 = 164.;
    pub const HUE_HEIGHT: f32 = 32.;
    pub const CUSTOM_DIAL_HEIGHT: f32 = Self::HUE_TOP + Self::HUE_HEIGHT + 12.;
    pub fn tint_dial(family: Neutral, strength: u8, pressed: bool, pulse: f32, hue_focus: bool) -> impl IntoElement {
        TintDial { hue_focus, family, strength: strength.min(100), pressed, pulse: pulse.clamp(0., 1.) }
    }
}
#[derive(IntoElement)]
struct TintDial {
    hue_focus: bool,
    family: Neutral,
    strength: u8,
    pressed: bool,
    pulse: f32,
}

fn disk(x: f32, y: f32, d: f32) -> Div {
    div().absolute().left(px(88. + x - d / 2.)).top(px(Swatch::DIAL_CENTER_Y + y - d / 2.)).size(px(d)).rounded_full()
}
fn polar(fraction: f32, radius: f32, d: f32) -> Div {
    let a = (fraction - 0.5) * std::f32::consts::PI * 1.5;
    disk(a.sin() * radius, -a.cos() * radius, d)
}
fn shade(color: Hsla, y: f32, blur: f32) -> BoxShadow {
    BoxShadow { color, offset: point(px(0.), px(y)), blur_radius: px(blur), spread_radius: px(0.), inset: false }
}
fn wash(a: Hsla, b: Hsla) -> gpui_kit::Background {
    linear_gradient(180., linear_color_stop(a, 0.), linear_color_stop(b, 1.))
}
impl RenderOnce for TintDial {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(w, cx);
        let tint = self.family.preview(c.dark);
        let level = f32::from(self.strength) / 100.;
        let light = c.preview_ink;
        let shadow = Hsla { l: 0.08, ..tint };
        let lit = if c.dark { Hsla { l: 0.84, ..tint } } else { Hsla { l: 0.41, ..tint } };
        let mut face = div()
            .relative()
            .size_full()
            .rounded(Radius::X2l.px())
            .bg(wash(tint.opacity(0.10 + level * 0.52), tint.opacity(level * 0.12)));
        for i in 0..=40 {
            let t = i as f32 / 40.;
            let major = i % 4 == 0;
            let on = t <= level;
            let d = if major { 5. } else { 2. };
            face = face.child(
                polar(t, 62., d)
                    .bg(if on { lit } else { c.fg_strong.opacity(0.22) })
                    .when(on && major, |el| el.shadow(vec![shade(tint, 0., 6.)])),
            );
        }
        let r = if self.pressed { 43. } else { 45. };
        face = face
            .child(
                disk(0., 1., r * 2. + 6.)
                    .bg(shadow.opacity(0.32))
                    .shadow(vec![edge(1., light.opacity(0.48)), shade(shadow.opacity(0.26), 4., 9.)]),
            )
            .child(disk(0., 0., r * 2.).bg(wash(light, light.opacity(0.66))).shadow(vec![shade(
                shadow.opacity(0.38),
                if self.pressed { 1. } else { 3. },
                4.,
            )]));
        for i in 0..88 {
            let a = i as f32 * std::f32::consts::TAU / 88.;
            face = face.child(disk(a.sin() * (r - 2.), a.cos() * (r - 2.), 1.6).bg(shadow.opacity(0.13)));
        }
        face = face
            .child(
                disk(0., 0., 2. * (r - 4.))
                    .bg(wash(light, light.blend(shadow.opacity(0.09))))
                    .shadow(vec![edge(1., light.opacity(0.8)), shade(shadow.opacity(0.15), 1., 2.)]),
            )
            .child(
                polar(level, r - 15., 9.).bg(tint).shadow(vec![edge(1., shadow.opacity(0.18)), shade(light, 1., 1.)]),
            )
            .child(
                div()
                    .absolute()
                    .top(px(131.))
                    .left(px(62.))
                    .w(px(52.))
                    .h(px(24.))
                    .rounded(px(7.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(c.tint)
                    .shadow(vec![edge(c.rim_width, c.ring_subtle)])
                    .child(
                        Text::new(format!("{}%", self.strength))
                            .weight(Weight::Semibold)
                            .color(Fg::Strong)
                            .size(TextSize::Sm),
                    ),
            );
        if self.pulse < 1. && !cx.reduce_motion() {
            let t = self.pulse;
            for i in 0..32 {
                let radius = 51. + (1. - (1. - t).powi(3)) * (17. + (i * 7 % 16) as f32);
                face = face.child(polar(i as f32 / 31., radius, (2. + (i % 4) as f32) * (1. - t)).bg(if i % 2 == 0 {
                    light
                } else {
                    lit
                }));
            }
        }
        if let Neutral::Hue(hue) = self.family {
            face = face.child(
                div()
                    .absolute()
                    .left(px(Swatch::HUE_INSET))
                    .right(px(Swatch::HUE_INSET))
                    .top(px(Swatch::HUE_TOP))
                    .h(px(Swatch::HUE_HEIGHT))
                    .child(Swatch::spectrum(Some(hue), self.hue_focus)),
            );
        }
        Surface::material(Material::Menu).radius(Radius::X2l).w_full().h_full().child(face)
    }
}
