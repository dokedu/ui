//! Headless tests for the overlay behavior that matches Dokedu (reka-ui): menu keyboard navigation and
//! typeahead, the highlight following the pointer, flipping to the other side, nested modals, a popover's
//! initial focus, one tooltip for many targets, and toast keyboard and swipe handling.

use std::sync::Arc;
use std::time::Duration;

use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Context, ElementId, Entity, Focusable as _, IntoElement,
    ParentElement as _, Render, TestAppContext, Window, WindowBounds, WindowOptions, point, px, size,
};

struct Harness {
    dialog_open: bool,
    alert_open: bool,
    email: Entity<InputState>,
    selected: Vec<&'static str>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let select = |label: &'static str, cx: &mut Context<Self>| {
            let this = cx.entity().downgrade();
            move |_: &mut Window, cx: &mut gpui_kit::App| {
                _ = this.update(cx, |this, cx| {
                    this.selected.push(label);
                    cx.notify();
                });
            }
        };
        Screen::new()
            .child(
                Stack::column()
                    .size_full()
                    .p(Space::S4)
                    .gap(Space::S2)
                    .align(Align::Start)
                    // At the very top: no room above for a tooltip
                    .child(Tooltip::new("top-tip", "Above, if it fits").trigger(Button::new("top-tip-trigger", "Top")))
                    .child(
                        Stack::row()
                            .gap(Space::S2)
                            .child(
                                Dropdown::new("menu", Button::new("menu-trigger", "A wide menu trigger button here"))
                                    .label("Workspace")
                                    .item(MenuItem::new("rename", "Rename").on_select(select("rename", cx)))
                                    .item(MenuItem::new("invite", "Invite people").on_select(select("invite", cx)))
                                    .item(MenuItem::new("archive", "Archive").disabled(true))
                                    .separator()
                                    .item(MenuItem::new("remove", "Remove").on_select(select("remove", cx))),
                            )
                            .child(
                                Popover::new("pop", Button::new("pop-trigger", "Invite"))
                                    .initial_focus(self.email.focus_handle(cx))
                                    .child(Button::new("pop-other", "Other"))
                                    .child(Input::new(&self.email)),
                            ),
                    )
                    .child(
                        TooltipGroup::new("group")
                            .delay(Duration::ZERO)
                            .item(Button::new("group-a", "Workspace"), "Workspace")
                            .item(Button::new("group-b", "Team"), "Team"),
                    )
                    .child(Button::new("open-dialog", "Members").on_click(cx.listener(|this, _, _, cx| {
                        this.dialog_open = true;
                        cx.notify();
                    })))
                    .child(Button::new("show-toast", "Toast").on_click(|_, _, cx| {
                        toast(Toast::new("Event created"), cx);
                    }))
                    .child(Stack::column().flex_1())
                    // At the very bottom: no room below for the menu
                    .child(
                        Dropdown::new("low-menu", Button::new("low-trigger", "Low"))
                            .item(MenuItem::new("low-a", "First"))
                            .item(MenuItem::new("low-b", "Second")),
                    ),
            )
            .child(
                Dialog::new("dialog", cx)
                    .open(self.dialog_open)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.dialog_open = *open;
                        cx.notify();
                    }))
                    .title("Members")
                    .footer(Button::new("remove-ada", "Remove Ada").on_click(cx.listener(|this, _, _, cx| {
                        this.alert_open = true;
                        cx.notify();
                    }))),
            )
            .child(
                AlertDialog::new("alert", cx)
                    .open(self.alert_open)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.alert_open = *open;
                        cx.notify();
                    }))
                    .title("Remove Ada?")
                    .action("Remove"),
            )
            .child(ToastViewport::new())
    }
}

fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(900.), px(600.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| Harness {
                dialog_open: false,
                alert_open: false,
                email: cx.new(|cx| InputState::new(window, cx)),
                selected: Vec::new(),
            })
        })
    })
}

fn part(id: &'static str, name: &'static str) -> ElementId {
    ElementId::NamedChild(Arc::new(id.into()), name.into())
}

/// Lets timers and animations up to `ms` from now run.
fn wait(cx: &mut TestAppContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
}

/// Renders a few frames, so surfaces that measure themselves settle.
fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..3 {
        cx.update_window(window, |_, window, cx| window.render_frame(cx)).unwrap();
        wait(cx, 50);
    }
}

