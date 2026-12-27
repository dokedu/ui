use super::fields::field;
use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Window, px};

pub const INFO: PageInfo = PageInfo {
    slug: "date-range-field",
    title: "Date range field",
    description: "Types a start and an end date in one field.",
    group: Group::DateTime,
    build: |_, cx| cx.new(DateRangeFieldPage::new).into(),
};

struct DateRangeFieldPage {
    range: Entity<DateState>,
    sizes: Entity<DateState>,
    small: Entity<DateState>,
    empty: Entity<DateState>,
    german: Entity<DateState>,
    field_range: Entity<DateState>,
    error: Entity<DateState>,
    disabled: Entity<DateState>,
}

impl DateRangeFieldPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let now = DateState::today();

        Self {
            range: cx.new(|_| DateState::range(Some((now, now + 6.days())))),
            sizes: cx.new(|_| DateState::range(Some((now, now + 6.days())))),
            small: cx.new(|_| DateState::range(Some((now, now + 6.days())))),
            empty: cx.new(|_| DateState::range(None)),
            german: cx.new(|_| DateState::range(Some((now, now + 6.days()))).german()),
            field_range: cx.new(|_| DateState::range(Some((now, now + 14.days())))),
            error: cx.new(|_| DateState::range(Some((now, now + 2.days())))),
            disabled: cx.new(|_| DateState::range(Some((now, now + 2.days())))),
        }
    }
}

impl Render for DateRangeFieldPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example()
                .child(Stack::column().w(px(288.)).child(DateField::new("date-range-field-range", &self.range))),
            Section::new("Sizes").child(
                Stack::column()
                    .w(px(288.))
                    .gap(Space::S3)
                    .child(DateField::new("date-range-field-sizes", &self.sizes))
                    .child(DateField::new("date-range-field-small", &self.small).size(Size::Sm)),
            ),
            Section::new("Empty")
                .child(Stack::column().w(px(288.)).child(DateField::new("date-range-field-empty", &self.empty))),
            Section::new("Locale")
                .child(Stack::column().w(px(288.)).child(DateField::new("date-range-field-german", &self.german))),
            Section::new("In a field").child(
                Stack::column()
                    .w(px(288.))
                    .gap(Space::S4)
                    .child(field(
                        "Billing period",
                        Some("Invoices cover these dates"),
                        None,
                        DateField::new("date-range-field-field-range", &self.field_range),
                    ))
                    .child(field(
                        "Leave",
                        None,
                        Some("The team has no one available then"),
                        DateField::new("date-range-field-error", &self.error),
                    ))
                    .child(field(
                        "Disabled",
                        None,
                        None,
                        DateField::new("date-range-field-disabled", &self.disabled).disabled(true),
                    )),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
