//! Headless tests for behavior brought to parity with Dokedu on the action and navigation pages: breadcrumb
//! folding by width, breadcrumb switchers, buttons as links, disabled buttons and the resize box.

use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Context, ElementId, Entity, IntoElement, ParentElement as _, Pixels,
    Render, SharedString, TestAppContext, Window, WindowBounds, WindowOptions, point, px, size,
};

struct Harness {
    /// The room the overflow breadcrumb has.
    width: Pixels,
    clicks: usize,
    followed: usize,
    project: SharedString,
    team: SharedString,
}

fn link(id: &'static str, label: &'static str) -> BreadcrumbItem {
    BreadcrumbItem::new(id, label).on_select(|_, _| {})
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Screen::new().child(
            Stack::column()
                .p(Space::S4)
                .gap(Space::S4)
                .align(Align::Start)
                .child(
                    Stack::row().w(self.width).child(
                        Breadcrumb::new("trail")
                            .item(link("acme", "Acme"))
                            .item(link("workspace", "Workspace"))
                            .item(link("team", "Design team"))
                            .item(link("projects", "Projects"))
                            .item(link("website", "Website"))
                            .item(link("pages", "Pages"))
                            .item(BreadcrumbItem::new("settings", "Settings").current()),
                    ),
                )
                .child(
                    Stack::row().w(px(256.)).child(
                        Breadcrumb::new("long")
                            .item(link("long-root", "A workspace with a very long name"))
                            .item(BreadcrumbItem::new("long-here", "A team with an even longer name").current()),
                    ),
                )
                .child(
                    Stack::row().w(px(600.)).child(
                        Breadcrumb::new("switch")
                            .item(link("switch-acme", "Acme"))
                            .switcher(
                                BreadcrumbSwitcher::new("project", "Website")
                                    .on_select({
                                        let this = cx.entity().downgrade();
                                        move |_, cx| {
                                            _ = this.update(cx, |this, cx| {
                                                this.followed += 1;
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .options([SelectOption::new("website", "Website"), SelectOption::new("app", "App")])
                                    .value(Some(self.project.clone()))
                                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                                        this.project = value.clone();
                                        cx.notify();
                                    })),
                            )
                            .switcher(
                                BreadcrumbSwitcher::new("team-switch", "Design")
                                    .current()
                                    .options([SelectOption::new("design", "Design"), SelectOption::new("ops", "Ops")])
                                    .value(Some(self.team.clone()))
                                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                                        this.team = value.clone();
                                        cx.notify();
                                    })),
                            ),
                    ),
                )
                .child(Button::new("docs", "As a link").href("https://example.com/docs"))
                .child(Button::new("off", "Disabled").disabled(true).on_click(cx.listener(|this, _, _, cx| {
                    this.clicks += 1;
                    cx.notify();
                })))
                .child(ResizeBox::new("box").width(px(300.)).min_width(px(96.)).child(Text::new("Resizable"))),
        )
    }
}

fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(1000.), px(800.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| {
            cx.new(|_| Harness {
                width: px(900.),
                clicks: 0,
                followed: 0,
                project: "website".into(),
                team: "design".into(),
            })
        })
    })
}

fn child(parent: &str, name: &str) -> ElementId {
    ElementId::NamedChild(std::sync::Arc::new(ElementId::Name(parent.into())), name.into())
}

/// Folding measures one frame and folds in the next, so settle over a few frames.
fn settle(window: &mut Window, cx: &mut gpui_kit::App) {
    for _ in 0..4 {
        window.render_frame(cx);
    }
}

const MIDDLE: [&str; 5] = ["workspace", "team", "projects", "website", "pages"];

#[gpui_kit::test]
fn breadcrumb_shows_everything_when_it_fits(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        settle(window, cx);
        for id in ["acme", "settings"].into_iter().chain(MIDDLE) {
            assert!(window.try_find(id).is_some(), "{id} shows with room to spare");
        }
        assert!(window.try_find(child("trail", "more-trigger")).is_none(), "no menu when nothing folds");
    })
    .unwrap();
}

