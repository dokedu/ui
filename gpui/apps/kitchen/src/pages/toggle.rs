use dokedu_ui::prelude::*;
use gpui_kit::{App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "toggle",
    title: "Toggle",
    group: Group::Actions,
    description: "A button that stays pressed until it's clicked again.",
    build: |_, cx| cx.new(|_| TogglePage::default()).into(),
};

/// Pressed states per size: starred, pinned, icon-only starred.
pub struct TogglePage {
    pinned: bool,
    md: [bool; 3],
    sm: [bool; 3],
}

impl Default for TogglePage {
    fn default() -> Self {
        Self { pinned: false, md: [true, false, true], sm: [true, false, true] }
    }
}

fn star(pressed: bool) -> Icon {
    if pressed { Icon::StarFilled } else { Icon::Star }
}

fn set_pressed(
    size: Size,
    ix: usize,
    cx: &mut Context<TogglePage>,
) -> impl Fn(&bool, &mut Window, &mut App) + 'static + use<> {
    let page = cx.entity().downgrade();
    move |value: &bool, _: &mut Window, cx: &mut App| {
        _ = page.update(cx, |this, cx| {
            if size == Size::Sm {
                this.sm[ix] = *value;
            } else {
                this.md[ix] = *value;
            }
            cx.notify();
        });
    }
}

impl Render for TogglePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sections: Vec<Section> = [Size::Md, Size::Sm]
            .into_iter()
            .map(|size| {
                let pressed = if size == Size::Sm { self.sm } else { self.md };
                let id = |name: &str| SharedString::from(format!("{}-{name}", size.name()));
                Section::new(if size == Size::Sm { "Small" } else { "Medium" })
                    .child(
                        Toggle::new(id("starred"), "Starred")
                            .size(size)
                            .leading(star(pressed[0]))
                            .pressed(pressed[0])
                            .on_change(set_pressed(size, 0, cx)),
                    )
                    .child(
                        Toggle::new(id("pinned"), "Pinned")
                            .size(size)
                            .pressed(pressed[1])
                            .on_change(set_pressed(size, 1, cx)),
                    )
                    .child(
                        Toggle::icon(id("star"), star(pressed[2]), "Star")
                            .size(size)
                            .pressed(pressed[2])
                            .on_change(set_pressed(size, 2, cx)),
                    )
            })
            .collect();
        sections.insert(
            0,
            Section::example().child(Toggle::new("pinned", "Pinned").pressed(self.pinned).on_change(cx.listener(
                |this, value: &bool, _, cx| {
                    this.pinned = *value;
                    cx.notify();
                },
            ))),
        );
        sections.push(
            Section::new("States")
                .child(Toggle::new("state-disabled", "Disabled").disabled(true))
                .child(Toggle::new("state-pressed-disabled", "Pressed and disabled").pressed(true).disabled(true)),
        );
        page(&INFO, sections, window, cx)
    }
}
