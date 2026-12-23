//! Headless tests for the navigation and action components: tabs, pill, segmented, pagination, sidebar,
//! breadcrumb, button group and hover. Clicks and keys drive real components in a test window.

use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, ElementId, Entity, IntoElement, ParentElement as _, Render, SharedString,
    TestAppContext, Window, WindowBounds, WindowOptions, point, px, size,
};

#[derive(Default)]
struct Harness {
    tab: usize,
    pill_tab: usize,
    plain_tab: usize,
    segment: usize,
    page: usize,
    link: SharedString,
    group_clicks: Vec<&'static str>,
    crumbs: Vec<&'static str>,
    hovered_row: usize,
    changes: usize,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let group_click = |name: &'static str, cx: &mut Context<Self>| {
            let this = cx.entity().downgrade();
            move |_: &gpui_kit::ClickEvent, _: &mut Window, cx: &mut gpui_kit::App| {
                _ = this.update(cx, |this, cx| {
                    this.group_clicks.push(name);
                    cx.notify();
                });
            }
        };
        let crumb = |name: &'static str, cx: &mut Context<Self>| {
            let this = cx.entity().downgrade();
            move |_: &mut Window, cx: &mut gpui_kit::App| {
                _ = this.update(cx, |this, cx| {
                    this.crumbs.push(name);
                    cx.notify();
                });
            }
        };
        Screen::new().child(
            Stack::row()
                .align(Align::Start)
                .child(
                    Sidebar::new("sidebar")
                        .h(px(400.))
                        .group(
                            SidebarGroup::new("main")
                                .link(SidebarLink::new("home", "Home").leading(Icon::Inbox))
                                .link(SidebarLink::new("members", "Members").count(3)),
                        )
                        .group(
                            SidebarGroup::new("teams")
                                .label("Teams")
                                .collapsible()
                                .link(SidebarLink::new("design", "Design")),
                        )
                        .footer_link(SidebarLink::new("settings", "Settings"))
                        .selected(self.link.clone())
                        .on_select(cx.listener(|this, key: &SharedString, _, cx| {
                            this.link = key.clone();
                            cx.notify();
                        })),
                )
                .child(
                    Stack::column()
                        .p(Space::S4)
                        .gap(Space::S2)
                        .align(Align::Start)
                        .child(
                            Tabs::new("tabs")
                                .tab(TabItem::new("Members"))
                                .tab(TabItem::new("Invites"))
                                .tab(TabItem::new("Billing").disabled(true))
                                .tab(TabItem::new("Settings"))
                                .selected(self.tab)
                                .on_change(cx.listener(|this, ix: &usize, _, cx| {
                                    this.tab = *ix;
                                    this.changes += 1;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Tabs::new("plain-tabs")
                                .variant(TabsVariant::Plain)
                                .animated(false)
                                .tab(TabItem::new("One").leading(Icon::Users))
                                .tab(TabItem::new("Two").trailing("3"))
                                .selected(self.plain_tab)
                                .on_change(cx.listener(|this, ix: &usize, _, cx| {
                                    this.plain_tab = *ix;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Tabs::new("pill-tabs")
                                .variant(TabsVariant::Pill)
                                .tab(TabItem::new("One"))
                                .tab(TabItem::new("Two"))
                                .selected(self.pill_tab)
                                .on_change(cx.listener(|this, ix: &usize, _, cx| {
                                    this.pill_tab = *ix;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Segmented::new("segmented")
                                .item(SegmentedItem::label("Day"))
                                .item(SegmentedItem::label("Week"))
                                .item(SegmentedItem::label("Year").disabled(true))
                                .selected(self.segment)
                                .on_change(cx.listener(|this, ix: &usize, _, cx| {
                                    this.segment = *ix;
                                    this.changes += 1;
                                    cx.notify();
                                })),
                        )
                        .child(Pagination::new("pages").total(240).page(self.page.max(1)).on_change(cx.listener(
                            |this, page: &usize, _, cx| {
                                this.page = *page;
                                cx.notify();
                            },
                        )))
                        .child(
                            ButtonGroup::new("group")
                                .button(Button::new("left", "Left").on_click(group_click("left", cx)))
                                .button(Button::new("center", "Center").on_click(group_click("center", cx)))
                                .button(Button::new("right", "Right").on_click(group_click("right", cx))),
                        )
                        .child(
                            Breadcrumb::new("crumbs")
                                .max_visible(2)
                                .item(BreadcrumbItem::new("root", "Root").on_select(crumb("root", cx)))
                                .item(BreadcrumbItem::new("middle", "Middle").on_select(crumb("middle", cx)))
                                .item(BreadcrumbItem::new("deep", "Deep").on_select(crumb("deep", cx)))
                                .item(BreadcrumbItem::new("here", "Here").current()),
                        )
                        .child(
                            Hover::new("row")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.hovered_row += 1;
                                    cx.notify();
                                }))
                                .child(Text::new("A row")),
                        ),
                ),
        )
    }
}

fn open(cx: &mut TestAppContext) -> (gpui_kit::AnyWindowHandle, Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(1000.), px(700.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Harness { page: 1, ..Default::default() }))
    })
}

fn child(parent: &str, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(std::sync::Arc::new(ElementId::Name(parent.into())), name.into())
}

#[gpui_kit::test]
fn tabs_select_on_click_and_with_arrow_keys(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(child("tabs", "tab-1"), cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.tab, 1, "click selects"));

    cx.update_window(window, |_, window, cx| {
        window.press("right", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.tab, 3, "Right skips the disabled tab"));

    cx.update_window(window, |_, window, cx| {
        window.press("right", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.tab, 0, "Right wraps around"));

    cx.update_window(window, |_, window, cx| {
        window.press("end", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.tab, 3, "End jumps to the last tab"));

    cx.update_window(window, |_, window, cx| {
        window.click(child("tabs", "tab-2"), cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.tab, 3, "disabled tabs ignore clicks"));
}

#[gpui_kit::test]
fn plain_tabs_select_without_a_baseline_or_animation(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let first = child("plain-tabs", "tab-0");
        assert_eq!(window.find(first).bounds().size.height, px(32.));
        window.click(child("plain-tabs", "tab-1"), cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.plain_tab, 1));
    cx.update_window(window, |_, window, cx| {
        window.press("left", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.plain_tab, 0));
}

#[gpui_kit::test]
fn pill_tabs_select_with_arrow_keys(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(child("pill-tabs", "item-0"), cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("right", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.pill_tab, 1));
}

#[gpui_kit::test]
fn segmented_selects_on_click_and_arrows_only_move_focus(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(child("segmented", "item-1"), cx);
        window.render_frame(cx);
        window.click(child("segmented", "item-2"), cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.segment, 1, "click selects; the disabled option doesn't"));

    cx.update_window(window, |_, window, cx| {
        window.click(child("segmented", "item-1"), cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.changes, 1, "clicking the selected option reports nothing"));

    cx.update_window(window, |_, window, cx| {
        window.press("left", cx);
        window.render_frame(cx);
        assert_eq!(window.find(child("segmented", "item-0")).focused(), Some(true), "Left moves focus");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.segment, 1, "moving focus doesn't select"));

    cx.update_window(window, |_, window, cx| {
        window.press("enter", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.segment, 0, "Enter selects the focused option"));
}

#[gpui_kit::test]
fn pagination_moves_with_next_previous_and_page_numbers(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(child("pages", "page-24")).is_some(), "the last page shows");
        window.click(child("pages", "previous"), cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.page, 1, "previous does nothing on page 1"));

    cx.update_window(window, |_, window, cx| {
        window.click(child("pages", "next"), cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.page, 2));

    cx.update_window(window, |_, window, cx| {
        window.click(child("pages", "page-24"), cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.page, 24));

    cx.update_window(window, |_, window, cx| {
        window.click(child("pages", "next"), cx);
        window.render_frame(cx);
        window.click(child("pages", "previous"), cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.page, 23, "next stops at the last page; previous goes back"));
}

#[gpui_kit::test]
fn sidebar_reports_the_clicked_link_and_collapses_groups(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("members", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.link.as_ref(), "members"));

    cx.update_window(window, |_, window, cx| {
        window.click("settings", cx);
        window.render_frame(cx);
        assert!(window.try_find("design").is_some(), "collapsible groups start open");
        window.click("teams-toggle", cx);
        window.render_frame(cx);
        assert!(window.try_find("design").is_none(), "the label collapses the group");
        assert_eq!(window.find("sidebar").bounds().size.width, px(256.), "16rem wide");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.link.as_ref(), "settings", "footer links report too"));
}

#[gpui_kit::test]
fn button_group_buttons_click_and_touch(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("center", cx);
        window.click("right", cx);
        let left = window.find("left").bounds();
        let center = window.find("center").bounds();
        assert_eq!(
            center.origin.x - (left.origin.x + left.size.width),
            px(-1.),
            "buttons overlap at their shared divider"
        );
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.group_clicks, vec!["center", "right"]));
}

#[gpui_kit::test]
fn breadcrumb_folds_middle_items_and_links_report(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("root").is_some(), "the root stays");
        assert!(window.try_find("here").is_some(), "the current page stays");
        assert!(window.try_find("middle").is_none(), "middle items fold");
        assert!(window.try_find("deep").is_none(), "middle items fold");
        window.click("root", cx);
        window.render_frame(cx);
        window.click(child("crumbs", "more-trigger"), cx);
        window.render_frame(cx);
        assert!(window.try_find("middle").is_some(), "folded items show in the menu");
        window.click("deep", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.crumbs, vec!["root", "deep"]));
}

#[gpui_kit::test]
fn hover_reports_clicks(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("row", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.hovered_row, 1));
}

mod support;
