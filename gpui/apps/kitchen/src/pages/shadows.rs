//! Elevation: the raw shadow scale, the materials built on it, and the edge variables, after Dokedu's
//! shadows page.

use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use super::typography::{TokenRow, divided};
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "shadows",
    title: "Shadows",
    group: Group::Foundations,
    description: "Elevations and the materials built on them.",
    build: |_, cx| cx.new(|_| ShadowsPage).into(),
};

pub struct ShadowsPage;

fn overlap() -> impl IntoElement {
    let menu = Surface::material(Material::Menu)
        .radius(Radius::Xl)
        .absolute()
        .top(px(64.))
        .right(px(-96.))
        .w(px(192.))
        .p(Space::S1)
        .children(
            [
                (Icon::User, "Profile", Fg::Strong),
                (Icon::Settings, "Settings", Fg::Strong),
                (Icon::Logout, "Log out", Fg::Tone(Tone::Danger)),
            ]
            .map(|(icon, label, color)| {
                Stack::row().h(px(32.)).px(Space::S2_5).gap(Space::S2).child(icon).child(Text::new(label).color(color))
            }),
        );
    Surface::layer(Layer::L1).row().justify(Justify::Center).radius(Radius::Xl).px(Space::S6).py(Space::S16).child(
        Surface::material(Material::Large)
            .radius(Radius::Xl)
            .relative()
            .w(px(320.))
            .h(px(160.))
            .p(Space::S4)
            .child(Text::new("Members").weight(Weight::Medium).color(Fg::Strong))
            .child(Text::new("12 people in this workspace.").color(Fg::Subtle))
            .child(menu),
    )
}

fn edges(samples: &[(MaterialEdge, u8)]) -> impl IntoElement + use<> {
    Stack::row().gap(Space::S3).children(samples.iter().map(|&(edge, width)| Swatch::material_edge(edge, width)))
}

impl Render for ShadowsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use MaterialEdge::*;
        let row = |token| TokenRow::new(token).compact(window.viewport_size().width < px(640.));
        let shadows = [
            (Shadow::Sm, "shadow-sm", "2 layers", "Default: controls, cards and panels resting on the page."),
            (Shadow::Lg, "shadow-lg", "3 layers", "Menus, popovers, tooltips and toasts."),
            (Shadow::Xl, "shadow-xl", "3 layers", "Dialogs and drawers."),
        ];
        let materials = [
            (Material::Base, "material-border", "Edge only", "A surface set apart by its edge alone, no lift."),
            (Material::Large, "material-default", "Edge · shadow-sm", "Buttons, inputs, cards and panels."),
            (Material::Menu, "material-lg", "Edge · shadow-lg", "Menus, popovers, tooltips and toasts."),
            (Material::Modal, "material-xl", "Edge · shadow-xl", "Dialogs and drawers."),
        ];
        let sample = |surface: Surface| surface.radius(Radius::Lg).w(px(80.)).h(px(40.)).my(Space::S2);
        let sections = vec![
            Section::new("Scale").plain().child(divided(shadows.map(|(shadow, token, value, about)| {
                row(token).value(value).description(about).preview(sample(Surface::layer(Layer::L2).elevation(shadow)))
            }))),
            Section::new("Materials").plain().child(divided(materials.map(|(material, token, value, about)| {
                row(token).value(value).description(about).preview(sample(Surface::material(material)))
            }))),
            Section::new("Overlap").plain().child(overlap()),
            Section::new("Edges and focus").plain().child(divided([
                row("--material-edge")
                    .value("1px ring")
                    .description("The hairline edge. Inputs strengthen it on hover.")
                    .preview(edges(&[(Default, 0), (Strong, 0), (Focus, 0)])),
                row("--material-halo-color")
                    .value("Ring color")
                    .description("An outer halo for focus and invalid states.")
                    .preview(edges(&[(Focus, 2), (Danger, 2)])),
                row("--material-halo-width")
                    .value("Default 0px")
                    .description("How far the halo reaches past the edge.")
                    .preview(edges(&[(Focus, 0), (Focus, 2), (Focus, 4)])),
            ])),
        ];
        page(&INFO, sections, window, cx)
    }
}
