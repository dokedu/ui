//! Headless tests for the second batch of form controls: Textarea, NumberField, PinInput, SecretInput,
//! TagsInput, Select and Combobox. Real components in a test window, driven by clicks and keys.

use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, ElementId, Entity, IntoElement, ParentElement as _, Render, SharedString,
    TestAppContext, Window, WindowBounds, WindowOptions, point, px, size,
};

struct Harness {
    notes: Entity<TextareaState>,
    seats: Entity<InputState>,
    code: Entity<PinInputState>,
    secret: Entity<InputState>,
    tags: Vec<SharedString>,
    role: Option<SharedString>,
    countries: Vec<SharedString>,
    picked: Vec<SharedString>,
}

impl Harness {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            notes: cx.new(|cx| TextareaState::new(window, cx).rows(3)),
            seats: cx.new(|cx| InputState::new(window, cx).default_value("5")),
            code: cx.new(|cx| PinInputState::new(4, window, cx)),
            secret: cx.new(|cx| InputState::new(window, cx).default_value("hunter2")),
            tags: vec!["design".into()],
            role: Some("member".into()),
            countries: Vec::new(),
            picked: Vec::new(),
        }
    }
}

const COUNTRIES: [(&str, &str); 5] =
    [("austria", "Austria"), ("belgium", "Belgium"), ("denmark", "Denmark"), ("france", "France"), ("spain", "Spain")];

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Screen::new().child(
            Stack::column()
                .p(Space::S4)
                .gap(Space::S2)
                .w(px(320.))
                .child(Textarea::new(&self.notes))
                .child(NumberField::new(&self.seats).min(1.).max(6.))
                .child(PinInput::new(&self.code))
                .child(SecretInput::new(&self.secret).copyable())
                .child(TagsInput::new("tags").tags(self.tags.clone()).max(3).on_change(cx.listener(
                    |this, tags: &Vec<SharedString>, _, cx| {
                        this.tags = tags.clone();
                        cx.notify();
                    },
                )))
                .child(
                    Select::new("role")
                        .option(SelectOption::new("owner", "Owner"))
                        .option(SelectOption::new("admin", "Admin"))
                        .option(SelectOption::new("member", "Member"))
                        .option(SelectOption::new("guest", "Guest").disabled(true))
                        .value(self.role.clone())
                        .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                            this.role = Some(value.clone());
                            cx.notify();
                        })),
                )
                .child(
                    Combobox::new("country")
                        .options(COUNTRIES.iter().map(|(v, l)| SelectOption::new(*v, *l)))
                        .values(self.countries.clone())
                        .on_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
                            this.countries = values.clone();
                            cx.notify();
                        })),
                )
                .child(
                    Combobox::new("picks")
                        .multiple(true)
                        .options(COUNTRIES.iter().map(|(v, l)| SelectOption::new(*v, *l)))
                        .values(self.picked.clone())
                        .on_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
                            this.picked = values.clone();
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
        gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| Harness::new(window, cx)))
    })
}

fn id(name: &'static str, entity: gpui_kit::EntityId) -> ElementId {
    (name, entity).into()
}

#[gpui_kit::test]
fn textarea_takes_typed_lines(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let notes = harness.read_with(cx, |h, _| h.notes.clone());
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(id("textarea", notes.entity_id())).bounds().size.height, px(72.), "3 rows + padding");
        window.click(id("textarea", notes.entity_id()), cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.input("First line", cx);
        window.press("enter", cx);
        window.input("Second", cx);
        window.render_frame(cx);
    })
    .unwrap();
    notes.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "First line\nSecond"));
}

#[gpui_kit::test]
fn number_field_steps_with_keys_and_buttons_within_limits(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let seats = harness.read_with(cx, |h, _| h.seats.clone());
    let field = id("number-field", seats.entity_id());
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(field.clone()).bounds().size.height, px(32.));
        window.click(field.clone(), cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("up", cx);
        window.render_frame(cx);
    })
    .unwrap();
    seats.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "6", "Up steps by one"));
    cx.update_window(window, |_, window, cx| {
        window.press("up", cx);
        window.render_frame(cx);
    })
    .unwrap();
    seats.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "6", "stops at max"));
    cx.update_window(window, |_, window, cx| {
        // The decrement button sits at the field's left edge
        window.click_at(field.clone(), point(px(14.), px(16.)), cx);
        window.click_at(field.clone(), point(px(14.), px(16.)), cx);
        window.render_frame(cx);
    })
    .unwrap();
    seats.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "4", "the minus button steps down"));
}

