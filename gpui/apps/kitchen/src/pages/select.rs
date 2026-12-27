use dokedu_ui::prelude::*;
use gpui_kit::{App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window, px};

use super::fields::field;
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "select",
    title: "Select",
    group: Group::Forms,
    description: "Picks one value from a short list.",
    build: |_, cx| cx.new(|_| SelectPage::new()).into(),
};

fn roles() -> Vec<SelectOption> {
    vec![
        SelectOption::new("owner", "Owner"),
        SelectOption::new("admin", "Admin"),
        SelectOption::new("member", "Member"),
        SelectOption::new("guest", "Guest").disabled(true),
    ]
}

pub struct SelectPage {
    example: Option<SharedString>,
    role: Option<SharedString>,
    small_role: Option<SharedString>,
    empty: Option<SharedString>,
    team: Option<SharedString>,
    field_role: Option<SharedString>,
    field_empty: Option<SharedString>,
}

impl SelectPage {
    fn new() -> Self {
        let member = || Some(SharedString::from("member"));
        Self {
            example: member(),
            role: member(),
            small_role: member(),
            empty: None,
            team: Some("design".into()),
            field_role: member(),
            field_empty: None,
        }
    }
}

/// Writes a select's pick back into one of the page's fields.
fn update(
    cx: &mut Context<SelectPage>,
    slot: fn(&mut SelectPage) -> &mut Option<SharedString>,
) -> impl Fn(&SharedString, &mut Window, &mut App) + 'static {
    let this = cx.entity().downgrade();
    move |value, _, cx| {
        _ = this.update(cx, |this, cx| {
            *slot(this) = Some(value.clone());
            cx.notify();
        });
    }
}

impl Render for SelectPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(
                Select::new("example")
                    .options(roles())
                    .value(self.example.clone())
                    .on_change(update(cx, |p| &mut p.example))
                    .w(px(288.)),
            ),
            Section::new("Sizes").column().child(
                Stack::column()
                    .gap(Space::S3)
                    .w(px(288.))
                    .child(
                        Select::new("role")
                            .options(roles())
                            .value(self.role.clone())
                            .on_change(update(cx, |p| &mut p.role)),
                    )
                    .child(
                        Select::new("small-role")
                            .options(roles())
                            .value(self.small_role.clone())
                            .size(Size::Sm)
                            .on_change(update(cx, |p| &mut p.small_role)),
                    ),
            ),
            Section::new("Placeholder").column().child(
                Select::new("empty-role")
                    .options(roles())
                    .value(self.empty.clone())
                    .placeholder("Choose a role")
                    .on_change(update(cx, |p| &mut p.empty))
                    .w(px(288.)),
            ),
            Section::new("Groups and icons").column().child(
                Select::new("team")
                    // `KITCHEN_OPEN=select` starts with this menu open, for screenshots
                    .default_open(std::env::var("KITCHEN_OPEN").as_deref() == Ok("select"))
                    .leading(Icon::Users)
                    .label("Product")
                    .option(SelectOption::new("design", "Design"))
                    .option(SelectOption::new("engineering", "Engineering"))
                    .option(SelectOption::new("research", "Research").disabled(true))
                    .separator()
                    .label("Operations")
                    .option(SelectOption::new("support", "Support").leading(Icon::Inbox))
                    .option(SelectOption::new("finance", "Finance").leading(Icon::Globe))
                    .value(self.team.clone())
                    .on_change(update(cx, |p| &mut p.team))
                    .w(px(288.)),
            ),
            Section::new("In a field").column().child(
                Stack::column()
                    .gap(Space::S4)
                    .w(px(288.))
                    .child(field(
                        "Role",
                        Some("What they can change in the workspace"),
                        None,
                        Select::new("field-role")
                            .options(roles())
                            .value(self.field_role.clone())
                            .on_change(update(cx, |p| &mut p.field_role)),
                    ))
                    .child(field(
                        "Role",
                        None,
                        Some("Choose a role"),
                        Select::new("field-empty")
                            .options(roles())
                            .value(self.field_empty.clone())
                            .placeholder("Choose a role")
                            .invalid(true)
                            .on_change(update(cx, |p| &mut p.field_empty)),
                    ))
                    .child(field(
                        "Disabled",
                        None,
                        None,
                        Select::new("disabled-role").options(roles()).value(Some("member")).disabled(true),
                    )),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
