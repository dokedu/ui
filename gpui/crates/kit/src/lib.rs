//! Dokedu UI for GPUI, with generated semantic colors,
//! materials for raised surfaces, and components with shared `size`, `tone` and `variant` props.
//!
//! Apps compose screens from the components here and position them with [`Layout`]. They never set
//! colors, type, padding or radius themselves; the workspace Clippy configuration rejects that outside
//! the kit. If a design needs something the kit can't express, the kit gets a new prop or component.
//!
//! ## Guardrails
//!
//! A caller can place and size a component:
//!
//! ```
//! # use dokedu_ui::prelude::*;
//! # use gpui_kit::px;
//! let _ = Button::new("save", "Save").w(px(120.)).flex_grow().mt(Space::S2);
//! ```
//!
//! but not restyle it. Components don't implement GPUI's `Styled`, so this doesn't compile:
//!
//! ```compile_fail
//! # use dokedu_ui::prelude::*;
//! # use gpui_kit::{Styled as _, red};
//! let _ = Button::new("save", "Save").bg(red());
//! ```
//!
//! Spacing comes from the scale, never a raw number:
//!
//! ```compile_fail
//! # use dokedu_ui::prelude::*;
//! let _ = Stack::row().gap(13.0);
//! ```
//!
//! The color palette is private to the kit; components and apps use semantic tokens:
//!
//! ```compile_fail
//! let _ = dokedu_ui::theme::Colors;
//! ```
//!
//! A color page names tokens and lets the kit draw them. A `Swatch` can be placed:
//!
//! ```
//! # use dokedu_ui::prelude::*;
//! # use gpui_kit::px;
//! let _ = Swatch::token(ColorToken::Primary).ml(Space::S2);
//! ```
//!
//! but not restyled, and a token never turns into a color an app could use:
//!
//! ```compile_fail
//! # use dokedu_ui::prelude::*;
//! # use gpui_kit::{Styled as _, red};
//! let _ = Swatch::token(ColorToken::Primary).bg(red());
//! ```
//!
//! ```compile_fail
//! # use dokedu_ui::prelude::*;
//! let _: gpui_kit::Hsla = ColorToken::Primary.into();
//! ```
#![allow(clippy::disallowed_methods, reason = "the kit is where visual styles are defined")]

mod components;
mod neutral;

mod scope;
pub use dokedu_theme::{PRESETS, ThemeColors, ThemePair};
pub use theme::{appearance_slot, set_theme, set_window_theme, theme_pair};
mod theme;
pub use neutral::Neutral;
#[cfg(all(feature = "native-host", target_os = "macos"))]
pub mod native_motion;
mod typography;
#[cfg(feature = "native-host")]
pub use theme::NativeColors;
pub use theme::{set_typography, set_window_neutral, set_window_tint, typography, window_neutral};
pub use typography::{BodySize, Typography, UiFont};
pub mod tokens;

pub use components::*;
pub use foundation::Layout;
pub use theme::{SchemeChoice, scheme, scheme_choice, set_scheme};
pub use tokens::{Easing, Fg, Layer, Material, Radius, Size, Space, TextSize, Tone, Weight};

use gpui_kit::App;

/// Everything an app file needs: components, tokens and the `Layout` trait.
pub mod prelude {
    pub use crate::components::*;
    pub use crate::tokens::*;
    pub use foundation::Layout;
}

/// Sets up the kit. Call once at startup, before opening windows.
pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    theme::install(cx);
    components::breadcrumb::init(cx);
    cx.text_system().add_fonts(components::icon::fonts()).expect("the kit's bundled fonts load");
}

/// Interaction supplied by a native host that already owns pointer capture and focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Interaction {
    #[default]
    Idle,
    Hover,
    Pressed,
    Focus,
}
impl Interaction {
    pub fn row(self, selected: bool) -> Surface {
        match self {
            Self::Pressed | Self::Focus => Surface::tint_strong(),
            _ if selected => Surface::tint_strong(),
            Self::Hover => Surface::tint(),
            Self::Idle => Surface::clear(),
        }
        .radius(Radius::Lg)
    }
    /// A menu row with custom content and native hit testing.
    pub fn menu_row(self, selected: bool) -> Surface {
        self.row(selected).row().align(Align::Center).gap(Space::S2).px(Space::S2).w_full().h_full()
    }
}
