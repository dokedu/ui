//! Headless tests for the display and feedback components: disclosures open with clicks and keys, a
//! banner reports its dismiss, rows keep their trailing controls separate, an avatar shows initials and a
//! progress bar's fill follows its value.

use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, Entity, IntoElement, ParentElement as _, Render, SharedString, TestAppContext,
    Window, WindowBounds, WindowOptions, point, px, size,
};

struct Harness {
    accordion: Vec<SharedString>,
    accordion_changes: Vec<Vec<SharedString>>,
    collapsible: bool,
    dismissed: usize,
    row_clicks: usize,
    more_clicks: usize,
    progress: f32,
}

impl Default for Harness {
    fn default() -> Self {
        Self {
            accordion: Vec::new(),
            accordion_changes: Vec::new(),
            collapsible: false,
            dismissed: 0,
            row_clicks: 0,
            more_clicks: 0,
            progress: 25.,
        }
    }
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Screen::new().child(
            Stack::column()
                .p(Space::S4)
                .gap(Space::S2)
                .w(px(400.))
                .child(
                    Stack::row().child(ToneIcon::new(Icon::Check).id("small-icon")).child(
                        ToneIcon::new(Icon::Inbox)
                            .size(ToneIconSize::Lg)
                            .variant(ToneIconVariant::Outline)
                            .id("large-icon"),
                    ),
                )
                .child(
                    Accordion::new("acc")
                        .open(self.accordion.clone())
                        .on_change(cx.listener(|this, open: &Vec<SharedString>, _, cx| {
                            this.accordion = open.clone();
                            this.accordion_changes.push(open.clone());
                            cx.notify();
                        }))
                        .item(AccordionItem::new("general", "General").child(Text::new("General settings")))
                        .item(AccordionItem::new("members", "Members").child(Text::new("Member settings")))
                        .item(AccordionItem::new("danger", "Danger zone").disabled(true).child(Text::new("Delete"))),
                )
                .child(
                    Collapsible::new("adv")
                        .open(self.collapsible)
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.collapsible = *open;
                            cx.notify();
                        }))
                        .trigger(Button::new("adv-trigger", "Advanced"))
                        .child(Text::new("Advanced settings")),
                )
                .child(Banner::new("banner").title("Payment failed").on_dismiss(cx.listener(|this, _: &(), _, cx| {
                    this.dismissed += 1;
                    cx.notify();
                })))
                .child(
                    List::new().row(
                        ListRow::new("row")
                            .title("Ada Lovelace")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.row_clicks += 1;
                                cx.notify();
                            }))
                            .trailing(Button::icon("row-more", Icon::MoreHorizontal, "More").on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.more_clicks += 1;
                                    cx.notify();
                                },
                            ))),
                    ),
                )
                .child(Avatar::new("Ada Lovelace").id("ada"))
                .child(Avatar::new("Grace Hopper").id("grace").size(Size::Lg).square())
                .child(Progress::new("progress").value(self.progress).label("Uploading")),
        )
    }
}

fn open(cx: &mut TestAppContext) -> (gpui_kit::AnyWindowHandle, Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        // Disclosures then open and close at once, so presence can be checked in the same frame
        cx.set_reduce_motion(true);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(800.), px(900.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Harness::default()))
    })
}

#[gpui_kit::test]
fn accordion_opens_on_click_and_keeps_one_section_open(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(Accordion::panel_id("acc", "general")).is_none(), "sections start closed");
        assert_eq!(window.find("general").expanded(), Some(false));
        window.click("general", cx);
        window.render_frame(cx);
        assert!(window.try_find(Accordion::panel_id("acc", "general")).is_some(), "a click opens the section");
        assert_eq!(window.find("general").expanded(), Some(true));
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.click("members", cx);
        window.render_frame(cx);
        assert!(window.try_find(Accordion::panel_id("acc", "general")).is_none(), "single mode closes the other");
        assert!(window.try_find(Accordion::panel_id("acc", "members")).is_some());
        window.click("members", cx);
        window.render_frame(cx);
        assert!(window.try_find(Accordion::panel_id("acc", "members")).is_none(), "the open section closes again");
        window.click("danger", cx);
        window.render_frame(cx);
        assert!(window.try_find(Accordion::panel_id("acc", "danger")).is_none(), "disabled sections stay shut");
    })
    .unwrap();
    harness.read_with(cx, |h, _| {
        let names: Vec<Vec<&str>> =
            h.accordion_changes.iter().map(|v| v.iter().map(|s| s.as_ref()).collect()).collect();
        assert_eq!(names, vec![vec!["general"], vec!["members"], vec![]]);
    });
}

