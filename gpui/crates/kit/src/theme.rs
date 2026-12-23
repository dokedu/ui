//! The kit's semantic colors, resolved per scheme. Components read these; apps never see a color.

use foundation::{LightDark, Scheme, drop_shadow, halo, hex, mix_oklch};
use gpui_kit::{App, BoxShadow, Div, Global, Hsla, Pixels, Window};

use crate::palette::*;
use crate::tokens::{Material, Shadow, Tone};

/// Which scheme the app uses. `System` follows the window's appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SchemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

pub(crate) struct ThemeState {
    choice: SchemeChoice,
    typography: crate::Typography,
    windows: std::collections::HashMap<gpui_kit::WindowId, Neutral>,
}

impl Global for ThemeState {}

pub(crate) fn install(cx: &mut App) {
    cx.set_global(ThemeState {
        choice: SchemeChoice::System,
        typography: crate::Typography::default(),
        windows: Default::default(),
    });
    cx.on_window_closed(|cx, id| {
        cx.global_mut::<ThemeState>().windows.remove(&id);
    })
    .detach();
}

/// Choose the app's typography after initialization. Existing windows redraw.
pub fn set_typography(value: crate::Typography, cx: &mut App) {
    if typography(cx) != value {
        cx.global_mut::<ThemeState>().typography = value;
        cx.refresh_windows();
    }
}

pub fn typography(cx: &App) -> crate::Typography {
    cx.global::<ThemeState>().typography
}

/// Sets the app's color scheme and redraws every window.
pub fn set_scheme(choice: SchemeChoice, cx: &mut App) {
    cx.global_mut::<ThemeState>().choice = choice;
    cx.refresh_windows();
}

pub fn scheme_choice(cx: &App) -> SchemeChoice {
    cx.global::<ThemeState>().choice
}

/// The scheme in effect for a window.
pub fn scheme(window: &Window, cx: &App) -> Scheme {
    match cx.global::<ThemeState>().choice {
        SchemeChoice::System => Scheme::from_appearance(window.appearance()),
        SchemeChoice::Light => Scheme::Light,
        SchemeChoice::Dark => Scheme::Dark,
    }
}

/// The resolved colors for a window. Kit components call this in `render`.
pub(crate) fn colors(window: &Window, cx: &App) -> Colors {
    window_neutral(window, cx).resolved(scheme(window, cx)).clone()
}

#[derive(Clone)]
#[allow(dead_code, reason = "tokens stay available to components as the kit grows")]
pub(crate) struct ToneColors {
    pub subtle: Hsla,
    pub subtle_hover: Hsla,
    pub subtle_active: Hsla,
    pub solid: Hsla,
    pub solid_strong: Hsla,
    pub text: Hsla,
    pub text_strong: Hsla,
    pub on_solid: Hsla,
    pub border: Hsla,
    pub ring_subtle: Hsla,
    pub ring: Hsla,
}

impl ToneColors {
    fn from_scale(scale: &[LightDark; 12], on_solid: LightDark, scheme: Scheme) -> Self {
        let step = |n: usize| scale[n - 1].resolve(scheme);
        Self {
            subtle: step(3),
            subtle_hover: step(4),
            subtle_active: step(5),
            solid: step(9),
            solid_strong: step(10),
            text: step(11),
            text_strong: step(12),
            on_solid: on_solid.resolve(scheme),
            border: step(7),
            ring_subtle: step(7),
            ring: step(8),
        }
    }
}

#[derive(Clone)]
#[allow(dead_code, reason = "tokens stay available to components as the kit grows")]
pub(crate) struct Colors {
    pub layer: [Hsla; 4],
    pub tint_subtle: Hsla,
    pub tint: Hsla,
    pub tint_strong: Hsla,
    pub tint_subtle_solid: Hsla,
    pub tint_solid: Hsla,
    pub tint_strong_solid: Hsla,
    pub fg_strong: Hsla,
    pub fg: Hsla,
    pub fg_subtle: Hsla,
    pub fg_weak: Hsla,
    pub border_subtle: Hsla,
    pub border: Hsla,
    pub ring_subtle: Hsla,
    pub ring: Hsla,
    pub ring_strong: Hsla,
    pub primary: Hsla,
    pub primary_strong: Hsla,
    pub on_primary: Hsla,
    pub accent: ToneColors,
    pub danger: ToneColors,
    pub success: ToneColors,
    pub warning: ToneColors,
    pub info: ToneColors,
    pub purple: ToneColors,
    pub overlay: Hsla,
    pub shadow_layer: Hsla,
    pub shadow_ring: Hsla,
    pub shadow_ring_strong: Hsla,
    /// Emphasized component borders (`border-neutral-strong`).
    pub border_strong: Hsla,
    /// Opaque neutral fills between the tints and primary: subtle, default, strong. Scrollbar thumbs and
    /// neutral indicators.
    pub neutral_fill: [Hsla; 3],
    /// Status text pulled toward secondary text, for failures and cautions inside quiet rows.
    pub danger_muted: Hsla,
    pub warning_muted: Hsla,
    /// Orange: items needing attention. Not a `Tone` (yet); the colors page shows it.
    pub attention: ToneColors,
}

