//! Elevation: the raw shadow scale, the materials built on it, and the edge variables, after Dokedu's
//! shadows page.

use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Window, px};

use super::typography::{TokenRow, divided, prose};
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "shadows",
    title: "Shadows",
    group: Group::Foundations,
    description: "Layered elevation shadows and material presets.",
    build: |window, cx| {
        cx.new(|cx| ShadowsPage { edge: cx.new(|cx| InputState::new(window, cx).placeholder("Hover or focus me")) })
            .into()
    },
};

pub struct ShadowsPage {
    edge: Entity<InputState>,
}

impl Render for ShadowsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shadows = [
            (Shadow::X2s, "shadow-2xs", "1 layer", "Hairline lift for small controls."),
            (Shadow::Xs, "shadow-xs", "2 layers", "Panels resting on the page."),
            (Shadow::Sm, "shadow-sm", "3 layers", "Larger panels."),
            (Shadow::Md, "shadow-md", "4 layers", "Tooltips."),
            (Shadow::Lg, "shadow-lg", "5 layers", "Menus and popovers."),
            (Shadow::Xl, "shadow-xl", "6 layers", "Dialogs."),
            (Shadow::X2l, "shadow-2xl", "7 layers", "Full-screen surfaces."),
        ];
        let materials = [
            (Material::Base, "material-base", "Edge only", "A raised surface with only a hairline edge."),
            (Material::Small, "material-small", "Edge · shadow-2xs", "Buttons, inputs, and compact controls."),
            (Material::Medium, "material-medium", "Edge · shadow-xs", "Small panels and cards."),
            (Material::Large, "material-large", "Edge · shadow-sm", "Larger panels."),
            (Material::Tooltip, "material-tooltip", "Edge · shadow-md", "Tooltips."),
            (Material::Menu, "material-menu", "Edge · shadow-lg", "Menus, popovers, and other floating panels."),
            (Material::Modal, "material-modal", "Edge · shadow-xl", "Dialogs and drawers."),
            (Material::Fullscreen, "material-fullscreen", "Edge · shadow-2xl", "Full-screen surfaces."),
        ];
        let sample = |surface: Surface| surface.radius(Radius::Lg).w(px(80.)).h(px(40.)).my(Space::S2);
        let sections = vec![
            Section::intro().child(prose(
                "Each shadow step stacks smaller layers for a soft falloff. Blur stays dark in both themes; in dark mode the hairline edge turns into a light rim and carries the elevation.",
            )),
            Section::new("Scale")
                .plain()
                .child(prose("Raw shadows are primitives. Most surfaces use a material."))
                .child(divided(shadows.map(|(shadow, token, value, about)| {
                    TokenRow::new(token)
                        .value(value)
                        .description(about)
                        .preview(sample(Surface::layer(Layer::L2).elevation(shadow)))
                }))),
            Section::new("Materials")
                .plain()
                .child(prose(
                    "One utility per surface role: fill, hairline edge, and shadow. Set the radius separately with \
                     rounded-*.",
                ))
                .child(divided(materials.map(|(material, token, value, about)| {
                    TokenRow::new(token).value(value).description(about).preview(sample(Surface::material(material)))
                }))),
            Section::new("Edges and focus")
                .plain()
                .child(prose("Components tune a material's edge through these variables instead of adding borders."))
                .child(divided([
                    TokenRow::new("--material-edge")
                        .value("1px ring")
                        .description("The hairline edge. Inputs strengthen it on hover.")
                        .preview(Input::new(&self.edge).w(px(224.))),
                    TokenRow::new("--material-halo-color")
                        .value("Ring color")
                        .description("An outer halo for focus and invalid states.")
                        .preview(Stack::row()),
                    TokenRow::new("--material-halo-width")
                        .value("Default 0px")
                        .description("How far the halo reaches past the edge.")
                        .preview(Stack::row()),
                ])),
        ];
        page(&INFO, sections, window, cx)
    }
}
