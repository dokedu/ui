use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "button-group",
    title: "Button group",
    group: Group::Actions,
    description: "Related buttons joined into one row; only the outer corners stay round.",
    build: |_, cx| cx.new(|_| ButtonGroupPage { align: 0 }).into(),
};

pub struct ButtonGroupPage {
    align: usize,
}

impl Render for ButtonGroupPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut alignment = ButtonGroup::new("group-align");
        for (ix, label) in ["Left", "Center", "Right"].into_iter().enumerate() {
            alignment = alignment.button(
                Button::new(SharedString::from(format!("align-{ix}")), label).selected(self.align == ix).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.align = ix;
                        cx.notify();
                    }),
                ),
            );
        }
        let sections = vec![
            Section::new("Outline").child(alignment),
            Section::new("Icons").child(
                ButtonGroup::new("group-page")
                    .button(Button::icon("group-previous", ChevronDirection::Left, "Previous"))
                    .button(Button::icon("group-next", ChevronDirection::Right, "Next")),
            ),
            Section::new("Split action").description("A main action with a menu of related ones.").child(
                ButtonGroup::new("group-invite")
                    .button(Button::new("group-invite-main", "Invite").variant(Variant::Solid))
                    .dropdown(
                        Dropdown::new(
                            "group-invite-menu",
                            Button::icon("group-invite-more", ChevronDirection::Down, "More invite options")
                                .variant(Variant::Solid),
                        )
                        .align_end()
                        .item(MenuItem::new("group-invite-link", "Copy invite link").leading(Icon::Link))
                        .item(MenuItem::new("group-invite-email", "Invite by email").leading(Icon::Mail)),
                    ),
            ),
            Section::new("Sizes").children(Size::CONTROLS.map(|size| {
                ButtonGroup::new(SharedString::from(format!("group-size-{}", size.name())))
                    .button(Button::new(SharedString::from(format!("day-{}", size.name())), "Day").size(size))
                    .button(Button::new(SharedString::from(format!("week-{}", size.name())), "Week").size(size))
                    .button(Button::new(SharedString::from(format!("month-{}", size.name())), "Month").size(size))
            })),
        ];
        page(&INFO, sections, window, cx)
    }
}
