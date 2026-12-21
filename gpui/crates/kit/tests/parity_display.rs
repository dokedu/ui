//! Headless tests for behavior matched to Dokedu UI's display components: a multiple accordion keeps any
//! number of sections open and skips disabled triggers in the focus order, a disabled collapsible stays shut,
//! a collapsible's trigger shows its chevron, and a picture's initials wait 400ms before standing in.

use std::time::Duration;

use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, Entity, IntoElement, ParentElement as _, Render, SharedString, TestAppContext,
    Window, WindowBounds, WindowOptions, point, px, size,
};

#[derive(Default)]
struct Harness {
    multiple: Vec<SharedString>,
    changes: Vec<Vec<SharedString>>,
    plain_open: bool,
    chevron_open: bool,
    disabled_requests: usize,
    navigations: usize,
    single_changes: Vec<Vec<SharedString>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Screen::new().child(
            Stack::column()
                .p(Space::S4)
                .gap(Space::S2)
                .w(px(480.))
                .child(
                    Accordion::new("multi")
                        .multiple()
                        .open(self.multiple.clone())
                        .on_change(cx.listener(|this, open: &Vec<SharedString>, _, cx| {
                            this.multiple = open.clone();
                            this.changes.push(open.clone());
                            cx.notify();
                        }))
                        .item(AccordionItem::new("general", "general").child(Text::new("General")))
                        .item(AccordionItem::new("danger", "danger").disabled(true).child(Text::new("Delete")))
                        .item(AccordionItem::new("members", "members").child(Text::new("Members"))),
                )
                .child(
                    Collapsible::new("plain")
                        .open(self.plain_open)
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.plain_open = *open;
                            cx.notify();
                        }))
                        .trigger(Button::new("plain-trigger", "Advanced settings").variant(Variant::Ghost))
                        .child(Text::new("Plain content")),
                )
                .child(
                    Collapsible::new("chevron")
                        .open(self.chevron_open)
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.chevron_open = *open;
                            cx.notify();
                        }))
                        .trigger(Button::new("chevron-trigger", "Advanced settings").variant(Variant::Ghost))
                        .chevron()
                        .child(Text::new("Chevron content")),
                )
                .child(
                    Collapsible::new("locked")
                        .disabled(true)
                        .on_open_change(cx.listener(|this, _: &bool, _, cx| {
                            this.disabled_requests += 1;
                            cx.notify();
                        }))
                        .trigger(Button::new("locked-trigger", "Can't open"))
                        .child(Text::new("Hidden")),
                )
                .child(
                    Avatar::new("Broken image")
                        .id("broken")
                        .src(std::path::PathBuf::from("/nonexistent/strata-avatar-missing.png")),
                )
                .child(Avatar::new("Ada Lovelace").id("plain-avatar"))
                .child(
                    Accordion::new("required")
                        .open(["first"])
                        .collapsible(false)
                        .on_change(
                            cx.listener(|this, open: &Vec<SharedString>, _, _| this.single_changes.push(open.clone())),
                        )
                        .item(AccordionItem::new("first", "First").child(Text::new("One")))
                        .item(AccordionItem::new("second", "Second").child(Text::new("Two"))),
                )
                .child(
                    List::new().row(
                        ListRow::new("page-link")
                            .title("Button")
                            .on_navigate(cx.listener(|this, _, _, _| this.navigations += 1))
                            .trailing(Chevron::new(ChevronDirection::Right)),
                    ),
                ),
        )
    }
}

fn open(cx: &mut TestAppContext, reduce_motion: bool) -> (gpui_kit::AnyWindowHandle, Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        cx.set_reduce_motion(reduce_motion);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(800.), px(900.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Harness::default()))
    })
}

fn texts(window: &mut Window) -> Vec<String> {
    gpui_kit::base::test_support::texts(window).iter().map(|t| t.text().to_string()).collect()
}

#[gpui_kit::test]
fn multiple_accordion_keeps_sections_open_independently(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, true);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("general", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.click("members", cx);
        window.render_frame(cx);
        assert!(window.try_find(Accordion::panel_id("multi", "general")).is_some(), "the first stays open");
        assert!(window.try_find(Accordion::panel_id("multi", "members")).is_some());
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.click("general", cx);
        window.render_frame(cx);
        assert!(window.try_find(Accordion::panel_id("multi", "general")).is_none(), "one closes on its own");
        assert!(window.try_find(Accordion::panel_id("multi", "members")).is_some());
    })
    .unwrap();
    harness.read_with(cx, |h, _| {
        let names: Vec<Vec<&str>> = h.changes.iter().map(|v| v.iter().map(|s| s.as_ref()).collect()).collect();
        assert_eq!(names, vec![vec!["general"], vec!["general", "members"], vec!["members"]]);
    });
}