#[gpui_kit::test]
fn menu_keys_stop_at_the_ends_skip_disabled_items_and_typeahead_jumps(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("menu-trigger", cx);
        window.render_frame(cx);
    })
    .unwrap();
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        window.press("up", cx);
        assert_eq!(window.find("remove").focused(), Some(true), "Up from the menu goes to the last item");
        window.press("down", cx);
        assert_eq!(window.find("remove").focused(), Some(true), "Down stops at the last item");
        window.press("home", cx);
        assert_eq!(window.find("rename").focused(), Some(true), "Home goes to the first item");
        window.press("up", cx);
        assert_eq!(window.find("rename").focused(), Some(true), "Up stops at the first item");
        window.press("down", cx);
        window.press("down", cx);
        assert_eq!(window.find("remove").focused(), Some(true), "Down skips the disabled item");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("i", cx);
        assert_eq!(window.find("invite").focused(), Some(true), "typing a letter jumps to the item");
        window.press("r", cx);
        // "ir" matches nothing: focus stays
        assert_eq!(window.find("invite").focused(), Some(true));
    })
    .unwrap();
    // After a second the search starts over
    wait(cx, 1100);
    cx.update_window(window, |_, window, cx| {
        window.press("r", cx);
        assert_eq!(window.find("remove").focused(), Some(true), "a new search moves on from the current item");
        window.press("r", cx);
        assert_eq!(window.find("rename").focused(), Some(true), "repeating the letter cycles");
        window.press("enter", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.selected, vec!["rename"]));
}

#[gpui_kit::test]
fn the_highlight_follows_the_pointer(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("menu-trigger", cx);
        window.render_frame(cx);
    })
    .unwrap();
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        window.press("down", cx);
        assert_eq!(window.find("rename").focused(), Some(true));
        window.hover("invite", cx);
        window.render_frame(cx);
        assert_eq!(window.find("invite").focused(), Some(true), "hovering an item highlights it");
        assert_eq!(window.find("rename").focused(), Some(false), "and only it");
        window.hover("archive", cx);
        window.render_frame(cx);
        assert_eq!(window.find("invite").focused(), Some(false), "a disabled item takes no highlight");
        window.press("down", cx);
        assert_eq!(window.find("rename").focused(), Some(true), "the keyboard starts again from the menu");
    })
    .unwrap();
}

#[gpui_kit::test]
fn dropdown_opens_below_at_least_trigger_wide_and_flips_above_without_room(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("menu-trigger", cx);
    })
    .unwrap();
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        let trigger = window.find("menu-trigger").bounds();
        let menu = window.find(part("menu", "menu")).bounds();
        assert_eq!(menu.origin.y, trigger.bottom() + px(6.), "6px below the trigger");
        assert!(menu.size.width >= trigger.size.width, "at least as wide as the trigger");
        window.press("escape", cx);
        window.click("low-trigger", cx);
    })
    .unwrap();
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        let trigger = window.find("low-trigger").bounds();
        let menu = window.find(part("low-menu", "menu")).bounds();
        assert_eq!(menu.bottom(), trigger.top() - px(6.), "no room below: it opens above");
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_tooltip_without_room_above_shows_below(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.hover("top-tip-trigger", cx);
    })
    .unwrap();
    wait(cx, 350);
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        let trigger = window.find("top-tip-trigger").bounds();
        let tip = window.find(part("top-tip", "tooltip")).bounds();
        assert_eq!(tip.origin.y, trigger.bottom() + px(4.), "flipped below the trigger, 4px away");
    })
    .unwrap();
}

#[gpui_kit::test]
fn one_tooltip_follows_the_pointer_across_its_targets(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    let tooltip = part("group", "panel");
    let panel = ElementId::NamedChild(Arc::new(tooltip), "tooltip".into());
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.hover("group-a", cx);
        window.render_frame(cx);
    })
    .unwrap();
    settle(window, cx);
    let first = cx
        .update_window(window, |_, window, _| {
            let target = window.find("group-a").bounds();
            let tip = window.find(panel.clone()).bounds();
            assert!(tip.bottom() <= target.top(), "above the hovered target");
            assert!((tip.center().x - target.center().x).abs() < px(1.), "centered on it");
            tip
        })
        .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.hover("group-b", cx);
        window.render_frame(cx);
        window.render_frame(cx);
        let target = window.find("group-b").bounds();
        let tip = window.find(panel.clone()).bounds();
        assert!(tip.center().x > first.center().x, "it moves to the next target right away");
        assert!((tip.center().x - target.center().x).abs() < px(1.), "centered on the new target");
        window.hover("show-toast", cx);
        window.render_frame(cx);
    })
    .unwrap();
    wait(cx, 100);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(panel.clone()).is_none(), "leaving the targets hides it");
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_popover_focuses_its_initial_focus_and_hands_focus_back(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("pop-trigger", cx);
        window.render_frame(cx);
    })
    .unwrap();
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        let email = harness.read(cx).email.focus_handle(cx);
        assert!(email.is_focused(window), "the initial focus takes focus");
        window.press("escape", cx);
        window.render_frame(cx);
        assert_eq!(window.find("pop-trigger").focused(), Some(true), "Escape hands it back to the trigger");
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_nested_alert_keeps_the_focus_and_hands_it_back_to_the_dialog(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("open-dialog", cx);
        window.render_frame(cx);
    })
    .unwrap();
    settle(window, cx);
    let panel_top = cx.update_window(window, |_, window, _| window.find("remove-ada").bounds().top()).unwrap();
    cx.update_window(window, |_, window, cx| {
        window.click("remove-ada", cx);
        window.render_frame(cx);
    })
    .unwrap();
    settle(window, cx);
    wait(cx, 200);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.render_frame(cx);
        assert_eq!(window.find("alert-cancel").focused(), Some(true), "the alert on top keeps the focus");
        let stepped = window.find("remove-ada").bounds().top();
        assert_eq!(stepped, panel_top - px(8.), "the dialog below steps back 8px");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("escape", cx);
        window.render_frame(cx);
    })
    .unwrap();
    settle(window, cx);
    wait(cx, 200);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("alert-cancel").is_none(), "Escape closes only the alert");
        assert!(window.try_find("remove-ada").is_some(), "the dialog stays");
        assert_eq!(window.find("remove-ada").focused(), Some(true), "focus goes back to the button that opened it");
        assert_eq!(window.find("remove-ada").bounds().top(), panel_top, "the dialog steps forward again");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(h.dialog_open && !h.alert_open));
}

