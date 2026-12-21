use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "radio-group",
    title: "Radio group",
    group: Group::Forms,
    description: "Pick one option from a short list. Arrow keys move between the items.",
    build: |_, cx| cx.new(|_| RadioGroupPage::default()).into(),
};

pub struct RadioGroupPage {
    role: SharedString,
    view: SharedString,
    plan: Option<SharedString>,
}

impl Default for RadioGroupPage {
    fn default() -> Self {
        Self { role: "member".into(), view: "list".into(), plan: None }
    }
}

impl Render for RadioGroupPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::new("Vertical").child(
                RadioGroup::new("vertical")
                    .item(RadioItem::new("member", "Member"))
                    .item(RadioItem::new("admin", "Admin"))
                    .item(RadioItem::new("owner", "Owner").disabled(true))
                    .value(self.role.clone())
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                        this.role = value.clone();
                        cx.notify();
                    })),
            ),
            Section::new("Horizontal").child(
                RadioGroup::new("horizontal")
                    .horizontal()
                    .item(RadioItem::new("list", "List"))
                    .item(RadioItem::new("board", "Board"))
                    .item(RadioItem::new("calendar", "Calendar").suffix("(beta)"))
                    .value(self.view.clone())
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                        this.view = value.clone();
                        cx.notify();
                    })),
            ),
            Section::new("Disabled group").child(
                RadioGroup::new("disabled")
                    .disabled(true)
                    .item(RadioItem::new("list", "List"))
                    .item(RadioItem::new("board", "Board"))
                    .value(SharedString::from("list")),
            ),
            Section::new("In a field").column().child(
                Stack::column().gap(Space::S4).w(px(288.)).child(
                    Field::new().label("Plan").description("You can change it later").error("Choose a plan").control(
                        RadioGroup::new("field-plan")
                            .item(RadioItem::new("team", "Team"))
                            .item(RadioItem::new("organization", "Organization"))
                            .value(self.plan.clone())
                            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                                this.plan = Some(value.clone());
                                cx.notify();
                            })),
                    ),
                ),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
