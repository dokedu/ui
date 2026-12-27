//! Headless tests for behavior added while matching Dokedu: Select typeahead (reka-ui's), a checkbox label
//! with formatting, and the combobox's trigger text, custom trigger and footer actions.

use std::cell::Cell;
use std::rc::Rc;

use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, Entity, IntoElement, ParentElement as _, Render, SharedString, TestAppContext,
    Window, WindowBounds, WindowOptions, point, px, size,
};

struct Harness {
    fruit: Option<SharedString>,
    formatted: bool,
    members: Vec<SharedString>,
    assignee: Vec<SharedString>,
    invites: Rc<Cell<usize>>,
}

const FRUIT: [(&str, &str, bool); 5] = [
    ("apple", "Apple", false),
    ("banana", "Banana", false),
    ("blueberry", "Blueberry", false),
    ("cherry", "Cherry", true),
    ("date", "Date", false),
];

const PEOPLE: [(&str, &str); 3] = [("ada", "Ada Lovelace"), ("grace", "Grace Hopper"), ("alan", "Alan Turing")];

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let invites = self.invites.clone();
        let name = self.assignee.first().and_then(|v| PEOPLE.iter().find(|p| p.0 == v.as_ref())).map_or("", |p| p.1);
        Screen::new().child(
            Stack::column()
                .p(Space::S4)
                .gap(Space::S2)
                .w(px(320.))
                .child(
                    Select::new("fruit")
                        .options(FRUIT.iter().map(|(v, l, off)| SelectOption::new(*v, *l).disabled(*off)))
                        .value(self.fruit.clone())
                        .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                            this.fruit = Some(value.clone());
                            cx.notify();
                        })),
                )
                .child(
                    Checkbox::new("formatted")
                        .label_content(
                            Stack::row()
                                .gap(Space::S1)
                                .child(Text::new("Slot label with"))
                                .child(Text::new("formatting").weight(Weight::Medium)),
                        )
                        .accessibility_label("Slot label with formatting")
                        .checked(self.formatted)
                        .on_change(cx.listener(|this, checked: &bool, _, cx| {
                            this.formatted = *checked;
                            cx.notify();
                        })),
                )
                .child(
                    Combobox::new("members")
                        .multiple(true)
                        .options(PEOPLE.iter().map(|(v, l)| SelectOption::new(*v, *l)))
                        .values(self.members.clone())
                        .value_text(|values| format!("{} selected", values.len()).into())
                        .on_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
                            this.members = values.clone();
                            cx.notify();
                        })),
                )
                .child(
                    Combobox::new("assignee")
                        .trigger(Button::new("assignee-button", name).variant(Variant::Ghost))
                        .options(PEOPLE.iter().map(|(v, l)| SelectOption::new(*v, *l).leading_avatar(Avatar::new(*l))))
                        .action(
                            ComboboxAction::new("Invite people")
                                .leading(Icon::Plus)
                                .on_select(move |_, _| invites.set(invites.get() + 1)),
                        )
                        .values(self.assignee.clone())
                        .on_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
                            this.assignee = values.clone();
                            cx.notify();
                        })),
                ),
        )
    }
}

fn open(cx: &mut TestAppContext) -> (gpui_kit::AnyWindowHandle, Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(800.), px(900.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| {
            cx.new(|_| Harness {
                fruit: Some("apple".into()),
                formatted: false,
                members: vec!["ada".into(), "alan".into()],
                assignee: vec!["grace".into()],
                invites: Rc::new(Cell::new(0)),
            })
        })
    })
}

fn texts(window: &Window) -> Vec<String> {
    gpui_kit::base::test_support::texts(window).iter().map(|t| t.text().to_string()).collect()
}

/// Opens the fruit select and closes it again with Escape, which leaves focus on its trigger.
fn focus_fruit_trigger(window: gpui_kit::AnyWindowHandle, cx: &mut TestAppContext) {
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("fruit-trigger", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(window.try_find("fruit-option-apple").is_none(), "closed");
        assert_eq!(window.find("fruit-trigger").focused(), Some(true), "focus is back on the trigger");
    })
    .unwrap();
}

