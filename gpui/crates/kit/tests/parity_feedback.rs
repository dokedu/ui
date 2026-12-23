//! Feedback controls in a real test window.
use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, TestAppContext, Window,
    WindowOptions, px, size,
};

mod support;

#[derive(Default)]
struct Harness {
    dismissed: bool,
    chosen: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = Stack::column()
            .w(px(480.))
            .gap(Space::S3)
            .child(Loader::grid().size(Size::Lg).label("Installing"))
            .child(Loader::grid().label("Running"))
            .child(Button::new("save", "Saving").disabled(true).leading(Slot::Loader));
        if !self.dismissed {
            content = content.child(
                Banner::new("trial")
                    .title("Your trial ends in three days.")
                    .action_button(Button::new("choose", "Choose a plan").on_click(cx.listener(|this, _, _, cx| {
                        this.chosen = true;
                        cx.notify();
                    })))
                    .tone(Tone::Warning)
                    .on_dismiss(cx.listener(|this, _: &(), _, cx| {
                        this.dismissed = true;
                        cx.notify();
                    })),
            );
        }
        Screen::new().child(content).child(ToastViewport::new().mode(ToastMode::Dedup))
    }
}

fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        cx.set_reduce_motion(true);
        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Harness::default()))
    })
}

#[gpui_kit::test]
fn action_and_dismiss_are_separate_small_buttons(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let action = window.find("choose").bounds();
        let close = window.find(Banner::dismiss_id("trial")).bounds();
        assert_eq!(action.size.height, px(28.));
        assert_eq!(close.size, size(px(28.), px(28.)));
        assert_eq!(close.left() - action.right(), px(4.));
        assert_eq!(close.top(), action.top());
        window.click("choose", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(h.chosen && !h.dismissed));
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(Banner::dismiss_id("trial"), cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(h.dismissed));
}

#[gpui_kit::test]
fn loaders_keep_their_size_and_accessible_name(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        for (id, label, side) in [
            ("loader-Installing", "Installing", 20.),
            ("loader-Running", "Running", 16.),
            ("loader-Saving", "Saving", 14.),
        ] {
            let loader = window.find(id);
            assert_eq!(loader.bounds().size, size(px(side), px(side)));
            assert_eq!(loader.label(), Some(label));
        }
    })
    .unwrap();
}

#[gpui_kit::test]
fn dedup_matches_title_and_tone_and_ignores_closing_toasts(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let original = toast(Toast::new("Changes saved"), cx);
        assert_eq!(original, toast(Toast::new("Changes saved").description("Updated"), cx));
        assert_ne!(original, toast(Toast::success("Changes saved"), cx));
        assert_ne!(original, toast(Toast::new("Event created"), cx));
        dismiss_all_toasts(cx);
        assert_ne!(original, toast(Toast::new("Changes saved"), cx));
    })
    .unwrap();
}
