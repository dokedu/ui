use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "collapsible",
    title: "Collapsible",
    group: Group::Display,
    description: "One section that shows and hides.",
    build: |window, cx| {
        cx.new(|cx| CollapsiblePage {
            // `KITCHEN_OPEN=collapsible` starts with the section open, for screenshots
            open: std::env::var("KITCHEN_OPEN").is_ok_and(|v| v == "collapsible"),
            domain: cx.new(|cx| InputState::new(window, cx).placeholder("workspace.example.com")),
        })
        .into()
    },
};

pub struct CollapsiblePage {
    open: bool,
    domain: gpui_kit::Entity<InputState>,
}

impl Render for CollapsiblePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(
                Collapsible::new("advanced")
                    .w_full()
                    .max_w(px(448.))
                    .gap(Space::S2)
                    .open(self.open)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        cx.notify();
                    }))
                    .trigger(Button::new("advanced-trigger", "Advanced settings").variant(Variant::Ghost))
                    .chevron()
                    .child(
                        Surface::layer(Layer::L1)
                            .radius(Radius::Lg)
                            .p(Space::S3)
                            .gap(Space::S2)
                            .child(
                                Text::new("Custom domain, data retention and audit logs for the organization.")
                                    .color(Fg::Subtle),
                            )
                            .child(Input::new(&self.domain)),
                    ),
            ),
            Section::new("Disabled").child(
                Collapsible::new("disabled")
                    .w_full()
                    .max_w(px(448.))
                    .gap(Space::S2)
                    .disabled(true)
                    .trigger(Button::new("disabled-trigger", "Advanced settings").variant(Variant::Ghost))
                    .chevron()
                    .child(Text::new("Custom domain, data retention and audit logs.")),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
