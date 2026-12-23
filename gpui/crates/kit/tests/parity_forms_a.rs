//! Headless tests for behavior the text form controls share with Dokedu's (Reka's): number field Page
//! keys, Home/End and formatting, pin input text codes and paste, tags input comma/paste/blur, disabled
//! fields that can't be edited, and the textarea's resize grip.

use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, ClipboardItem, Context, ElementId, Entity, Focusable as _, IntoElement,
    ParentElement as _, Render, SharedString, TestAppContext, Window, WindowBounds, WindowOptions, point, px, size,
};

struct Harness {
    dialog: bool,
    seats: Entity<InputState>,
    free: Entity<InputState>,
    price: Entity<InputState>,
    invite: Entity<PinInputState>,
    code: Entity<PinInputState>,
    tags: Vec<SharedString>,
    locked: Entity<InputState>,
    other: Entity<InputState>,
    notes: Entity<TextareaState>,
}

impl Harness {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            dialog: false,
            seats: cx.new(|cx| InputState::new(window, cx).default_value("5")),
            free: cx.new(|cx| InputState::new(window, cx).default_value("5")),
            price: cx.new(|cx| InputState::new(window, cx).default_value("12.5")),
            invite: cx.new(|cx| PinInputState::new(4, window, cx)),
            code: cx.new(|cx| PinInputState::new(6, window, cx)),
            tags: vec!["design".into()],
            locked: cx.new(|cx| InputState::new(window, cx).default_value("Can't change this")),
            other: cx.new(|cx| InputState::new(window, cx)),
            notes: cx.new(|cx| TextareaState::new(window, cx).rows(3)),
        }
    }
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.dialog {
            return Screen::new().child(
                Dialog::new("rename", cx)
                    .open(true)
                    .title("Rename")
                    .on_open_change(cx.listener(|this, open, _, cx| {
                        this.dialog = *open;
                        cx.notify();
                    }))
                    .child(Input::new(&self.other).unframed())
                    .child(Stack::row().id("modal-blank").h(px(48.)).w_full()),
            );
        }
        Screen::new().child(
            Stack::column()
                .p(Space::S4)
                .gap(Space::S2)
                .w(px(320.))
                .child(NumberField::new(&self.seats).min(1.).max(30.))
                .child(NumberField::new(&self.free))
                .child(
                    NumberField::new(&self.price)
                        .step(0.5)
                        .min(0.)
                        .format(NumberFormat::currency("€").locale(NumberLocale::De)),
                )
                .child(PinInput::new(&self.invite).input_type(PinInputType::Text))
                .child(Field::new().label("Code").control(PinInput::new(&self.code)))
                .child(TagsInput::new("tags").tags(self.tags.clone()).max(4).on_change(cx.listener(
                    |this, tags: &Vec<SharedString>, _, cx| {
                        this.tags = tags.clone();
                        cx.notify();
                    },
                )))
                .child(Input::new(&self.locked).disabled(true))
                .child(Field::new().label("Name").control(Input::new(&self.other)))
                .child(Textarea::new(&self.notes))
                .child(Stack::row().id("blank").h(px(48.)).w_full()),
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

/// Runs one user action in its own turn of the event loop.
fn turn(cx: &mut TestAppContext, window: gpui_kit::AnyWindowHandle, f: impl FnOnce(&mut Window, &mut gpui_kit::App)) {
    cx.update_window(window, |_, window, cx| {
        f(window, cx);
        window.render_frame(cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn clicking_dialog_space_blurs_unframed_input_and_keeps_escape_working(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let name = harness.read_with(cx, |h, _| h.other.clone());
    harness.update(cx, |h, cx| {
        h.dialog = true;
        cx.notify();
    });
    turn(cx, window, |_, _| {});
    cx.executor().advance_clock(std::time::Duration::from_millis(250));
    turn(cx, window, |_, _| {});
    turn(cx, window, |w, cx| w.click(id("input", name.entity_id()), cx));
    turn(cx, window, |w, cx| {
        assert!(name.read(cx).focus_handle(cx).is_focused(w));
        assert_eq!(w.find(id("input", name.entity_id())).bounds().size.height, px(20.));
        w.input("search", cx);
        w.click("modal-blank", cx);
    });
    turn(cx, window, |w, cx| {
        assert!(!name.read(cx).focus_handle(cx).is_focused(w));
        assert_eq!(name.read(cx).value(), "search");
        w.press("escape", cx);
    });
    harness.read_with(cx, |h, _| assert!(!h.dialog));
}
#[gpui_kit::test]
fn blank_space_blurs_the_editor_without_swallowing_focus_transfers(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let (name, notes) = harness.read_with(cx, |h, _| (h.other.clone(), h.notes.clone()));
    turn(cx, window, |w, cx| w.click(id("input", name.entity_id()), cx));
    turn(cx, window, |w, cx| {
        assert!(name.read(cx).focus_handle(cx).is_focused(w));
        w.input("test", cx);
    });
    turn(cx, window, |w, cx| w.click("blank", cx));
    turn(cx, window, |w, cx| {
        assert!(!name.read(cx).focus_handle(cx).is_focused(w), "clicking empty space should blur the input");
        assert_eq!(name.read(cx).value(), "test");
        w.click(id("input", name.entity_id()), cx);
    });
    turn(cx, window, |w, cx| w.click(id("textarea", notes.entity_id()), cx));
    turn(cx, window, |w, cx| {
        assert!(notes.read(cx).focus_handle(cx).is_focused(w));
        w.click("blank", cx);
    });
    turn(cx, window, |w, cx| assert!(!notes.read(cx).focus_handle(cx).is_focused(w)));
}

#[gpui_kit::test]
fn field_labels_focus_the_corresponding_editor(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let (other, code) = harness.read_with(cx, |h, _| (h.other.clone(), h.code.clone()));
    turn(cx, window, |window, cx| window.click(id("field-label", other.entity_id()), cx));
    turn(cx, window, |window, cx| {
        assert!(other.read(cx).focus_handle(cx).is_focused(window));
        window.click(id("field-label", code.entity_id()), cx);
    });
    turn(cx, window, |window, cx| assert!(code.read(cx).focus_handle(cx).is_focused(window)));
}
#[test]
fn number_formats_follow_intl_conventions() {
    assert_eq!(NumberFormat::currency("€").locale(NumberLocale::De).format(12.5), "12,50\u{a0}€");
    assert_eq!(NumberFormat::currency("€").format(1234.5), "€1,234.50");
    assert_eq!(NumberFormat::currency("€").locale(NumberLocale::De).format(-1234567.), "-1.234.567,00\u{a0}€");
    assert_eq!(NumberFormat::percent().format(0.25), "25%");
    assert_eq!(NumberFormat::percent().locale(NumberLocale::De).format(0.255), "26\u{a0}%");
    assert_eq!(NumberFormat::decimal().format(1234.5), "1,234.5");
    assert_eq!(NumberFormat::decimal().fraction_digits(1).format(-0.04), "0.0", "no negative zero");
}

#[gpui_kit::test]
fn number_field_page_keys_step_by_ten_and_home_end_jump_to_the_limits(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let seats = harness.read_with(cx, |h, _| h.seats.clone());
    turn(cx, window, |window, cx| window.click(id("number-field", seats.entity_id()), cx));
    turn(cx, window, |window, cx| window.press("pageup", cx));
    seats.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "15", "Page Up steps by ten"));
    turn(cx, window, |window, cx| window.press("pageup", cx));
    turn(cx, window, |window, cx| window.press("pageup", cx));
    seats.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "30", "Page Up stops at max"));
    turn(cx, window, |window, cx| window.press("pagedown", cx));
    seats.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "20", "Page Down steps down by ten"));
    turn(cx, window, |window, cx| window.press("home", cx));
    seats.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "1", "Home jumps to min"));
    turn(cx, window, |window, cx| window.press("end", cx));
    seats.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "30", "End jumps to max"));
}