#[gpui_kit::test]
fn select_typeahead_on_the_closed_trigger_picks_and_cycles(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    focus_fruit_trigger(window, cx);
    let typed = |key: &'static str, cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, cx| {
            window.press(key, cx);
            window.render_frame(cx);
            assert!(window.try_find("fruit-option-apple").is_none(), "typing doesn't open the menu");
        })
        .unwrap();
    };
    typed("b", cx);
    harness.read_with(cx, |h, _| assert_eq!(h.fruit.as_deref(), Some("banana")));
    // The same letter again moves on to the next match, and wraps
    typed("b", cx);
    harness.read_with(cx, |h, _| assert_eq!(h.fruit.as_deref(), Some("blueberry")));
    typed("b", cx);
    harness.read_with(cx, |h, _| assert_eq!(h.fruit.as_deref(), Some("banana")));
}

#[gpui_kit::test]
fn select_typeahead_skips_disabled_options(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    focus_fruit_trigger(window, cx);
    cx.update_window(window, |_, window, cx| {
        // Cherry is disabled, so "c" matches nothing and the value stays
        window.press("c", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.fruit.as_deref(), Some("apple")));
}

#[gpui_kit::test]
fn select_typeahead_in_the_open_menu_moves_the_highlight(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("fruit-trigger", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        // "b" then "l" searches for "bl": Blueberry, not Banana
        window.press("b", cx);
        window.press("l", cx);
        window.render_frame(cx);
        assert!(window.try_find("fruit-option-apple").is_some(), "typing keeps the menu open");
        window.press("enter", cx);
        window.render_frame(cx);
        assert!(window.try_find("fruit-option-apple").is_none(), "Enter picks and closes");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.fruit.as_deref(), Some("blueberry")));
}

#[gpui_kit::test]
fn checkbox_with_label_content_toggles_and_keeps_its_name(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let checkbox = window.find("formatted");
        assert_eq!(checkbox.label(), Some("Slot label with formatting"));
        assert!(checkbox.bounds().size.width > px(100.), "the label content is part of the control");
        // Clicking the label's text, far right of the box, toggles it
        window.click_at("formatted", point(checkbox.bounds().size.width - px(8.), px(10.)), cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(h.formatted));
}

#[gpui_kit::test]
fn combobox_value_text_replaces_the_joined_labels(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let texts = texts(window);
        assert!(texts.iter().any(|t| t == "2 selected"), "trigger text from value_text: {texts:?}");
        assert!(!texts.iter().any(|t| t == "Ada Lovelace, Alan Turing"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn combobox_custom_trigger_opens_the_menu(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("assignee-option-ada").is_none(), "starts closed");
        window.click("assignee-button", cx);
        window.render_frame(cx);
        assert!(window.try_find("assignee-option-ada").is_some(), "the custom trigger opens it");
        assert!(window.try_find("assignee-action-0").is_some(), "with the footer action");
        window.click("assignee-option-ada", cx);
        window.render_frame(cx);
        assert!(window.try_find("assignee-option-ada").is_none(), "picking closes it");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.assignee, vec![SharedString::from("ada")]));
}

#[gpui_kit::test]
fn combobox_footer_action_survives_the_search_and_runs_from_the_keyboard(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("assignee-button", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.input("zzz", cx);
        window.render_frame(cx);
        assert!(window.try_find("assignee-option-ada").is_none(), "no option matches");
        assert!(window.try_find("assignee-action-0").is_some(), "the action stays");
        // With nothing else to highlight, the action is the only stop
        window.press("down", cx);
        window.press("enter", cx);
        window.render_frame(cx);
        assert!(window.try_find("assignee-action-0").is_none(), "running an action closes the menu");
    })
    .unwrap();
    harness.read_with(cx, |h, _| {
        assert_eq!(h.invites.get(), 1, "the action ran");
        assert_eq!(h.assignee, vec![SharedString::from("grace")], "an action never changes the value");
    });
}

#[gpui_kit::test]
fn combobox_arrow_keys_reach_the_footer_action_after_the_options(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("assignee-button", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        // The highlight starts on Grace (selected); Down twice passes Alan and lands on the action
        window.press("down", cx);
        window.press("down", cx);
        window.press("enter", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.invites.get(), 1));
}

mod support;