#[gpui_kit::test]
fn a_closing_dialog_fades_out_before_it_leaves(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("open-dialog", cx);
        window.render_frame(cx);
    })
    .unwrap();
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(window.try_find("remove-ada").is_some(), "still there while it pops out");
    })
    .unwrap();
    wait(cx, 150);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("remove-ada").is_none(), "gone after the 80ms pop-out and 100ms fade");
        assert_eq!(window.find("open-dialog").focused(), Some(true), "focus returns to the trigger");
    })
    .unwrap();
}

#[gpui_kit::test]
fn f8_focuses_the_newest_toast_and_escape_closes_it(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("show-toast", cx);
        window.render_frame(cx);
    })
    .unwrap();
    settle(window, cx);
    let shell = ElementId::NamedChild(Arc::new(ElementId::Integer(1)), "shell".into());
    cx.update_window(window, |_, window, cx| {
        window.press("f8", cx);
        window.render_frame(cx);
        assert_eq!(window.find(shell.clone()).focused(), Some(true), "F8 focuses the toast");
        window.press("escape", cx);
        window.render_frame(cx);
    })
    .unwrap();
    wait(cx, 300);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("toast-1").is_none(), "Escape closes it");
        assert_eq!(window.find("show-toast").focused(), Some(true), "focus goes back to where it was");
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_toast_swiped_right_closes_and_a_short_swipe_springs_back(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("show-toast", cx);
        window.render_frame(cx);
    })
    .unwrap();
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        let toast = window.find("toast-1").bounds();
        let from = point(toast.left() + px(40.), toast.center().y);
        window.drag(from, from + point(px(30.), px(0.)), cx);
        window.render_frame(cx);
        assert_eq!(window.find("toast-1").bounds().left(), toast.left(), "a short swipe springs back");
        window.drag(from, from + point(px(80.), px(0.)), cx);
        window.render_frame(cx);
    })
    .unwrap();
    wait(cx, 300);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("toast-1").is_none(), "a swipe past 50px closes it");
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_closing_menu_or_popover_fades_out_before_it_leaves(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    for (id, trigger) in [("menu", "menu-trigger"), ("pop", "pop-trigger")] {
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click(trigger, cx);
        })
        .unwrap();
        settle(window, cx);
        cx.update_window(window, |_, window, cx| {
            let open_at = window.find(part(id, if id == "menu" { "menu" } else { "panel" })).bounds();
            window.press("escape", cx);
            window.render_frame(cx);
            let leaving = window.try_find(part(id, "leaving")).map(|e| e.bounds());
            let leaving = leaving.unwrap_or_else(|| panic!("{id}: a copy stays while it pops out"));
            assert_eq!(leaving.origin, open_at.origin, "{id}: right where it was");
        })
        .unwrap();
        wait(cx, 120);
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.try_find(part(id, "leaving")).is_none(), "{id}: gone after the 80ms pop-out");
            assert_eq!(window.find(trigger).focused(), Some(true), "{id}: focus returns to the trigger");
        })
        .unwrap();
    }
}

struct LinkCard;

impl Render for LinkCard {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Screen::new().child(
            Stack::row()
                .p(Space::S4)
                .child(Text::new("Shared with the"))
                .child(
                    HoverCard::new("team", HoverCardLink::new("team-link", "design team"))
                        .open(true)
                        .child(Text::new("Design team")),
                )
                .child(Text::new("and everyone.")),
        )
    }
}

#[gpui_kit::test]
fn a_link_hover_card_opens_6px_below_the_text_not_the_line(cx: &mut TestAppContext) {
    let (window, _) = support::open(cx, |cx| {
        dokedu_ui::init(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| LinkCard))
    });
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        let link = window.find("team-link").bounds();
        let anchor = window.find(part("team", "trigger")).bounds();
        let area = window.find(part("team", "card")).bounds();
        assert_eq!(link.size.height, px(20.), "the link keeps its 20px line");
        assert_eq!(anchor.size.height, px(16.), "it anchors to the text, like a browser's inline box");
        assert_eq!(anchor.origin.y, link.origin.y + px(2.), "centered in the line");
        assert_eq!(area.origin.y, anchor.bottom(), "the card's hover area starts at the text");
    })
    .unwrap();
}

mod support;
