//! Every way an app might bypass the kit. Clippy must reject each marked line.
use dokedu_ui::prelude::*;
use gpui_kit::{Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px, rgb};

struct Violations;

impl Render for Violations {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Screen::new().child(
            div() // VIOLATION: gpui::div
                .bg(rgb(0xff0000)) // VIOLATION: Styled::bg, gpui::rgb
                .text_color(gpui_kit::hsla(0., 0., 0., 1.)) // VIOLATION: Styled::text_color, gpui::hsla
                .rounded(px(3.)) // VIOLATION: Styled::rounded
                .child(Button::new("ok", "OK")),
        )
    }
}

#[allow(dead_code)] // VIOLATION: allow without a reason
fn unused() {}

fn main() {
    let _ = Violations;
}