#[gpui_kit::test]
fn accordion_triggers_open_with_enter_and_space(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("general", cx);
        window.render_frame(cx);
        assert_eq!(window.find("general").focused(), Some(true), "a click focuses the trigger");
        window.press("tab", cx);
        window.render_frame(cx);
        assert_eq!(window.find("members").focused(), Some(true), "Tab moves to the next trigger");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("enter", cx);
        window.render_frame(cx);
        assert!(window.try_find(Accordion::panel_id("acc", "members")).is_some(), "Enter opens the section");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("space", cx);
        window.render_frame(cx);
        assert!(window.try_find(Accordion::panel_id("acc", "members")).is_none(), "Space closes it again");
    })
    .unwrap();
    harness.read_with(cx, |h, _| {
        let names: Vec<Vec<&str>> =
            h.accordion_changes.iter().map(|v| v.iter().map(|s| s.as_ref()).collect()).collect();
        assert_eq!(names, vec![vec!["general"], vec!["members"], vec![]]);
    });
}

#[gpui_kit::test]
fn collapsible_toggles_with_its_trigger(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find(Collapsible::content_id("adv")).is_none(), "starts closed");
        window.click("adv-trigger", cx);
        window.render_frame(cx);
        assert!(window.try_find(Collapsible::content_id("adv")).is_some(), "a click shows the content");
        assert_eq!(window.find("adv-trigger").focused(), Some(true));
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("enter", cx);
        window.render_frame(cx);
        assert!(window.try_find(Collapsible::content_id("adv")).is_none(), "Enter on the trigger hides it");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(!h.collapsible));
}

#[gpui_kit::test]
fn banner_reports_dismiss(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(Banner::dismiss_id("banner")).label(), Some("Dismiss"));
        window.click(Banner::dismiss_id("banner"), cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.dismissed, 1));
}

#[gpui_kit::test]
fn row_action_and_trailing_button_stay_separate(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click_at("row", point(px(20.), px(20.)), cx);
        window.render_frame(cx);
        window.click("row-more", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| {
        assert_eq!(h.row_clicks, 1, "clicking the row runs its action");
        assert_eq!(h.more_clicks, 1, "the trailing button runs its own action, not the row's");
    });
}

#[gpui_kit::test]
fn avatar_shows_initials_at_its_size(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let ada = window.find("ada");
        assert_eq!(ada.bounds().size, size(px(32.), px(32.)));
        assert_eq!(ada.label(), Some("Ada Lovelace"));
        assert_eq!(window.find("grace").bounds().size, size(px(40.), px(40.)));
        let texts: Vec<String> =
            gpui_kit::base::test_support::texts(window).iter().map(|t| t.text().to_string()).collect();
        assert!(texts.iter().any(|t| t == "AL"), "initials are drawn: {texts:?}");
        assert!(texts.iter().any(|t| t == "GH"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn progress_fill_follows_the_value(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let track = window.find("progress").bounds();
        let fill = window.find(Progress::indicator_id("progress")).bounds();
        assert_eq!(track.size.height, px(6.));
        assert!((fill.size.width - track.size.width * 0.25).abs() < px(0.5), "25% filled: {fill:?} of {track:?}");
    })
    .unwrap();
    harness.update(cx, |h, cx| {
        h.progress = 150.;
        cx.notify();
    });
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let track = window.find("progress").bounds();
        let fill = window.find(Progress::indicator_id("progress")).bounds();
        assert_eq!(fill.size.width, track.size.width, "values past the max fill the track");
    })
    .unwrap();
}

mod support;

#[gpui_kit::test]
fn tone_icon_sizes_include_the_outline(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("small-icon").bounds().size, size(px(22.), px(22.)));
        assert_eq!(window.find("large-icon").bounds().size, size(px(40.), px(40.)));
    })
    .unwrap();
}
