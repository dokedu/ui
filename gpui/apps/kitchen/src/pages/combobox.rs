use dokedu_ui::prelude::*;
use gpui_kit::{App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window, px};

use super::fields::field;
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "combobox",
    title: "Combobox",
    group: Group::Forms,
    description: "A select with a search, for long lists. Picks one value or several.",
    build: |_, cx| cx.new(|_| ComboboxPage::new()).into(),
};

const COUNTRIES: [&str; 14] = [
    "Austria",
    "Belgium",
    "Denmark",
    "Finland",
    "France",
    "Germany",
    "Ireland",
    "Italy",
    "Netherlands",
    "Norway",
    "Portugal",
    "Spain",
    "Sweden",
    "Switzerland",
];

const PEOPLE: [(&str, &str, &str); 4] = [
    ("ada", "Ada Lovelace", "Engineering"),
    ("grace", "Grace Hopper", "Engineering"),
    ("alan", "Alan Turing", "Research"),
    ("katherine", "Katherine Johnson", "Research"),
];

fn countries() -> impl Iterator<Item = SelectOption> {
    COUNTRIES.iter().map(|name| SelectOption::new(name.to_lowercase(), *name))
}

pub struct ComboboxPage {
    country: Vec<SharedString>,
    small_country: Vec<SharedString>,
    picked: Vec<SharedString>,
    members: Vec<SharedString>,
    field_country: Vec<SharedString>,
    empty: Vec<SharedString>,
    assignee: Vec<SharedString>,
}

impl ComboboxPage {
    fn new() -> Self {
        let germany = || vec![SharedString::from("germany")];
        Self {
            country: germany(),
            small_country: germany(),
            picked: vec!["denmark".into(), "norway".into()],
            members: vec!["ada".into()],
            field_country: germany(),
            empty: Vec::new(),
            assignee: vec!["grace".into()],
        }
    }
}

/// Writes a combobox's values back into one of the page's fields.
fn update(
    cx: &mut Context<ComboboxPage>,
    slot: fn(&mut ComboboxPage) -> &mut Vec<SharedString>,
) -> impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static {
    let this = cx.entity().downgrade();
    move |values, _, cx| {
        _ = this.update(cx, |this, cx| {
            *slot(this) = values.clone();
            cx.notify();
        });
    }
}

impl Render for ComboboxPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut people = Combobox::new("members")
            .multiple(true)
            .leading(Icon::Users)
            .placeholder("Add members")
            .search_placeholder("Search people…")
            .value_text(|values| format!("{} selected", values.len()).into());
        for team in ["Engineering", "Research"] {
            people = people
                .label(team)
                .options(PEOPLE.iter().filter(|p| p.2 == team).map(|(id, name, _)| SelectOption::new(*id, *name)));
        }

        let assignee_name =
            self.assignee.first().and_then(|id| PEOPLE.iter().find(|p| p.0 == id.as_ref())).map_or("", |p| p.1);
        let assignee = Combobox::new("assignee")
            // `KITCHEN_OPEN=combobox-footer` starts with this menu open, for screenshots
            .default_open(std::env::var("KITCHEN_OPEN").as_deref() == Ok("combobox-footer"))
            .trigger(
                Button::new("assignee-trigger", assignee_name)
                    .variant(Variant::Ghost)
                    .leading(Avatar::new(assignee_name))
                    .trailing(ChevronDirection::Down),
            )
            .search_placeholder("Search people…")
            .options(
                PEOPLE.iter().map(|(id, name, _)| SelectOption::new(*id, *name).leading_avatar(Avatar::new(*name))),
            )
            .action(ComboboxAction::new("Invite people").leading(Icon::Plus))
            .values(self.assignee.clone())
            .on_change(update(cx, |p| &mut p.assignee));

        let sections = vec![
            Section::new("Sizes").column().child(
                Stack::column()
                    .gap(Space::S3)
                    .w(px(288.))
                    .child(
                        Combobox::new("country")
                            // `KITCHEN_OPEN=combobox` starts with this menu open, for screenshots
                            .default_open(std::env::var("KITCHEN_OPEN").as_deref() == Ok("combobox"))
                            .options(countries())
                            .values(self.country.clone())
                            .on_change(update(cx, |p| &mut p.country)),
                    )
                    .child(
                        Combobox::new("small-country")
                            .options(countries())
                            .values(self.small_country.clone())
                            .size(Size::Sm)
                            .on_change(update(cx, |p| &mut p.small_country)),
                    ),
            ),
            Section::new("Multiple")
                .description("Stays open while picking; the trigger lists the choices")
                .column()
                .child(
                    Combobox::new("picked")
                        .multiple(true)
                        .options(countries())
                        .values(self.picked.clone())
                        .placeholder("Choose countries")
                        .on_change(update(cx, |p| &mut p.picked))
                        .w(px(288.)),
                ),
            Section::new("Groups and custom trigger text")
                .description("Labels and options added in order, trigger text via value_text")
                .column()
                .child(people.values(self.members.clone()).on_change(update(cx, |p| &mut p.members)).w(px(288.))),
            Section::new("In a field").column().child(
                Stack::column()
                    .gap(Space::S4)
                    .w(px(288.))
                    .child(field(
                        "Country",
                        Some("Where the organization is registered"),
                        None,
                        Combobox::new("field-country")
                            .options(countries())
                            .values(self.field_country.clone())
                            .on_change(update(cx, |p| &mut p.field_country)),
                    ))
                    .child(field(
                        "Country",
                        None,
                        Some("Choose a country"),
                        Combobox::new("field-empty")
                            .options(countries())
                            .values(self.empty.clone())
                            .placeholder("Choose a country")
                            .invalid(true)
                            .on_change(update(cx, |p| &mut p.empty)),
                    ))
                    .child(field(
                        "Disabled",
                        None,
                        None,
                        Combobox::new("disabled-country").options(countries()).value(Some("germany")).disabled(true),
                    )),
            ),
            Section::new("Custom trigger and footer")
                .description("Your own trigger via trigger; actions in the footer stay while searching")
                .child(assignee),
        ];
        page(&INFO, sections, window, cx)
    }
}