#[gpui_kit::test]
fn number_field_without_limits_keeps_home_for_the_caret(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let free = harness.read_with(cx, |h, _| h.free.clone());
    turn(cx, window, |window, cx| window.click(id("number-field", free.entity_id()), cx));
    turn(cx, window, |window, cx| window.press("end", cx));
    turn(cx, window, |window, cx| window.input("0", cx));
    turn(cx, window, |window, cx| window.press("home", cx));
    turn(cx, window, |window, cx| window.input("1", cx));
    free.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "150", "Home and End moved the caret"));
}

#[gpui_kit::test]
fn formatted_number_field_steps_the_plain_number(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let price = harness.read_with(cx, |h, _| h.price.clone());
    turn(cx, window, |window, cx| window.click(id("number-field", price.entity_id()), cx));
    turn(cx, window, |window, cx| window.press("up", cx));
    price.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "13.0", "the state holds the number, not the text"));
}

#[gpui_kit::test]
fn text_pin_input_takes_letters_and_number_pin_input_does_not(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let (invite, code) = harness.read_with(cx, |h, _| (h.invite.clone(), h.code.clone()));
    turn(cx, window, |window, cx| window.click(id("pin-input", invite.entity_id()), cx));
    turn(cx, window, |window, cx| {
        for key in ["a", "b", "7", "c", "d"] {
            window.press(key, cx);
        }
    });
    invite.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "ab7c", "letters and digits, up to the length"));
    turn(cx, window, |window, cx| window.press("backspace", cx));
    invite.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "ab7"));
    turn(cx, window, |window, cx| window.click(id("pin-input", code.entity_id()), cx));
    turn(cx, window, |window, cx| window.press("x", cx));
    code.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "", "number codes ignore letters"));
}

#[gpui_kit::test]
fn pasting_fills_a_pin_input_with_the_characters_it_accepts(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let (invite, code) = harness.read_with(cx, |h, _| (h.invite.clone(), h.code.clone()));
    cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string("12-34 56 78".into())));
    turn(cx, window, |window, cx| window.click(id("pin-input", code.entity_id()), cx));
    turn(cx, window, |window, cx| window.press("cmd-v", cx));
    code.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "123456", "digits only, up to the length"));
    cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string("ab c-d".into())));
    turn(cx, window, |window, cx| window.click(id("pin-input", invite.entity_id()), cx));
    turn(cx, window, |window, cx| window.press("cmd-v", cx));
    invite.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "abc-", "text codes skip whitespace"));
}