const WHITE: LightDark = LightDark::fixed(0xffffffff);

impl Colors {
    fn resolve(scheme: Scheme, n: Neutral) -> Self {
        let scale = n.scale(scheme == Scheme::Dark);
        let gray = |i: usize| scale.solid[i - 1];
        let gray_a = |i: usize| scale.alpha[i - 1];
        let pick = |light: Hsla, dark: Hsla| match scheme {
            Scheme::Light => light,
            Scheme::Dark => dark,
        };
        let mut blue = ToneColors::from_scale(&BLUE, WHITE, scheme);
        if matches!(scheme, Scheme::Dark) {
            blue.text = BLUE[9].resolve(scheme);
        }
        Self {
            layer: [
                pick(gray(2), gray(1)),
                pick(gray(1), gray(2)),
                pick(hex(0xffffffff), gray(3)),
                pick(hex(0xffffffff), gray(5)),
            ],
            tint_subtle: gray_a(2),
            tint: gray_a(3),
            tint_strong: gray_a(4),
            tint_subtle_solid: gray(3),
            tint_solid: gray(4),
            tint_strong_solid: gray(5),
            fg_strong: gray(12),
            fg: gray(12),
            fg_subtle: gray(11),
            fg_weak: gray(9),
            border_subtle: gray(4),
            border: gray(6),
            ring_subtle: gray(6),
            ring: gray(7),
            ring_strong: gray(8),
            primary: gray(12),
            primary_strong: pick(mix_oklch(gray(12), gray(11), 0.35), gray(11)),
            on_primary: gray(1),
            accent: blue.clone(),
            danger: ToneColors::from_scale(&RED, WHITE, scheme),
            success: ToneColors::from_scale(&GREEN, WHITE, scheme),
            warning: ToneColors::from_scale(&AMBER, LightDark::fixed(0x202020ff), scheme),
            info: blue,
            purple: ToneColors::from_scale(&PURPLE, WHITE, scheme),
            overlay: hex(0x00000066),
            shadow_layer: pick(hex(0x0000000a), hex(0x0000004d)),
            shadow_ring: pick(gray(4), gray_a(4)),
            shadow_ring_strong: gray(7),
            border_strong: gray(7),
            neutral_fill: [gray(6), gray(7), gray(8)],
            danger_muted: mix_oklch(RED[10].resolve(scheme), gray(11), 0.4),
            warning_muted: mix_oklch(AMBER[10].resolve(scheme), gray(11), 0.45),
            attention: ToneColors::from_scale(&ORANGE, WHITE, scheme),
        }
    }

    /// Colors for a tone. Neutral has no scale of its own, so it is assembled from grays.
    pub fn tone(&self, tone: Tone) -> ToneColors {
        match tone {
            Tone::Neutral => ToneColors {
                subtle: self.tint_subtle_solid,
                subtle_hover: self.tint_solid,
                subtle_active: self.tint_strong_solid,
                solid: self.primary,
                solid_strong: self.primary_strong,
                text: self.fg_strong,
                text_strong: self.fg_strong,
                on_solid: self.on_primary,
                border: self.border,
                ring_subtle: self.ring_subtle,
                ring: self.ring_strong,
            },
            Tone::Danger => self.danger.clone(),
            Tone::Success => self.success.clone(),
            Tone::Warning => self.warning.clone(),
            Tone::Info => self.info.clone(),
            Tone::Purple => self.purple.clone(),
        }
    }

    /// A raised surface's elevation: layered drop shadows, from the CSS shadow scale.
    pub fn material_shadows(&self, material: Material) -> Vec<BoxShadow> {
        material.shadow().map(|shadow| self.shadows(shadow)).unwrap_or_default()
    }

    /// A step of the raw shadow scale.
    pub fn shadows(&self, shadow: Shadow) -> Vec<BoxShadow> {
        shadow.layers().iter().map(|&(y, blur)| drop_shadow(y, blur, self.shadow_layer)).collect()
    }

    /// A raised surface's 1px edge: a ring just outside the element, with concentric corners. Add it as a
    /// child of a `relative` element with corner radius `radius`.
    pub fn material_edge(&self, radius: Pixels, color: Option<Hsla>) -> Div {
        halo(radius, 0., 1., color.unwrap_or(self.shadow_ring))
    }

