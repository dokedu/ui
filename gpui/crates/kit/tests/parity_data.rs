//! Data display and command interactions on the GPUI test platform.
use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, ElementId, Entity, IntoElement, ParentElement as _, Render, TestAppContext,
    Window, WindowBounds, WindowOptions, point, px, size,
};

mod support;

#[derive(Default)]
struct Harness {
    sort: TableSort,
    opened: bool,
    choice: Option<&'static str>,
    checked: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let weak = cx.entity().downgrade();
        let item = |name: &'static str| {
            let weak = weak.clone();
            CommandItem::new(name, name).on_select(move |_, cx| {
                _ = weak.update(cx, |this, cx| {
                    this.choice = Some(name);
                    cx.notify();
                });
            })
        };
        let command = Command::new("palette", Button::new("open-palette", "Open"))
            .group("Workspace", [item("create"), item("security").disabled(true), item("invite").keywords(["member"])]);
        let name = TableColumn::new("Name").sortable(
            "sort",
            self.sort,
            cx.listener(|this, direction: &TableSort, _, cx| {
                this.sort = *direction;
                cx.notify();
            }),
        );
        let table = Table::new("members", [name]).row(TableRow::new().cell(Text::new("Alex")).primary_action(
            "alex",
            "Open Alex",
            cx.listener(|this, _, _, cx| {
                this.opened = true;
                cx.notify();
            }),
        ));
        let menu = Dropdown::new("menu", Button::new("columns", "Columns")).item(
            MenuItem::new("role", "Role").checked(self.checked).keep_open().on_select(move |_, cx| {
                _ = weak.update(cx, |this, cx| {
                    this.checked = !this.checked;
                    cx.notify();
                });
            }),
        );
        Screen::new().child(
            Stack::column()
                .w(px(480.))
                .p(Space::S4)
                .gap(Space::S3)
                .child(command)
                .child(table)
                .child(menu)
                .child(Code::new("snippet", "first\n\nlast\n").line_numbers().highlight([3]).copyable()),
        )
    }
}

fn open(cx: &mut TestAppContext) -> (gpui_kit::AnyWindowHandle, Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(800.), px(700.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Harness::default()))
    })
}

fn turn(
    cx: &mut TestAppContext,
    window: gpui_kit::AnyWindowHandle,
    action: impl FnOnce(&mut Window, &mut gpui_kit::App),
) {
    cx.update_window(window, |_, w, cx| {
        w.render_frame(cx);
        action(w, cx);
        w.render_frame(cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn command_skips_disabled_and_runs_highlight(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    turn(cx, window, |w, cx| {
        w.click("open-palette", cx);
    });
    turn(cx, window, |w, cx| {
        w.press("down", cx);
    });
    turn(cx, window, |w, cx| {
        w.press("enter", cx);
    });
    harness.read_with(cx, |h, _| assert_eq!(h.choice, Some("invite")));
}

#[gpui_kit::test]
fn command_filters_by_keyword_and_resets_on_reopen(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    turn(cx, window, |w, cx| {
        w.click("open-palette", cx);
    });
    turn(cx, window, |w, cx| {
        w.input("member", cx);
    });
    turn(cx, window, |w, cx| {
        assert!(w.try_find("create").is_none());
        w.click("invite", cx);
    });
    harness.read_with(cx, |h, _| assert_eq!(h.choice, Some("invite")));
    cx.executor().advance_clock(std::time::Duration::from_millis(150));
    cx.run_until_parked();
    turn(cx, window, |w, cx| {
        w.click("open-palette", cx);
    });
    turn(cx, window, |w, cx| {
        assert!(w.try_find("create").is_some());
        w.press("escape", cx);
    });
    cx.executor().advance_clock(std::time::Duration::from_millis(150));
    cx.run_until_parked();
    turn(cx, window, |w, _| assert!(w.try_find("invite").is_none()));
}

#[gpui_kit::test]
fn table_sort_row_and_column_controls(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    for expected in [TableSort::Ascending, TableSort::Descending] {
        turn(cx, window, |w, cx| {
            w.click("sort", cx);
        });
        harness.read_with(cx, |h, _| assert_eq!(h.sort, expected));
    }
    turn(cx, window, |w, cx| {
        w.click("alex", cx);
    });
    harness.read_with(cx, |h, _| assert!(h.opened));
    turn(cx, window, |w, cx| {
        w.click("columns", cx);
    });
    for checked in [true, false] {
        turn(cx, window, |w, cx| {
            w.click("role", cx);
        });
        harness.read_with(cx, |h, _| assert_eq!(h.checked, checked));
    }
}

#[gpui_kit::test]
fn code_copy_keeps_whitespace_and_omits_line_numbers(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    turn(cx, window, |w, cx| {
        w.click(ElementId::NamedChild(ElementId::from("snippet").into(), "copy".into()), cx);
        assert_eq!(cx.read_from_clipboard().and_then(|item| item.text()).as_deref(), Some("first\n\nlast\n"));
    });
}
