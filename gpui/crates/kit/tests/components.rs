//! Headless UI tests: real components in a test window, driven by clicks and keys, checked through
//! element snapshots (bounds, focus, presence). No pixels, no screenshots.

use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, Entity, IntoElement, ParentElement as _, Render, TestAppContext, Window,
    WindowBounds, WindowOptions, point, px, size,
};

#[derive(Default)]
struct Harness {
    clicks: usize,
    selected: Option<&'static str>,
    dialog_open: bool,
    open_changes: Vec<bool>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let select = |label: &'static str, cx: &mut Context<Self>| {
            let this = cx.entity().downgrade();
            move |_: &mut Window, cx: &mut gpui_kit::App| {
                _ = this.update(cx, |this, cx| {
                    this.selected = Some(label);
                    cx.notify();
                });
            }
        };
        Screen::new().child(
            Stack::column()
                .p(Space::S4)
                .gap(Space::S2)
                .align(Align::Start)
                .child(Button::new("lg", "Large").size(Size::Lg))
                .child(Button::new("md", "Medium"))
                .child(Button::new("sm", "Small").size(Size::Sm))
                .child(Button::new("count", "Count").on_click(cx.listener(|this, _, _, cx| {
                    this.clicks += 1;
                    cx.notify();
                })))
                .child(Button::new("off", "Off").disabled(true).on_click(cx.listener(|this, _, _, cx| {
                    this.clicks += 100;
                    cx.notify();
                })))
                .child(
                    Dropdown::new("menu", Button::new("menu-trigger", "Menu"))
                        .item(MenuItem::new("first", "First").on_select(select("first", cx)))
                        .item(MenuItem::new("second", "Second").on_select(select("second", cx))),
                )
                .child(Button::new("open-dialog", "Open").on_click(cx.listener(|this, _, _, cx| {
                    this.dialog_open = true;
                    cx.notify();
                })))
                .child(
                    Dialog::new("dialog", cx)
                        .open(self.dialog_open)
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.dialog_open = *open;
                            this.open_changes.push(*open);
                            cx.notify();
                        }))
                        .title("Rename")
                        .footer(Button::new("dialog-ok", "OK")),
                ),
        )
    }
}

fn open(cx: &mut TestAppContext) -> (gpui_kit::AnyWindowHandle, Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(800.), px(700.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Harness::default()))
    })
}

#[gpui_kit::test]
fn control_sizes_share_heights(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("lg").bounds().size.height, px(36.));
        assert_eq!(window.find("md").bounds().size.height, px(32.));
        assert_eq!(window.find("sm").bounds().size.height, px(28.));
    })
    .unwrap();
}

#[gpui_kit::test]
fn clicks_reach_the_handler_unless_disabled(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("count", cx);
        window.click("off", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.clicks, 1));
}

#[gpui_kit::test]
fn dropdown_opens_and_selects_with_the_keyboard(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("first").is_none(), "menu starts closed");
        window.click("menu-trigger", cx);
        window.render_frame(cx);
        assert!(window.try_find("first").is_some(), "menu opens on click");
        window.press("down", cx);
        window.press("down", cx);
        window.render_frame(cx);
        assert_eq!(window.find("second").focused(), Some(true), "Down moves focus through the items");
        window.press("enter", cx);
        window.render_frame(cx);
        assert!(window.try_find("first").is_none(), "selecting closes the menu");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.selected, Some("second")));
}

#[gpui_kit::test]
fn dialog_reports_escape_as_a_close_request(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("open-dialog", cx);
        window.render_frame(cx);
        assert!(window.try_find("dialog-ok").is_some(), "dialog is showing");
    })
    .unwrap();
    // A separate turn of the event loop, like a real key press: the dialog has taken focus by now
    cx.update_window(window, |_, window, cx| {
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(window.try_find("dialog-ok").is_none(), "dialog closed");
    })
    .unwrap();
    harness.read_with(cx, |h, _| {
        assert!(!h.dialog_open);
        assert_eq!(h.open_changes, vec![false]);
    });
}

mod support;
