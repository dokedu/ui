//! Headless tests for the form controls: checkbox, radio group, switch, toggle, slider and field. Real
//! components in a test window, driven by clicks and keys.

use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, ElementId, Entity, IntoElement, ParentElement as _, Render, SharedString,
    TestAppContext, Window, WindowBounds, WindowOptions, point, px, size,
};

struct Harness {
    checked: bool,
    indeterminate: bool,
    switch_on: bool,
    pressed: bool,
    role: SharedString,
    disabled_changes: usize,
    volume: Entity<SliderState>,
    locked: Entity<SliderState>,
    range: Entity<SliderState>,
    slider_events: usize,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count_disabled = |cx: &mut Context<Self>| {
            let this = cx.entity().downgrade();
            move |_: &bool, _: &mut Window, cx: &mut gpui_kit::App| {
                _ = this.update(cx, |this, cx| {
                    this.disabled_changes += 1;
                    cx.notify();
                });
            }
        };
        Screen::new().child(
            Stack::column()
                .p(Space::S4)
                .gap(Space::S2)
                .align(Align::Start)
                .child(
                    Checkbox::new("check")
                        .label("Check")
                        .checked(self.checked)
                        .indeterminate(self.indeterminate)
                        .on_change(cx.listener(|this, checked: &bool, _, cx| {
                            this.checked = *checked;
                            this.indeterminate = false;
                            cx.notify();
                        })),
                )
                .child(Checkbox::new("check-off").label("Off").disabled(true).on_change(count_disabled(cx)))
                .child(Switch::new("switch").label("Switch").checked(self.switch_on).on_change(cx.listener(
                    |this, on: &bool, _, cx| {
                        this.switch_on = *on;
                        cx.notify();
                    },
                )))
                .child(Switch::new("switch-off").label("Off").disabled(true).on_change(count_disabled(cx)))
                .child(Field::new().label("Public profile").w(px(288.)).control(
                    Switch::new("field-switch").checked(self.switch_on).on_change(cx.listener(
                        |this, on: &bool, _, cx| {
                            this.switch_on = *on;
                            cx.notify();
                        },
                    )),
                ))
                .child(Toggle::new("toggle", "Pin").pressed(self.pressed).on_change(cx.listener(
                    |this, pressed: &bool, _, cx| {
                        this.pressed = *pressed;
                        cx.notify();
                    },
                )))
                .child(Toggle::new("toggle-off", "Off").disabled(true).on_change(count_disabled(cx)))
                .child(
                    RadioGroup::new("roles")
                        .item(RadioItem::new("member", "Member"))
                        .item(RadioItem::new("admin", "Admin"))
                        .item(RadioItem::new("owner", "Owner").disabled(true))
                        .value(self.role.clone())
                        .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                            this.role = value.clone();
                            cx.notify();
                        })),
                )
                .child(
                    RadioGroup::new("cards")
                        .joined()
                        .horizontal()
                        .w(px(600.))
                        .item(RadioItem::new("member", "Member").leading(Icon::User).description("Read only"))
                        .item(RadioItem::new("admin", "Admin"))
                        .item(RadioItem::new("owner", "Owner").disabled(true))
                        .value(self.role.clone())
                        .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                            this.role = value.clone();
                            cx.notify();
                        })),
                )
                .child(
                    Field::new()
                        .label("Volume")
                        .error("Too loud")
                        .control(Slider::new("volume", &self.volume))
                        .w(px(200.)),
                )
                .child(Stack::column().w(px(200.)).child(Slider::new("locked", &self.locked).disabled(true)))
                .child(Stack::column().w(px(200.)).child(Slider::new("range", &self.range))),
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
            cx.new(|cx| {
                let volume = cx.new(|_| SliderState::new().default_value(40.));
                cx.subscribe(&volume, |this: &mut Harness, _, _: &SliderEvent, _| this.slider_events += 1).detach();
                Harness {
                    checked: false,
                    indeterminate: false,
                    switch_on: false,
                    pressed: false,
                    role: "member".into(),
                    disabled_changes: 0,
                    volume,
                    locked: cx.new(|_| SliderState::new().default_value(60.)),
                    range: cx.new(|_| SliderState::new().step(5.).default_value((20., 80.))),
                    slider_events: 0,
                }
            })
        })
    })
}

fn child(parent: &str, part: &str) -> ElementId {
    ElementId::NamedChild(ElementId::from(SharedString::from(parent.to_owned())).into(), part.to_owned().into())
}

