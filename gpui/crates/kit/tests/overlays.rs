//! Headless tests for the overlays: popover, tooltip, hover card, context menu, alert dialog, drawer,
//! dialog close button and toasts. Real components in a test window, driven by clicks, hovers and keys.

use std::sync::Arc;
use std::time::Duration;

use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Context, ElementId, Entity, IntoElement, ParentElement as _, Render,
    TestAppContext, Window, WindowBounds, WindowOptions, point, px, size,
};

#[derive(Default)]
struct Harness {
    selected: Option<&'static str>,
    alert_open: bool,
    confirmed: usize,
    alert_changes: Vec<bool>,
    drawer_open: bool,
    flush: bool,
    role: bool,
    dialog_open: bool,
    card_changes: Vec<bool>,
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
        let card_changes = cx.listener(|this, open: &bool, _, cx| {
            this.card_changes.push(*open);
            cx.notify();
        });
        let owner = cx.entity().downgrade();
        let drawer = Drawer::new("drawer", cx)
            .open(self.drawer_open)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.drawer_open = *open;
                cx.notify();
            }))
            .title("Team settings");
        let drawer = if self.flush {
            drawer.flush().side(DrawerSide::Left).size(DrawerSize::Sm).child(Sidebar::new("drawer-nav").w_full())
        } else {
            drawer.child(Button::new("drawer-inside", "Inside"))
        };
        Screen::new()
            .child(
                Stack::column()
                    .p(Space::S4)
                    .gap(Space::S2)
                    .align(Align::Start)
                    .child(Button::new("elsewhere", "Elsewhere"))
                    .child(
                        Popover::new("pop", Button::new("pop-trigger", "Popover"))
                            .child(Button::new("pop-inside", "Inside")),
                    )
                    .child(Tooltip::new("tip", "Settings").trigger(Button::icon(
                        "tip-trigger",
                        Icon::Settings,
                        "Settings",
                    )))
                    .child(
                        HoverCard::new("card", Text::new("Design team"))
                            .on_open_change(card_changes)
                            .child(Text::new("12 members")),
                    )
                    .child(
                        ContextMenu::new(
                            "ctx",
                            Surface::layer(Layer::L1).dashed().p(Space::S4).child(Text::new("Area")),
                        )
                        .label("File")
                        .item(MenuItem::new("ctx-rename", "Rename").on_select(select("rename", cx)))
                        .item(MenuItem::new("ctx-copy", "Copy link").shortcut("⌘L").on_select(select("copy", cx)))
                        .separator()
                        .item(MenuItem::new("ctx-delete", "Delete").tone(Tone::Danger)),
                    )
                    .child(Button::new("open-alert", "Delete").on_click(cx.listener(|this, _, _, cx| {
                        this.alert_open = true;
                        cx.notify();
                    })))
                    .child(
                        AlertDialog::new("alert", cx)
                            .open(self.alert_open)
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.alert_open = *open;
                                this.alert_changes.push(*open);
                                cx.notify();
                            }))
                            .on_confirm(cx.listener(|this, _, _, cx| {
                                this.confirmed += 1;
                                cx.notify();
                            }))
                            .title("Delete workspace?")
                            .action("Delete")
                            .tone(Tone::Danger),
                    )
                    .child(Button::new("open-drawer", "Drawer").on_click(cx.listener(|this, _, _, cx| {
                        this.drawer_open = true;
                        cx.notify();
                    })))
                    .child(drawer)
                    .child(Button::new("open-dialog", "Dialog").on_click(cx.listener(|this, _, _, cx| {
                        this.dialog_open = true;
                        cx.notify();
                    })))
                    .child(
                        Dialog::new("dialog", cx)
                            .open(self.dialog_open)
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.dialog_open = *open;
                                cx.notify();
                            }))
                            .title("Rename"),
                    )
                    .child(
                        Dropdown::new("columns", Button::new("columns-trigger", "Columns"))
                            .item(MenuItem::new("name", "Name").checked(true).disabled(true))
                            .item(MenuItem::new("role", "Role").checked(self.role).keep_open().on_select(
                                move |_, cx| {
                                    _ = owner.update(cx, |this, cx| {
                                        this.role = !this.role;
                                        cx.notify();
                                    });
                                },
                            )),
                    )
                    .child(
                        TooltipGroup::new("format")
                            .toolbar()
                            .item(Button::new("bold", "Bold"), "Bold")
                            .item(Button::new("italic", "Italic"), "Italic"),
                    )
                    .child(Button::new("show-toast", "Toast").on_click(|_, _, cx| {
                        toast(Toast::success("Changes saved"), cx);
                    })),
            )
            .child(ToastViewport::new())
    }
}

fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(1000.), px(900.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Harness::default()))
    })
}