#[gpui_kit::test]
fn pin_input_fills_boxes_and_backspaces(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let code = harness.read_with(cx, |h, _| h.code.clone());
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(id("pin-input", code.entity_id()), cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        for key in ["1", "2", "3", "4", "5"] {
            window.press(key, cx);
        }
        window.render_frame(cx);
    })
    .unwrap();
    code.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "1234", "stops at the number of boxes"));
    cx.update_window(window, |_, window, cx| {
        window.press("backspace", cx);
        window.press("a", cx);
        window.render_frame(cx);
    })
    .unwrap();
    code.read_with(cx, |s, _| {
        assert_eq!(s.value().as_ref(), "123", "Backspace empties the last box; letters are ignored")
    });
}

#[gpui_kit::test]
fn secret_input_reveals_and_copies(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let secret = harness.read_with(cx, |h, _| h.secret.clone());
    let reveal = format!("secret-{}-reveal", secret.entity_id());
    let copy = format!("secret-{}-copy", secret.entity_id());
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert!(secret.read(cx).presentation().is_masked(), "starts hidden");
        assert_eq!(window.find(SharedString::from(reveal.clone())).label(), Some("Show"));
        window.click(SharedString::from(reveal.clone()), cx);
        window.render_frame(cx);
        assert!(!secret.read(cx).presentation().is_masked(), "the eye button shows it");
        assert_eq!(window.find(SharedString::from(reveal.clone())).label(), Some("Hide"));
        window.click(SharedString::from(copy), cx);
    })
    .unwrap();
    cx.update(|cx| {
        let copied = cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("hunter2"));
    });
}

#[gpui_kit::test]
fn tags_input_adds_on_enter_and_removes_with_backspace(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("tags", cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.input("planning", cx);
        window.press("enter", cx);
        window.render_frame(cx);
        // Duplicates are ignored
        window.input("design", cx);
        window.press("enter", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.tags, vec![SharedString::from("design"), "planning".into()]));
    cx.update_window(window, |_, window, cx| {
        // Clear the rejected duplicate, then Backspace selects the last chip and a second removes it
        for _ in 0.."design".len() {
            window.press("backspace", cx);
        }
        window.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("backspace", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.tags.len(), 2, "the first Backspace only selects"));
    cx.update_window(window, |_, window, cx| {
        window.press("backspace", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.tags, vec![SharedString::from("design")]));
    cx.update_window(window, |_, window, cx| {
        window.click("tags-remove-0", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(h.tags.is_empty(), "the x button removes a tag"));
}

#[gpui_kit::test]
fn select_opens_moves_with_arrows_and_picks_with_enter(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("role-trigger").bounds().size.height, px(32.));
        assert!(window.try_find("role-option-owner").is_none(), "starts closed");
        window.click("role-trigger", cx);
        window.render_frame(cx);
        assert!(window.try_find("role-option-owner").is_some(), "opens on click");
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        // The highlight starts on Member; Down skips the disabled Guest and stays
        window.press("down", cx);
        window.press("up", cx);
        window.press("up", cx);
        window.press("enter", cx);
        window.render_frame(cx);
        assert!(window.try_find("role-option-owner").is_none(), "picking closes the list");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.role.as_deref(), Some("owner")));
    cx.update_window(window, |_, window, cx| {
        window.click("role-trigger", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("escape", cx);
        window.render_frame(cx);
        assert!(window.try_find("role-option-owner").is_none(), "Escape closes");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.role.as_deref(), Some("owner"), "Escape keeps the value"));
}

#[gpui_kit::test]
fn combobox_filters_and_picks_the_highlighted_match(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("country-trigger", cx);
        window.render_frame(cx);
        assert_eq!(window.find_all(ElementId::from(SharedString::from("country-option-austria"))).len(), 1);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.input("n", cx);
        window.render_frame(cx);
        assert!(window.try_find("country-option-austria").is_none(), "filtered out");
        assert!(window.try_find("country-option-france").is_some());
        assert!(window.try_find("country-option-denmark").is_some());
        window.press("down", cx);
        window.press("enter", cx);
        window.render_frame(cx);
        assert!(window.try_find("country-option-france").is_none(), "picking closes the list");
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.countries, vec![SharedString::from("france")]));
}

#[gpui_kit::test]
fn combobox_multiple_toggles_and_stays_open(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("picks-trigger", cx);
        window.render_frame(cx);
        window.click("picks-option-spain", cx);
        window.render_frame(cx);
        window.click("picks-option-belgium", cx);
        window.render_frame(cx);
        assert!(window.try_find("picks-option-spain").is_some(), "stays open");
        window.click("picks-option-spain", cx);
        window.render_frame(cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.picked, vec![SharedString::from("belgium")]));
}

mod support;