#[gpui_kit::test]
fn breadcrumb_folds_middle_items_from_the_left_until_it_fits(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| settle(window, cx)).unwrap();
    harness.update(cx, |h, cx| {
        h.width = px(360.);
        cx.notify();
    });
    cx.update_window(window, |_, window, cx| {
        settle(window, cx);
        assert!(window.try_find("acme").is_some(), "the root stays");
        assert!(window.try_find("settings").is_some(), "the current page stays");
        assert!(window.try_find(child("trail", "more-trigger")).is_some(), "folded items get a menu");
        assert!(window.try_find("workspace").is_none(), "folding starts on the left");
        assert!(window.try_find("pages").is_some(), "the items next to the page fold last");
        let trail = window.find("trail").bounds();
        let last = window.find("settings").bounds();
        assert!(last.right() <= trail.right() + px(0.5), "the trail fits its width");

        window.click(child("trail", "more-trigger"), cx);
        window.render_frame(cx);
        assert!(window.try_find("workspace").is_some(), "folded items show in the menu");
    })
    .unwrap();

    // Room again: everything unfolds
    harness.update(cx, |h, cx| {
        h.width = px(900.);
        cx.notify();
    });
    cx.update_window(window, |_, window, cx| {
        window.press("escape", cx);
        settle(window, cx);
        for id in MIDDLE {
            assert!(window.try_find(id).is_some(), "{id} unfolds when there's room");
        }
    })
    .unwrap();
}

#[gpui_kit::test]
fn breadcrumb_truncates_the_edges_once_nothing_can_fold(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        settle(window, cx);
        let trail = window.find("long").bounds();
        let root = window.find("long-root").bounds();
        let here = window.find("long-here").bounds();
        assert!(trail.size.width <= px(256.5), "the breadcrumb keeps its container's width");
        assert!(here.right() <= trail.right() + px(0.5), "the current page shortens instead of spilling out");
        assert!(root.size.width < px(200.), "the root shortens too");
    })
    .unwrap();
}

#[gpui_kit::test]
fn breadcrumb_switcher_opens_from_the_chevron_and_reports_the_pick(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        settle(window, cx);
        assert!(window.try_find("project").is_some(), "the label is a link");
        window.click(child("project", "trigger"), cx);
        window.render_frame(cx);
        let listbox = SharedString::from(format!("{}-listbox", child("project", "list")));
        assert!(window.try_find(listbox).is_some(), "the chevron opens the list");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("down", cx);
        window.press("enter", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.project.as_ref(), "app"));
}

#[gpui_kit::test]
fn breadcrumb_switcher_without_a_link_opens_from_the_label(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        settle(window, cx);
        window.click(child("team-switch", "trigger"), cx);
        window.render_frame(cx);
        let listbox = SharedString::from(format!("{}-listbox", child("team-switch", "list")));
        assert!(window.try_find(listbox).is_some(), "the label opens the list");
    })
    .unwrap();
}

#[gpui_kit::test]
fn button_with_href_opens_the_url(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("docs", cx);
    })
    .unwrap();
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/docs"));
}

#[gpui_kit::test]
fn disabled_button_ignores_clicks(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("off", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.clicks, 0));
}

#[gpui_kit::test]
fn resize_box_follows_a_drag_of_its_corner(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let before = window.find("box").bounds();
        assert_eq!(before.size.width, px(300.));
        let grip = window.find(child("box", "grip")).bounds().center();
        window.drag(grip, point(grip.x - px(100.), grip.y), cx);
        window.render_frame(cx);
        assert_eq!(window.find("box").bounds().size.width, px(200.), "dragging left narrows it");
        let grip = window.find(child("box", "grip")).bounds().center();
        window.drag(grip, point(grip.x - px(500.), grip.y), cx);
        window.render_frame(cx);
        assert_eq!(window.find("box").bounds().size.width, px(96.), "it stops at its minimum");
    })
    .unwrap();
}

#[gpui_kit::test]
fn breadcrumb_switcher_label_follows_its_link_by_mouse_and_keyboard(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        settle(window, cx);
        window.click("project", cx);
        window.render_frame(cx);
        let listbox = SharedString::from(format!("{}-listbox", child("project", "list")));
        assert!(window.try_find(listbox.clone()).is_none(), "clicking the label doesn't open the list");
        assert_eq!(window.find("project").focused(), Some(true), "the label takes focus");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("enter", cx);
        window.render_frame(cx);
        let listbox = SharedString::from(format!("{}-listbox", child("project", "list")));
        assert!(window.try_find(listbox).is_none(), "Enter on the label doesn't open the list");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.followed, 2, "click and Enter both follow the link"));
}

mod support;