#[gpui_kit::test]
fn tags_input_adds_on_comma_paste_and_blur(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let other = harness.read_with(cx, |h, _| h.other.clone());
    turn(cx, window, |window, cx| window.click("tags", cx));
    turn(cx, window, |window, cx| window.input("planning", cx));
    turn(cx, window, |window, cx| window.input(",", cx));
    harness.read_with(cx, |h, _| assert_eq!(h.tags, vec![SharedString::from("design"), "planning".into()]));

    // Pasting splits at commas and lines, skips duplicates, and stops at the limit (4)
    cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string("research, design\nops\nlegal".into())));
    turn(cx, window, |window, cx| window.press("cmd-v", cx));
    harness.read_with(cx, |h, _| {
        assert_eq!(h.tags, vec![SharedString::from("design"), "planning".into(), "research".into(), "ops".into()])
    });

    // Leaving the field keeps what was typed
    turn(cx, window, |window, cx| {
        for _ in 0..4 {
            window.press("backspace", cx);
        }
    });
    turn(cx, window, |window, cx| window.click(id("input", other.entity_id()), cx));
    turn(cx, window, |window, cx| window.click("tags", cx));
    turn(cx, window, |window, cx| window.input("qa", cx));
    turn(cx, window, |window, cx| window.click(id("input", other.entity_id()), cx));
    harness.read_with(cx, |h, _| assert_eq!(h.tags.last().map(|t| t.as_ref()), Some("qa"), "blur adds the typed text"));
}

#[gpui_kit::test]
fn disabled_input_cannot_be_edited(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let locked = harness.read_with(cx, |h, _| h.locked.clone());
    turn(cx, window, |window, cx| window.click(id("input", locked.entity_id()), cx));
    turn(cx, window, |window, cx| {
        assert!(!locked.read(cx).focus_handle(cx).is_focused(window), "a click doesn't focus it");
        // Even focused some other way (Tab), typing changes nothing
        locked.update(cx, |state, cx| state.focus(window, cx));
    });
    turn(cx, window, |window, cx| window.input("x", cx));
    locked.read_with(cx, |s, _| assert_eq!(s.value().as_ref(), "Can't change this"));
}

#[gpui_kit::test]
fn dragging_the_textarea_grip_adds_rows_but_never_shrinks_below_them(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    let notes = harness.read_with(cx, |h, _| h.notes.clone());
    let frame = id("textarea", notes.entity_id());
    let grip = id("textarea-grip", notes.entity_id());
    let mut start = point(px(0.), px(0.));
    turn(cx, window, |window, _| {
        assert_eq!(window.find(frame.clone()).bounds().size.height, px(72.), "3 rows + padding");
        start = window.find(grip.clone()).bounds().center();
    });
    turn(cx, window, |window, cx| window.drag(start, point(start.x, start.y + px(41.)), cx));
    turn(cx, window, |window, _| {
        assert_eq!(window.find(frame.clone()).bounds().size.height, px(112.), "two more rows");
    });
    let start = point(start.x, start.y + px(40.));
    turn(cx, window, |window, cx| window.drag(start, point(start.x, start.y - px(200.)), cx));
    turn(cx, window, |window, _| {
        assert_eq!(window.find(frame.clone()).bounds().size.height, px(72.), "back to the rows it started with");
    });
}

mod support;

#[gpui_kit::test]
fn disabled_field_allows_parent_scrolling(cx: &mut TestAppContext) {
    let scroll = gpui_kit::ScrollHandle::new();
    let (window, field) = support::open(cx, |cx| {
        dokedu_ui::init(cx);
        let handle = scroll.clone();
        gpui_kit::open_window(WindowOptions::default(), cx, move |w, cx| {
            cx.new(|cx| ScrollFixture { handle, field: cx.new(|cx| InputState::new(w, cx)) })
        })
    });
    let field = field.read_with(cx, |v, _| v.field.clone());
    for direction in [-1., 1.] {
        let before = scroll.offset().y;
        turn(cx, window, |w, cx| {
            w.scroll(
                id("input", field.entity_id()),
                gpui_kit::ScrollDelta::Pixels(point(px(0.), px(10. * direction))),
                cx,
            )
        });
        assert!(
            (scroll.offset().y - before) * direction > px(0.),
            "the page must keep scrolling over a disabled input"
        );
    }
    turn(cx, window, |w, cx| w.click(id("input", field.entity_id()), cx));
    turn(cx, window, |w, cx| assert!(!field.read(cx).focus_handle(cx).is_focused(w)));
}
struct ScrollFixture {
    handle: gpui_kit::ScrollHandle,
    field: Entity<InputState>,
}
impl Render for ScrollFixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Screen::new().child(
            ScrollArea::new("fields").track_scroll(&self.handle).h(px(160.)).w(px(320.)).child(
                Stack::column().h(px(500.)).flex_none().pt(Space::S4).child(Input::new(&self.field).disabled(true)),
            ),
        )
    }
}
