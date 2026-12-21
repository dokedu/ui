//! Strata: the foundation for consistent, agent-friendly UI kits on GPUI.
//!
//! A kit built on Strata owns its tokens and components. Strata supplies the parts every kit needs:
//! color math and light/dark pairs, the spacing scale, shadow builders, and the [`Layout`] trait, which
//! lets apps position a component without restyling it. Behavior (focus, keyboard, accessibility) comes
//! from `gpui-base`.
//!
//! Visual styling is defined in kits, not apps. Apps get a Clippy configuration that rejects raw colors
//! and direct styling, so the only way to change how something looks is to change the kit.
#![allow(clippy::disallowed_methods, reason = "the foundation builds the color and style values kits are made of")]

mod color;
mod layout;
mod shadow;
mod space;

pub use color::{LightDark, Scheme, hex, mix_oklch, over, retint};
pub use layout::{Layout, LayoutStyle};
pub use shadow::{drop_shadow, edge, halo, halo_corners};
pub use space::Space;
