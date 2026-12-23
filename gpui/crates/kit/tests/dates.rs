//! Calendar and segmented editor behavior through real clicks and keystrokes.
mod support;
use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, Entity, IntoElement, ParentElement as _, Render, TestAppContext, Window,
    WindowBounds, WindowOptions, point, px, size,
};

struct Harness {
    date: Entity<DateState>,
    range: Entity<DateState>,
    clock: Entity<DateState>,
    empty: Entity<DateState>,
    disabled: Entity<DateState>,
}
fn day(n: i8) -> Date {
    Date::new(2028, 2, n).unwrap()
}
impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Screen::new().child(
            Stack::column()
                .w(px(360.))
                .gap(Space::S3)
                .p(Space::S4)
                .child(DateField::new("empty", &self.empty))
                .child(DateField::new("range", &self.range).picker())
                .child(DateField::new("clock", &self.clock).picker())
                .child(DateField::new("off", &self.disabled).picker().disabled(true))
                .child(Calendar::new("grid", &self.date)),
        )
    }
}
fn open(cx: &mut TestAppContext) -> (gpui_kit::AnyWindowHandle, Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(800.), px(800.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| {
            cx.new(|cx| Harness {
                date: cx.new(|_| DateState::date(Some(day(12))).date_bounds(day(10), day(20))),
                range: cx.new(|_| DateState::range(Some((day(1), day(7)))).two_months()),
                clock: cx.new(|_| DateState::date_time(Some(day(10)), Some(Time::new(9, 30, 0, 0).unwrap()))),
                empty: cx.new(|_| DateState::date(None)),
                disabled: cx.new(|_| DateState::date(Some(day(1)))),
            })
        })
    })
}
fn act(cx: &mut TestAppContext, handle: gpui_kit::AnyWindowHandle, action: &'static str) {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        if let Some(id) = action.strip_prefix("click ") {
            window.click(id, cx);
        } else {
            window.press(action, cx);
        }
        window.render_frame(cx);
    })
    .unwrap();
}
#[gpui_kit::test]
fn segment_entry_advances_and_delete_leaves_an_incomplete_date(cx: &mut TestAppContext) {
    let (window, h) = open(cx);
    for a in ["click empty-segment-0", "0", "2", "2", "9", "2", "0", "2", "8"] {
        act(cx, window, a);
    }
    h.read_with(cx, |h, cx| assert_eq!(h.empty.read(cx).start(), Some(day(29))));
    act(cx, window, "backspace");
    h.read_with(cx, |h, cx| assert_eq!(h.empty.read(cx).start(), None));
}
#[gpui_kit::test]
fn calendar_bounds_and_arrow_keys(cx: &mut TestAppContext) {
    let (window, h) = open(cx);
    act(cx, window, "click grid-0-2028-02-09");
    h.read_with(cx, |h, cx| assert_eq!(h.date.read(cx).start(), Some(day(12))));
    for a in ["click grid-0-2028-02-11", "down", "enter"] {
        act(cx, window, a);
    }
    h.read_with(cx, |h, cx| assert_eq!(h.date.read(cx).start(), Some(day(18))));
}
#[gpui_kit::test]
fn range_picker_waits_for_second_click_across_months(cx: &mut TestAppContext) {
    let (window, h) = open(cx);
    act(cx, window, "click range-open");
    act(cx, window, "click range-calendar-0-2028-02-29");
    h.read_with(cx, |h, cx| assert!(h.range.read(cx).is_open()));
    act(cx, window, "click range-calendar-1-2028-03-03");
    h.read_with(cx, |h, cx| {
        let state = h.range.read(cx);
        assert!(!state.is_open());
        assert_eq!(state.start(), Some(day(29)));
        assert_eq!(state.end(), Some(day(29) + 3.days()));
    });
}
#[gpui_kit::test]
fn date_time_keeps_time_and_popup_until_escape(cx: &mut TestAppContext) {
    let (window, h) = open(cx);
    for a in ["click clock-open", "down", "enter"] {
        act(cx, window, a);
    }
    h.read_with(cx, |h, cx| {
        let state = h.clock.read(cx);
        assert_eq!(state.start(), Some(day(17)));
        assert_eq!(state.time_value().unwrap().minute(), 30);
        assert!(state.is_open());
    });
    for a in ["click clock-time-segment-7", "up", "escape"] {
        act(cx, window, a);
    }
    h.read_with(cx, |h, cx| {
        assert_eq!(h.clock.read(cx).time_value().unwrap().minute(), 31);
        assert!(!h.clock.read(cx).is_open());
    });
}
#[gpui_kit::test]
fn disabled_picker_does_not_open(cx: &mut TestAppContext) {
    let (window, h) = open(cx);
    act(cx, window, "click off-open");
    h.read_with(cx, |h, cx| assert!(!h.disabled.read(cx).is_open()));
}