    /// `material_edge` for an element whose corners differ, like a button inside a button group.
    pub fn material_edge_corners(&self, radii: gpui_kit::Corners<Pixels>, color: Option<Hsla>) -> Div {
        foundation::halo_corners(radii, 0., 1., color.unwrap_or(self.shadow_ring))
    }
}

use crate::Neutral;
impl Neutral {
    pub const ALL: [Self; 6] = [Self::Gray, Self::Blue, Self::Teal, Self::Violet, Self::Terracotta, Self::Slate];
    fn resolved(self, scheme: Scheme) -> &'static Colors {
        use std::sync::OnceLock;
        static CACHE: [[OnceLock<Colors>; 2]; Neutral::COUNT] =
            [const { [const { OnceLock::new() }; 2] }; Neutral::COUNT];
        CACHE[self.slot()][scheme as usize].get_or_init(|| Colors::resolve(scheme, self))
    }
    /// Semantic tokens for native window compositing.
    #[cfg(feature = "native-host")]
    pub fn native(self, dark: bool) -> NativeColors {
        let c = self.resolved(if dark { Scheme::Dark } else { Scheme::Light });
        NativeColors {
            page: c.layer[0],
            raised: c.layer[2],
            subtle: c.tint_subtle,
            tint: c.tint,
            strong: c.tint_strong,
            solid: c.tint_solid,
            strong_solid: c.tint_strong_solid,
            neutral: c.neutral_fill[0],
            ink: c.fg,
            warning: c.warning.text,
            weak: c.fg_weak,
        }
    }
}
#[cfg(feature = "native-host")]
#[derive(Clone, Copy)]
pub struct NativeColors {
    pub page: Hsla,
    pub raised: Hsla,
    pub subtle: Hsla,
    pub tint: Hsla,
    pub strong: Hsla,
    pub solid: Hsla,
    pub strong_solid: Hsla,
    pub neutral: Hsla,
    pub ink: Hsla,
    pub warning: Hsla,
    pub weak: Hsla,
}

pub fn set_window_neutral(value: Neutral, w: &mut Window, cx: &mut App) {
    let id = w.window_handle().window_id();
    let state = cx.global_mut::<ThemeState>();
    if state.windows.get(&id).copied().unwrap_or_default() != value {
        state.windows.insert(id, value);
        w.refresh();
    }
}
pub fn window_neutral(w: &Window, cx: &App) -> Neutral {
    cx.global::<ThemeState>().windows.get(&w.window_handle().window_id()).copied().unwrap_or_default()
}

#[cfg(test)]
mod palette_tests {
    use super::*;
    #[test]
    fn simultaneous_windows_keep_their_own_palette() {
        use gpui_kit::{Empty, TestAppContext, px, size};
        let mut cx = TestAppContext::single();
        cx.update(install);
        let mut open = |n| {
            cx.open_window(size(px(100.), px(100.)), move |w, cx| {
                set_window_neutral(n, w, cx);
                Empty
            })
        };
        let a = open(Neutral::Blue);
        let b = open(Neutral::Teal);
        cx.run_until_parked();
        for (window, n) in [(a, Neutral::Blue), (b, Neutral::Teal)] {
            window
                .update(&mut cx, |_, w, cx| {
                    assert_eq!(window_neutral(w, cx), n);
                    assert_eq!(colors(w, cx).layer, n.resolved(scheme(w, cx)).layer);
                    w.remove_window();
                })
                .unwrap();
        }
        cx.run_until_parked();
        cx.update(|cx| assert!(cx.global::<ThemeState>().windows.is_empty()));
        cx.quit();
    }
    #[test]
    fn overlays_preserve_the_profile_and_status_colors_are_independent() {
        for scheme in [Scheme::Light, Scheme::Dark] {
            let gray = Neutral::Gray.resolved(scheme);
            for n in Neutral::ALL.into_iter().chain((0..360).map(Neutral::Hue)) {
                let c = n.resolved(scheme);
                assert_eq!(gray.accent.solid, c.accent.solid);
                assert_eq!(gray.danger.text, c.danger.text);
                if n == Neutral::Gray {
                    continue;
                }
                assert_ne!(gray.layer[0], c.layer[0]);
                let s = n.scale(scheme == Scheme::Dark);
                for (target, overlay) in s.solid.into_iter().zip(s.alpha) {
                    let actual: gpui_kit::Rgba = foundation::over(overlay, s.solid[0]).into();
                    let expected: gpui_kit::Rgba = target.into();
                    for d in [actual.r - expected.r, actual.g - expected.g, actual.b - expected.b] {
                        assert!(d.abs() < 0.004);
                    }
                }
            }
        }
    }
}