/// The id kit components give a named part of themselves, like a tooltip's panel.
fn part(id: &'static str, name: &'static str) -> ElementId {
    ElementId::NamedChild(Arc::new(id.into()), name.into())
}

/// Lets timers up to `ms` from now fire.
fn wait(cx: &mut TestAppContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
}

#[gpui_kit::test]
fn popover_opens_on_click_and_closes_on_escape_or_outside_click(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("pop-inside").is_none(), "starts closed");
        window.click("pop-trigger", cx);
        window.render_frame(cx);
        assert!(window.try_find("pop-inside").is_some(), "opens on click");
        let trigger = window.find("pop-trigger").bounds();
        let panel = window.find(part("pop", "panel")).bounds();
        assert_eq!(panel.origin.y, trigger.bottom() + px(6.), "opens 6px below the trigger");
        assert_eq!(panel.origin.x, trigger.origin.x, "lined up with the trigger's start");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(window.try_find("pop-inside").is_none(), "Escape closes it");
        assert_eq!(window.find("pop-trigger").focused(), Some(true), "focus returns to the trigger");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.click("pop-trigger", cx);
        window.render_frame(cx);
        assert!(window.try_find("pop-inside").is_some());
        window.click("elsewhere", cx);
        window.render_frame(cx);
        assert!(window.try_find("pop-inside").is_none(), "an outside click closes it");
    })
    .unwrap();
}

#[gpui_kit::test]
fn tooltip_shows_after_its_delay_and_hides_on_leave(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    let tooltip = part("tip", "tooltip");
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.hover("tip-trigger", cx);
        window.render_frame(cx);
        assert!(window.try_find(tooltip.clone()).is_none(), "waits for the delay");
    })
    .unwrap();
    wait(cx, 150);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(tooltip.clone()).is_none(), "still waiting halfway through");
    })
    .unwrap();
    wait(cx, 200);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let tip = window.find(tooltip.clone()).bounds();
        let trigger = window.find("tip-trigger").bounds();
        assert!(tip.bottom() <= trigger.origin.y, "shows above the trigger");
        window.hover("elsewhere", cx);
        window.render_frame(cx);
    })
    .unwrap();
    // Past the 80ms pop-out
    wait(cx, 100);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(tooltip.clone()).is_none(), "hides when the pointer leaves");
    })
    .unwrap();
}

#[gpui_kit::test]
fn hover_card_opens_after_its_delay_and_stays_while_hovered(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let card = part("card", "card");
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.hover(part("card", "trigger"), cx);
    })
    .unwrap();
    wait(cx, 550);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(card.clone()).is_some(), "opens after the open delay");
        window.hover(card.clone(), cx);
    })
    .unwrap();
    wait(cx, 300);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(card.clone()).is_some(), "stays open while the pointer is over it");
        window.hover("elsewhere", cx);
    })
    .unwrap();
    // The 200ms close delay, then the 80ms pop-out
    wait(cx, 250);
    cx.update_window(window, |_, window, cx| window.render_frame(cx)).unwrap();
    wait(cx, 100);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(card.clone()).is_none(), "closes after the close delay");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.card_changes, vec![true, false]));
}

#[gpui_kit::test]
fn context_menu_opens_on_right_click_and_selects_with_the_keyboard(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("ctx", cx);
        window.render_frame(cx);
        assert!(window.try_find("ctx-rename").is_none(), "a left click doesn't open it");
        window.right_click("ctx", cx);
        window.render_frame(cx);
        assert!(window.try_find("ctx-rename").is_some(), "a right click opens it");
        let area = window.find("ctx").bounds();
        let menu = window.find(part("ctx", "menu")).bounds();
        assert!(area.contains(&menu.origin), "it opens at the pointer");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("down", cx);
        window.press("down", cx);
        window.render_frame(cx);
        assert_eq!(window.find("ctx-copy").focused(), Some(true), "Down moves through the items");
        window.press("enter", cx);
        window.render_frame(cx);
        assert!(window.try_find("ctx-rename").is_none(), "selecting closes it");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.selected, Some("copy")));

    cx.update_window(window, |_, window, cx| {
        window.right_click("ctx", cx);
        window.render_frame(cx);
        assert!(window.try_find("ctx-rename").is_some());
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(window.try_find("ctx-rename").is_none(), "Escape closes it");
    })
    .unwrap();
}