#[gpui_kit::test]
fn checkbox_toggles_on_click_and_indeterminate_becomes_checked(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("check", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(h.checked, "a click checks it"));
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("check", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(!h.checked, "a second click unchecks it"));

    harness.update(cx, |h, cx| {
        h.indeterminate = true;
        cx.notify();
    });
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("check", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(h.checked && !h.indeterminate, "indeterminate becomes checked"));
}

#[gpui_kit::test]
fn checkbox_toggles_with_space_once_focused(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("check", cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("check").focused(), Some(true), "clicking focuses the checkbox");
        window.press("space", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(!h.checked, "click checked it, space unchecked it"));
}

#[gpui_kit::test]
fn switch_field_label_toggles_the_control(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(child("field-switch", "field-label"), cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert!(h.switch_on));
}
#[gpui_kit::test]
fn switch_and_toggle_flip_on_click(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("switch", cx);
        window.click("toggle", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| {
        assert!(h.switch_on);
        assert!(h.pressed);
    });
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("switch", cx);
        window.click("toggle", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| {
        assert!(!h.switch_on);
        assert!(!h.pressed);
    });
}

#[gpui_kit::test]
fn disabled_controls_ignore_clicks(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click("check-off", cx);
        window.click("switch-off", cx);
        window.click("toggle-off", cx);
        window.click(child("roles", "owner"), cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| {
        assert_eq!(h.disabled_changes, 0);
        assert_eq!(h.role, "member", "a disabled radio can't be selected");
    });
}

#[gpui_kit::test]
fn radio_selects_on_click_and_arrows_skip_disabled_items(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(child("roles", "admin"), cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.role, "admin"));

    // Down from Admin skips the disabled Owner and wraps to Member, moving focus with the selection
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.press("down", cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(child("roles", "member")).focused(), Some(true));
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.role, "member"));

    cx.update_window(window, |_, window, cx| {
        window.press("up", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.role, "admin", "Up wraps back past the disabled item"));
}

#[gpui_kit::test]
fn joined_radio_cards_share_edges_and_skip_disabled_options(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let first = window.find(child("cards", "member")).bounds();
        let second = window.find(child("cards", "admin")).bounds();
        assert_eq!(first.right(), second.left());
        assert_eq!(first.size.height, second.size.height);
        assert!(first.size.height >= px(66.));
        window.click(child("cards", "owner"), cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.role, "member"));
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(child("cards", "admin"), cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.role, "admin"));
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.press("right", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.role, "member"));
}
#[gpui_kit::test]
fn slider_thumb_moves_with_the_keyboard(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(child("volume", "thumb"), cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(child("volume", "thumb")).focused(), Some(true), "clicking focuses the thumb");
        window.press("right", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, cx| {
        assert_eq!(h.volume.read(cx).value(), SliderValue::Single(41.));
        assert!(h.slider_events > 0, "keyboard changes are reported as slider events");
    });
    cx.update_window(window, |_, window, cx| {
        window.press("pagedown", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, cx| assert_eq!(h.volume.read(cx).value(), SliderValue::Single(31.)));
    cx.update_window(window, |_, window, cx| {
        window.press("end", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, cx| assert_eq!(h.volume.read(cx).value(), SliderValue::Single(100.)));
}

#[gpui_kit::test]
fn range_thumbs_move_separately_and_never_cross(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(child("range", "thumb-start"), cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.press("right", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, cx| assert_eq!(h.range.read(cx).value(), SliderValue::Range(25., 80.)));
    cx.update_window(window, |_, window, cx| {
        window.press("end", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, cx| assert_eq!(h.range.read(cx).value(), SliderValue::Range(80., 80.)));
}

#[gpui_kit::test]
fn disabled_slider_ignores_the_keyboard(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(child("locked", "thumb"), cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_ne!(window.find(child("locked", "thumb")).focused(), Some(true), "a disabled thumb takes no focus");
        window.press("right", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, cx| assert_eq!(h.locked.read(cx).value(), SliderValue::Single(60.)));
}

#[gpui_kit::test]
fn controls_line_up_with_their_label(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        // One 20px text line: the row is as tall as the label
        assert_eq!(window.find("check").bounds().size.height, px(20.));
        assert_eq!(window.find("switch").bounds().size.height, px(20.));
        assert_eq!(window.find("toggle").bounds().size.height, px(32.));
        assert_eq!(window.find(child("volume", "thumb")).bounds().size.width, px(16.));
    })
    .unwrap();
}

mod support;
