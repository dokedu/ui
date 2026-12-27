//! The kit's semantic colors, resolved per scheme. Components read these; apps never see a color.

use foundation::{Scheme, drop_shadow, halo, hex};
use gpui_kit::{App, BoxShadow, Div, Global, Hsla, Pixels, Window};

use dokedu_theme::ThemePair;
fn to_gpui(value: dokedu_theme::Rgba) -> Hsla {
    hex(u32::from_be_bytes(value))
}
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
    default: Box<Generated>,
    custom: std::collections::HashMap<gpui_kit::WindowId, Box<Generated>>,
    typography: crate::Typography,
    windows: std::collections::HashMap<gpui_kit::WindowId, (Neutral, u8)>,
}

impl Global for ThemeState {}

pub(crate) fn install(cx: &mut App) {
    cx.set_global(ThemeState {
        choice: SchemeChoice::System,
        default: Box::new(Generated::new(ThemePair::default())),
        custom: Default::default(),
        typography: crate::Typography::default(),
        windows: Default::default(),
    });
    cx.on_window_closed(|cx, id| {
        cx.global_mut::<ThemeState>().windows.remove(&id);
        cx.global_mut::<ThemeState>().custom.remove(&id);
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

/// The selected appearance slot. The actual ink and surface direction come from its background.
pub fn appearance_slot(window: &Window, cx: &App) -> Scheme {
    match cx.global::<ThemeState>().choice {
        SchemeChoice::System => Scheme::from_appearance(window.appearance()),
        SchemeChoice::Light => Scheme::Light,
        SchemeChoice::Dark => Scheme::Dark,
    }
}

struct Generated {
    pair: ThemePair,
    slots: [[Colors; 4]; 2],
}
impl Generated {
    fn new(pair: ThemePair) -> Self {
        Self { pair, slots: [pair.light, pair.dark].map(|theme| theme.generate().map(Colors::from)) }
    }
}

/// Set a theme for all windows without an explicit profile. Generation happens only on change.
pub fn set_theme(pair: ThemePair, cx: &mut App) {
    if cx.global::<ThemeState>().default.pair != pair {
        *cx.global_mut::<ThemeState>().default = Generated::new(pair);
        cx.refresh_windows();
    }
}
pub fn theme_pair(cx: &App) -> ThemePair {
    cx.global::<ThemeState>().default.pair
}

/// Set a profile pair, or clear the override to follow the app again.
pub fn set_window_theme(pair: Option<ThemePair>, window: &mut Window, cx: &mut App) {
    let id = window.window_handle().window_id();
    let state = cx.global_mut::<ThemeState>();
    if state.custom.get(&id).map(|p| p.pair) == pair && !state.windows.contains_key(&id) {
        return;
    }
    state.windows.remove(&id);
    if let Some(pair) = pair {
        state.custom.insert(id, Box::new(Generated::new(pair)));
    } else {
        state.custom.remove(&id);
    }
    window.refresh();
}

fn layers<'a>(w: &Window, cx: &'a App) -> &'a [Colors; 4] {
    let state = cx.global::<ThemeState>();
    let id = w.window_handle().window_id();
    let slot = appearance_slot(w, cx);
    if let Some(&(n, Neutral::DEFAULT_STRENGTH)) = state.windows.get(&id) {
        return n.resolved(slot);
    }
    &state.custom.get(&id).unwrap_or(&state.default).slots[slot as usize]
}

pub fn scheme(w: &Window, cx: &App) -> Scheme {
    if layers(w, cx)[0].dark { Scheme::Dark } else { Scheme::Light }
}
pub(crate) fn colors(window: &Window, cx: &App) -> Colors {
    colors_at(window, cx, crate::scope::current(window))
}
pub(crate) fn colors_at(window: &Window, cx: &App, index: usize) -> Colors {
    let mut value = layers(window, cx)[index].clone();
    if window.scale_factor() >= 2. {
        value.rim_width = 0.5;
        value.shadow_ring = value.shadow_ring_thin;
    }
    value
}
#[derive(Clone)]
#[allow(dead_code, reason = "tokens stay available to components as the kit grows")]
pub(crate) struct ToneColors {
    pub border_strong: Hsla,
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

impl From<dokedu_theme::ToneColors> for ToneColors {
    fn from(p: dokedu_theme::ToneColors) -> Self {
        Self {
            subtle: to_gpui(p.subtle),
            subtle_hover: to_gpui(p.subtle_hover),
            subtle_active: to_gpui(p.subtle_active),
            solid: to_gpui(p.solid),
            solid_strong: to_gpui(p.solid_strong),
            text: to_gpui(p.text),
            text_strong: to_gpui(p.text_strong),
            on_solid: to_gpui(p.on_solid),
            border: to_gpui(p.border),
            ring_subtle: to_gpui(p.ring_subtle),
            ring: to_gpui(p.ring),
            border_strong: to_gpui(p.border_strong),
        }
    }
}
#[derive(Clone)]
#[allow(dead_code, reason = "tokens stay available to components as the kit grows")]
pub(crate) struct Colors {
    pub preview_ink: Hsla,
    pub dark: bool,
    pub rim_width: f32,
    pub shadow_ring_thin: Hsla,
    pub inverse: [Hsla; 3],
    pub focus: Hsla,
    pub focus_subtle: Hsla,
    pub surface_hover: Hsla,
    pub surface_pressed: Hsla,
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

impl From<dokedu_theme::Palette> for Colors {
    fn from(p: dokedu_theme::Palette) -> Self {
        Self {
            preview_ink: to_gpui(p.preview_ink),
            dark: p.dark,
            rim_width: 1.,
            layer: p.layer.map(to_gpui),
            tint_subtle: to_gpui(p.tint_subtle),
            tint: to_gpui(p.tint),
            tint_strong: to_gpui(p.tint_strong),
            tint_subtle_solid: to_gpui(p.tint_subtle_solid),
            tint_solid: to_gpui(p.tint_solid),
            tint_strong_solid: to_gpui(p.tint_strong_solid),
            fg_strong: to_gpui(p.fg_strong),
            fg: to_gpui(p.fg),
            fg_subtle: to_gpui(p.fg_subtle),
            fg_weak: to_gpui(p.fg_weak),
            border_subtle: to_gpui(p.border_subtle),
            border: to_gpui(p.border),
            ring_subtle: to_gpui(p.ring_subtle),
            ring: to_gpui(p.ring),
            ring_strong: to_gpui(p.ring_strong),
            primary: to_gpui(p.primary),
            primary_strong: to_gpui(p.primary_strong),
            on_primary: to_gpui(p.on_primary),
            accent: p.accent.into(),
            danger: p.danger.into(),
            success: p.success.into(),
            warning: p.warning.into(),
            info: p.info.into(),
            purple: p.purple.into(),
            overlay: to_gpui(p.overlay),
            shadow_layer: to_gpui(p.shadow_layer),
            shadow_ring: to_gpui(p.shadow_ring),
            shadow_ring_strong: to_gpui(p.shadow_ring_strong),
            border_strong: to_gpui(p.border_strong),
            neutral_fill: p.neutral_fill.map(to_gpui),
            danger_muted: to_gpui(p.danger_muted),
            warning_muted: to_gpui(p.warning_muted),
            attention: p.attention.into(),
            inverse: p.inverse.map(to_gpui),
            focus: to_gpui(p.focus),
            focus_subtle: to_gpui(p.focus_subtle),
            surface_hover: to_gpui(p.surface_hover),
            surface_pressed: to_gpui(p.surface_pressed),
            shadow_ring_thin: to_gpui(p.shadow_ring_thin),
        }
    }
}

impl Colors {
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
                border_strong: self.border_strong,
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

    /// A raised surface's density-aware edge: a ring just outside the element, with concentric corners. Add it as a
    /// child of a `relative` element with corner radius `radius`.
    pub fn material_edge(&self, radius: Pixels, color: Option<Hsla>) -> Div {
        halo(radius, 0., if color.is_some() { 1. } else { self.rim_width }, color.unwrap_or(self.shadow_ring))
    }

    /// `material_edge` for an element whose corners differ, like a button inside a button group.
    pub fn material_edge_corners(&self, radii: gpui_kit::Corners<Pixels>, color: Option<Hsla>) -> Div {
        foundation::halo_corners(
            radii,
            0.,
            if color.is_some() { 1. } else { self.rim_width },
            color.unwrap_or(self.shadow_ring),
        )
    }
}

use crate::Neutral;
impl Neutral {
    pub const ALL: [Self; 6] = [Self::Gray, Self::Blue, Self::Teal, Self::Violet, Self::Terracotta, Self::Slate];
    fn tint_layers(self, dark: bool, strength: u8) -> [Colors; 4] {
        let (theme, seed) = self.tint_seed(dark, strength);
        let Some(rgb) = seed else { return theme.generate().map(Colors::from) };
        let (tokens, layers) = theme.generate_srgb([rgb.r, rgb.g, rgb.b]);
        let layer = layers.map(|[r, g, b]| gpui_kit::Rgba { r, g, b, a: 1. }.into());
        tokens.map(|p| Colors { layer, ..Colors::from(p) })
    }
    #[cfg(feature = "native-host")]
    pub fn native_tint(self, dark: bool, strength: u8) -> NativeColors {
        if strength == Self::DEFAULT_STRENGTH {
            return self.native(dark);
        }
        NativeColors::from_colors(&self.tint_layers(dark, strength)[0])
    }
    fn resolved(self, scheme: Scheme) -> &'static [Colors; 4] {
        use std::sync::OnceLock;
        static CACHE: [[OnceLock<Box<[Colors; 4]>>; 2]; Neutral::COUNT] =
            [const { [const { OnceLock::new() }; 2] }; Neutral::COUNT];
        CACHE[self.slot()][scheme as usize]
            .get_or_init(|| Box::new(self.tint_layers(scheme == Scheme::Dark, Self::DEFAULT_STRENGTH)))
    }
    /// Semantic tokens for native window compositing.
    #[cfg(feature = "native-host")]
    pub fn native(self, dark: bool) -> NativeColors {
        let c = &self.resolved(if dark { Scheme::Dark } else { Scheme::Light })[0];
        NativeColors::from_colors(c)
    }
}
#[cfg(feature = "native-host")]
impl NativeColors {
    /// Resolve a standalone profile once when it changes, before drawing host chrome.
    pub fn from_theme(theme: dokedu_theme::ThemeColors) -> Self {
        Self::from_colors(&Colors::from(theme.generate()[0]))
    }
    fn from_colors(c: &Colors) -> Self {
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
    set_window_tint(value, Neutral::DEFAULT_STRENGTH, w, cx)
}
/// Cache non-default strengths only for the lifetime of the window.
pub fn set_window_tint(value: Neutral, strength: u8, w: &mut Window, cx: &mut App) {
    let id = w.window_handle().window_id();
    let state = cx.global_mut::<ThemeState>();
    let strength = strength.min(100);
    if state.windows.get(&id) == Some(&(value, strength)) {
        return;
    }
    state.windows.insert(id, (value, strength));
    if strength == Neutral::DEFAULT_STRENGTH {
        state.custom.remove(&id);
    } else {
        let pair = ThemePair { light: value.tinted_theme(false, strength), dark: value.tinted_theme(true, strength) };
        state.custom.insert(
            id,
            Box::new(Generated { pair, slots: [false, true].map(|dark| value.tint_layers(dark, strength)) }),
        );
    }
    w.refresh();
}
pub fn window_neutral(w: &Window, cx: &App) -> Neutral {
    cx.global::<ThemeState>().windows.get(&w.window_handle().window_id()).map(|v| v.0).unwrap_or_default()
}

#[cfg(test)]
mod palette_tests {
    use super::*;
    #[test]
    fn hue_sweep_keeps_sub_byte_layer_changes() {
        for dark in [false, true] {
            let mut last = Neutral::Hue(359).tint_layers(dark, 48)[0].layer[0];
            let mut previous: gpui_kit::Rgba = Neutral::Hue(359).preview(dark).into();
            for h in 0..360 {
                let n = Neutral::Hue(h);
                let current = n.tint_layers(dark, 48)[0].layer[0];
                assert_ne!(last, current, "stalled at {h} dark={dark}");
                let rgb: gpui_kit::Rgba = current.into();
                let packed = u32::from_be_bytes([0., rgb.r, rgb.g, rgb.b].map(|v| (v * 255.).round() as u8));
                assert_eq!(packed, n.tinted_theme(dark, 48).background);
                let next: gpui_kit::Rgba = n.preview(dark).into();
                for d in [next.r - previous.r, next.g - previous.g, next.b - previous.b] {
                    assert!(d.abs() * 255. < 6., "{h} {d}");
                }
                last = current;
                previous = next;
            }
        }
    }
    #[test]
    fn custom_windows_use_the_slot_but_follow_the_background_for_ink() {
        use gpui_kit::{Empty, TestAppContext, px, size};
        let mut cx = TestAppContext::single();
        cx.update(|cx| {
            install(cx);
            set_scheme(SchemeChoice::Light, cx);
        });
        let pair = ThemePair::new(0x190c3b, 0xdbd1f2, 0xffd060);
        let id = cx.open_window(size(px(100.), px(100.)), move |w, cx| {
            set_window_theme(Some(pair), w, cx);
            Empty
        });
        cx.run_until_parked();
        id.update(&mut cx, |_, w, cx| {
            assert_eq!(appearance_slot(w, cx), Scheme::Light);
            assert_eq!(scheme(w, cx), Scheme::Dark);
            assert_eq!(colors(w, cx).accent.solid, hex(0xffd060ff));
            set_scheme(SchemeChoice::Dark, cx);
            assert_eq!(scheme(w, cx), Scheme::Light);
            assert_eq!(colors(w, cx).layer[0], hex(0xdbd1f2ff));
            set_window_theme(None, w, cx);
            assert_eq!(scheme(w, cx), Scheme::Dark);
            set_window_theme(Some(pair), w, cx);
            w.remove_window();
        })
        .unwrap();
        cx.run_until_parked();
        cx.update(|cx| assert!(cx.global::<ThemeState>().custom.is_empty()));
        cx.quit();
    }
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
                    let base = colors(w, cx).layer;
                    assert_eq!(base, n.resolved(appearance_slot(w, cx))[0].layer);
                    set_window_tint(n, 85, w, cx);
                    assert_ne!(base, colors(w, cx).layer);
                    assert_eq!(window_neutral(w, cx), n);
                    set_window_neutral(n, w, cx);
                    assert_eq!(base, colors(w, cx).layer);
                    w.remove_window();
                })
                .unwrap();
        }
        cx.run_until_parked();
        cx.update(|cx| assert!(cx.global::<ThemeState>().windows.is_empty()));
        cx.quit();
    }
    #[test]
    fn profile_tints_keep_independent_status_and_accent_seeds() {
        for scheme in [Scheme::Light, Scheme::Dark] {
            let gray = &Neutral::Gray.resolved(scheme)[0];
            for n in Neutral::ALL.into_iter().chain((0..360).map(Neutral::Hue)) {
                let c = &n.resolved(scheme)[0];
                assert_eq!(gray.accent.solid, c.accent.solid);
                assert_eq!(gray.danger.text, c.danger.text);
                if n == Neutral::Gray {
                    continue;
                }
                assert_ne!(gray.layer[0], c.layer[0]);
            }
        }
    }
}