#[gpui_kit::test]
fn tab_skips_disabled_accordion_triggers(cx: &mut TestAppContext) {
    let (window, _) = open(cx, true);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("general", cx);
        window.render_frame(cx);
        window.press("tab", cx);
        window.render_frame(cx);
        assert_ne!(window.find("danger").focused(), Some(true), "a disabled trigger isn't a tab stop");
        assert_eq!(window.find("members").focused(), Some(true), "Tab goes on to the next enabled trigger");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("shift-tab", cx);
        window.render_frame(cx);
        assert_eq!(window.find("general").focused(), Some(true), "Shift-Tab skips it on the way back too");
    })
    .unwrap();
}

#[gpui_kit::test]
fn disabled_collapsible_ignores_its_trigger(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, true);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("locked-trigger", cx);
        window.render_frame(cx);
        assert!(window.try_find(Collapsible::content_id("locked")).is_none(), "the content stays hidden");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.disabled_requests, 0, "no open request is sent"));
}

#[gpui_kit::test]
fn collapsible_chevron_sits_in_the_trigger_and_toggles_it(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, true);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let plain = window.find("plain-trigger").bounds().size;
        let with_chevron = window.find("chevron-trigger").bounds().size;
        assert_eq!(plain.height, with_chevron.height);
        assert!(with_chevron.width > plain.width, "the chevron slot widens the trigger: {with_chevron:?} vs {plain:?}");
        window.click("chevron-trigger", cx);
        window.render_frame(cx);
        assert!(window.try_find(Collapsible::content_id("chevron")).is_some());
        let open = window.find("chevron-trigger").bounds().size;
        assert_eq!(open, with_chevron, "turning the chevron doesn't move the trigger");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(h.chevron_open));
}

#[gpui_kit::test]
fn picture_initials_wait_before_standing_in(cx: &mut TestAppContext) {
    let (window, _) = open(cx, false);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let texts = texts(window);
        assert!(texts.iter().any(|t| t == "AL"), "an avatar without a picture shows initials at once: {texts:?}");
        assert!(!texts.iter().any(|t| t == "BI"), "a picture's initials wait: {texts:?}");
        assert_eq!(window.find("broken").bounds().size, size(px(32.), px(32.)), "the box is there meanwhile");
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_millis(250));
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(!texts(window).iter().any(|t| t == "BI"), "still waiting at 250ms");
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let texts = texts(window);
        assert!(texts.iter().any(|t| t == "BI"), "after 400ms the initials stand in for the failed picture: {texts:?}");
    })
    .unwrap();
}

#[gpui_kit::test]
fn arrow_keys_move_between_enabled_accordion_triggers(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, true);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("general", cx);
        window.render_frame(cx);
        window.press("down", cx);
        window.render_frame(cx);
        assert_eq!(window.find("members").focused(), Some(true), "Down skips the disabled trigger");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("down", cx);
        window.render_frame(cx);
        assert_eq!(window.find("general").focused(), Some(true), "Down wraps to the first trigger");
        window.press("up", cx);
        window.render_frame(cx);
        assert_eq!(window.find("members").focused(), Some(true), "Up wraps to the last one");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("home", cx);
        window.render_frame(cx);
        assert_eq!(window.find("general").focused(), Some(true), "Home jumps to the first trigger");
        window.press("end", cx);
        window.render_frame(cx);
        assert_eq!(window.find("members").focused(), Some(true), "End jumps to the last enabled one");
    })
    .unwrap();
    // Moving focus doesn't open or close anything: only the first click changed the open sections
    harness.read_with(cx, |h, _| assert_eq!(h.changes.len(), 1));
}

mod support;

#[gpui_kit::test]
fn required_accordion_only_requests_a_different_item(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, true);
    for id in ["first", "second"] {
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        })
        .unwrap();
    }
    harness.read_with(cx, |h, _| assert_eq!(h.single_changes, vec![vec![SharedString::from("second")]]));
}

#[gpui_kit::test]
fn list_link_activates_from_the_chevron_and_keyboard(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, true);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let width = window.find("page-link").bounds().size.width;
        window.click_at("page-link", point(width - px(20.), px(22.)), cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.navigations, 1));
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.press("enter", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.navigations, 2));
}
