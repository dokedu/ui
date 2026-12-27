//! Integration tests for the application layout, measured settings controls and split panels.
mod support;
use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Context, ElementId, Entity, IntoElement, ParentElement as _, Pixels,
    Render, TestAppContext, Window, WindowBounds, WindowOptions, point, px, size,
};

enum Harness {
    App,
    Panels(Pixels),
    Preferences,
}
impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = Screen::new();
        match self {
            Self::App => screen.child(
                AppShell::new(
                    "shell",
                    Sidebar::new("nav").group(SidebarGroup::new("links").link(SidebarLink::new("inbox", "Inbox"))),
                    ContentShell::new("page")
                        .title("Inbox")
                        .toolbar(Button::new("toolbar", "Filter"))
                        .footer(Button::new("footer", "Save"))
                        .child(Stack::column().id("body-content").h(px(1200.)))
                        .aside(Stack::column().id("details").h(px(1200.))),
                )
                .resizable(true),
            ),
            Self::Panels(height) => screen.child(
                Stack::column().size_full().justify(Justify::End).child(
                    Stack::column().relative().h(*height).child(
                        ResizeHandle::new(
                            "edge",
                            *height,
                            px(64.),
                            px(320.),
                            cx.listener(|this, size, _, cx| {
                                *this = Self::Panels(*size);
                                cx.notify();
                            }),
                        )
                        .edge(ResizeEdge::Top),
                    ),
                ),
            ),
            Self::Preferences => screen.child(
                Settings::new()
                    .child(
                        SettingsGroup::new().w(px(576.)).child(
                            SettingsRow::new("Wide")
                                .responsive("wide")
                                .child(Stack::row().w_full().h(px(32.)).id("wide-control")),
                        ),
                    )
                    .child(
                        SettingsGroup::new().w(px(320.)).child(
                            SettingsRow::new("Narrow")
                                .responsive("narrow")
                                .child(Stack::row().w_full().h(px(32.)).id("narrow-control")),
                        ),
                    ),
            ),
        }
    }
}
fn open(cx: &mut TestAppContext, harness: Harness) -> (AnyWindowHandle, Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(1040.), px(720.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, move |_, cx| cx.new(|_| harness))
    })
}
fn toggle() -> ElementId {
    ElementId::NamedChild(ElementId::Name("shell".into()).into(), "toggle".into())
}

#[gpui_kit::test]
fn collapse_restores_the_resized_sidebar_and_reflows_the_aside(cx: &mut TestAppContext) {
    let (window, _) = open(cx, Harness::App);
    cx.update_window(window, |_, w, cx| {
        w.render_frame(cx);
        w.render_frame(cx);
        assert_eq!(w.find("nav").bounds().size.width, px(256.));
        assert!(w.try_find("details").is_some());
        let grip = w.find("shell-resize").bounds().center();
        w.drag(grip, point(grip.x + px(300.), grip.y), cx);
        w.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find("nav").bounds().size.width, px(480.));
        assert!(w.try_find("details").is_none());
        w.click(toggle(), cx);
        w.render_frame(cx);
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(200));
    cx.update_window(window, |_, w, cx| {
        w.render_frame(cx);
        w.render_frame(cx);
        assert!(w.try_find("inbox").is_none());
        assert!(w.try_find("details").is_some());
        assert!(w.find("toolbar").bounds().origin.y < w.find("body-content").bounds().origin.y);
        assert!(w.find("footer").bounds().origin.y < px(720.));
        w.click(toggle(), cx);
        w.render_frame(cx);
    })
    .unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(200));
    cx.update_window(window, |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find("nav").bounds().size.width, px(480.));
    })
    .unwrap();
}
#[gpui_kit::test]
fn top_edge_reverses_vertical_motion_and_ignores_horizontal_keys(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, Harness::Panels(px(160.)));
    cx.update_window(window, |_, w, cx| {
        w.render_frame(cx);
        w.click("edge", cx);
        w.render_frame(cx);
    })
    .unwrap();
    for (key, expected) in
        [("up", 176.), ("shift-down", 112.), ("right", 112.), ("end", 320.), ("up", 320.), ("home", 64.)]
    {
        cx.update_window(window, |_, w, cx| {
            w.press(key, cx);
            w.render_frame(cx);
        })
        .unwrap();
        harness.read_with(cx, |h, _| assert!(matches!(h,Harness::Panels(height) if *height==px(expected)), "{key}"));
    }
}
#[gpui_kit::test]
fn responsive_controls_follow_card_width_in_the_same_window(cx: &mut TestAppContext) {
    let (window, _) = open(cx, Harness::Preferences);
    cx.update_window(window, |_, w, cx| {
        w.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find("wide-control").bounds().size.width, px(256.));
        assert_eq!(w.find("narrow-control").bounds().size.width, px(288.));
    })
    .unwrap();
}

#[gpui_kit::test]
fn sidebar_reverses_without_jumping(cx: &mut TestAppContext) {
    for step in [8, 16] {
        let (window, _) = open(cx, Harness::App);
        let start = cx
            .update_window(window, |_, w, cx| {
                w.render_frame(cx);
                let x = w.find("toolbar").bounds().origin.x;
                w.click(toggle(), cx);
                w.render_frame(cx);
                assert_eq!(x, w.find("toolbar").bounds().origin.x);
                x
            })
            .unwrap();
        cx.executor().advance_clock(std::time::Duration::from_millis(step));
        cx.update_window(window, |_, w, cx| {
            w.render_frame(cx);
            let mid = w.find("toolbar").bounds().origin.x;
            assert!(mid < start && mid > px(14.));
            w.click(toggle(), cx);
            w.render_frame(cx);
            assert_eq!(mid, w.find("toolbar").bounds().origin.x);
        })
        .unwrap();
        cx.executor().advance_clock(std::time::Duration::from_millis(180));
        cx.update_window(window, |_, w, cx| {
            w.render_frame(cx);
            assert_eq!(start, w.find("toolbar").bounds().origin.x);
        })
        .unwrap();
    }
}
