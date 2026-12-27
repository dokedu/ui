use dokedu_ui::{BodySize, Typography, UiFont, prelude::*, set_typography, typography};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, TestAppContext, Window, WindowOptions, px,
};
mod support;

struct Sample;

impl Render for Sample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let label = "Search or enter address";
        Screen::new().child(
            Stack::row()
                .child(Stack::row().id("label").child(Text::new(label).truncate()))
                .child(Button::new("button", label)),
        )
    }
}

#[gpui_kit::test]
fn typography_updates_existing_labels_and_controls_without_resizing_hit_areas(cx: &mut TestAppContext) {
    let (window, _) = support::open(cx, |cx| {
        dokedu_ui::init(cx);
        assert_eq!(typography(cx), Typography::default());
        assert_eq!(typography(cx).body_size(), px(14.));
        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Sample))
    });
    let measure = |cx: &mut TestAppContext, choice| {
        cx.update_window(window, |_, w, cx| {
            set_typography(choice, cx);
            w.render_frame(cx);
            (w.find("label").bounds().size, w.find("button").bounds().size)
        })
        .unwrap()
    };
    let regular = measure(cx, Typography::default());
    let compact = measure(cx, Typography { body: BodySize::Compact, font: UiFont::Inter });
    assert!(compact.0.width < regular.0.width);
    assert!(compact.1.width < regular.1.width);
    assert_eq!(regular.1.height, compact.1.height);
    let native = measure(cx, Typography::NATIVE);
    assert_eq!(native.1.height, regular.1.height);
    assert_eq!(Typography::NATIVE.body_size(), px(13.));
    assert_eq!(regular, measure(cx, Typography::default()));
}
