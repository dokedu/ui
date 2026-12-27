use super::fields::field;
use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Window, px};

pub const INFO: PageInfo = PageInfo {
    slug: "date-range-picker",
    title: "Date range picker",
    description: "A date range field with a calendar.",
    group: Group::DateTime,
    build: |_, cx| cx.new(DateRangePickerPage::new).into(),
};

struct DateRangePickerPage {
    range: Entity<DateState>,
    sizes: Entity<DateState>,
    small: Entity<DateState>,
    empty: Entity<DateState>,
    two_months: Entity<DateState>,
    bounded: Entity<DateState>,
    weekdays: Entity<DateState>,
    field_range: Entity<DateState>,
    error: Entity<DateState>,
    disabled: Entity<DateState>,
}

impl DateRangePickerPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let now = DateState::today();

        Self {
            range: cx.new(|_| DateState::range(Some((now, now + 6.days())))),
            sizes: cx.new(|_| DateState::range(Some((now, now + 6.days())))),
            small: cx.new(|_| DateState::range(Some((now, now + 6.days())))),
            empty: cx.new(|_| DateState::range(None)),
            two_months: cx.new(|_| DateState::range(Some((now, now + 21.days()))).two_months()),
            bounded: cx.new(|_| DateState::range(None).date_bounds(now, now + 1.month())),
            weekdays: cx.new(|_| {
                DateState::range(None).unavailable(|date| matches!(date.weekday().to_sunday_zero_offset(), 0 | 6))
            }),
            field_range: cx.new(|_| DateState::range(Some((now, now + 6.days())))),
            error: cx.new(|_| DateState::range(Some((now, now + 6.days())))),
            disabled: cx.new(|_| DateState::range(Some((now, now + 6.days())))),
        }
    }
}

impl Render for DateRangePickerPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(
                Stack::column().w(px(288.)).child(DateField::new("date-range-picker-range", &self.range).picker()),
            ),
            Section::new("Sizes").child(
                Stack::column()
                    .w(px(288.))
                    .gap(Space::S3)
                    .child(DateField::new("date-range-picker-sizes", &self.sizes).picker())
                    .child(DateField::new("date-range-picker-small", &self.small).picker().size(Size::Sm)),
            ),
            Section::new("Empty").child(
                Stack::column().w(px(288.)).child(DateField::new("date-range-picker-empty", &self.empty).picker()),
            ),
            Section::new("Two months").child(
                Stack::column()
                    .w(px(288.))
                    .child(DateField::new("date-range-picker-two-months", &self.two_months).picker()),
            ),
            Section::new("Min and max").child(
                Stack::column().w(px(288.)).child(DateField::new("date-range-picker-bounded", &self.bounded).picker()),
            ),
            Section::new("Unavailable dates").child(
                Stack::column()
                    .w(px(288.))
                    .child(DateField::new("date-range-picker-weekdays", &self.weekdays).picker()),
            ),
            Section::new("In a field").child(
                Stack::column()
                    .w(px(288.))
                    .gap(Space::S4)
                    .child(field(
                        "Billing period",
                        Some("Invoices cover these dates"),
                        None,
                        DateField::new("date-range-picker-field-range", &self.field_range).picker(),
                    ))
                    .child(field(
                        "Leave",
                        None,
                        Some("The team has no one available then"),
                        DateField::new("date-range-picker-error", &self.error).picker(),
                    ))
                    .child(field(
                        "Disabled",
                        None,
                        None,
                        DateField::new("date-range-picker-disabled", &self.disabled).picker().disabled(true),
                    )),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