#[gpui_kit::test]
fn alert_dialog_focuses_cancel_and_reports_confirm_and_cancel(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("open-alert", cx);
        window.render_frame(cx);
        assert!(window.try_find("alert-action").is_some(), "it opens");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("alert-cancel").focused(), Some(true), "cancel takes the focus");
        window.click("alert-action", cx);
        window.render_frame(cx);
        assert!(window.try_find("alert-action").is_none(), "confirming closes it");
    })
    .unwrap();
    harness.read_with(cx, |h, _| {
        assert_eq!(h.confirmed, 1);
        assert_eq!(h.alert_changes, vec![false]);
    });

    cx.update_window(window, |_, window, cx| {
        window.click("open-alert", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.click("alert-cancel", cx);
        window.render_frame(cx);
        assert!(window.try_find("alert-cancel").is_none(), "cancel closes it");
    })
    .unwrap();
    harness.read_with(cx, |h, _| {
        assert_eq!(h.confirmed, 1, "cancel doesn't confirm");
        assert_eq!(h.alert_changes, vec![false, false]);
    });

    cx.update_window(window, |_, window, cx| {
        window.click("open-alert", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(window.try_find("alert-cancel").is_none(), "Escape closes it");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.confirmed, 1, "Escape doesn't confirm"));
}

#[gpui_kit::test]
fn drawer_sits_at_the_right_edge_and_closes_on_escape(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("open-drawer", cx);
        window.render_frame(cx);
        assert!(window.try_find("drawer-inside").is_some(), "it opens");
    })
    .unwrap();
    // Past the slide-in
    wait(cx, 300);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(part("drawer", "close")).focused(), Some(true));
        let body = window.find(part("drawer", "body")).bounds();
        assert_eq!(body.right(), px(1000. - 12.), "inset 12px from the right edge");
        assert_eq!(body.size.width, px(448.), "medium by default");
        window.press("escape", cx);
        window.render_frame(cx);
    })
    .unwrap();
    // Past the 150ms slide-out
    wait(cx, 200);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("drawer-inside").is_none(), "Escape closes it");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(!h.drawer_open));
}

#[gpui_kit::test]
fn flush_drawer_gives_the_sidebar_the_whole_body(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    harness.update(cx, |h, cx| {
        h.flush = true;
        h.drawer_open = true;
        cx.notify();
    });
    cx.update_window(window, |_, window, cx| window.render_frame(cx)).unwrap();
    wait(cx, 300);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let body = window.find(part("drawer", "body")).bounds();
        assert_eq!(body.origin.x, px(12.));
        assert_eq!(body.size.width, px(384.));
        assert_eq!(window.find("drawer-nav").bounds(), body);
    })
    .unwrap();
}

#[gpui_kit::test]
fn checkbox_items_toggle_without_dismissing_the_menu(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("columns-trigger", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("down", cx);
        window.render_frame(cx);
        assert_eq!(window.find("role").focused(), Some(true));
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| window.press("enter", cx)).unwrap();
    harness.read_with(cx, |h, _| assert!(h.role));
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("role", cx);
        window.render_frame(cx);
        assert!(window.try_find("role").is_some());
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(!h.role));
}

#[gpui_kit::test]
fn toolbar_tooltips_skip_the_delay_on_quick_reentry(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    let tip = ElementId::NamedChild(Arc::new(part("format", "panel")), "tooltip".into());
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.hover("bold", cx);
        window.render_frame(cx);
        assert!(window.try_find(tip.clone()).is_none());
    })
    .unwrap();
    wait(cx, 350);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(tip.clone()).is_some());
        window.hover("elsewhere", cx);
        window.render_frame(cx);
    })
    .unwrap();
    wait(cx, 120);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(tip.clone()).is_none());
        window.hover("italic", cx);
        window.render_frame(cx);
        window.render_frame(cx);
        let target = window.find("italic").bounds();
        assert!((window.find(tip).bounds().center().x - target.center().x).abs() < px(1.));
    })
    .unwrap();
}

#[gpui_kit::test]
fn dialog_close_button_requests_close(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("open-dialog", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(part("dialog", "close")).focused(), Some(true));
        window.click(part("dialog", "close"), cx);
        window.render_frame(cx);
        assert!(window.try_find(part("dialog", "close")).is_none(), "the close button closes it");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(!h.dialog_open));
}

#[gpui_kit::test]
fn toasts_appear_dismiss_and_time_out(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    let close = |id: u64| ElementId::NamedChild(Arc::new(ElementId::Integer(id)), "close".into());
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("show-toast", cx);
        window.render_frame(cx);
        assert!(window.try_find("toast-1").is_some(), "toast() shows a toast");
    })
    .unwrap();
    wait(cx, 500);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(close(1), cx);
    })
    .unwrap();
    wait(cx, 300);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("toast-1").is_none(), "the close button dismisses it");
        window.click("show-toast", cx);
        window.click("show-toast", cx);
        window.render_frame(cx);
        assert!(window.try_find("toast-2").is_some() && window.try_find("toast-3").is_some(), "toasts stack");
    })
    .unwrap();
    wait(cx, 4000);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("toast-3").is_some(), "still there before its 5 seconds are up");
    })
    .unwrap();
    wait(cx, 1700);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(
            window.try_find("toast-2").is_none() && window.try_find("toast-3").is_none(),
            "they close on their own"
        );
    })
    .unwrap();
}

mod support;
