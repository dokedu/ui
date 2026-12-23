use super::fields::field;
use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Window, px};

pub const INFO: PageInfo = PageInfo {
    slug: "date-time-picker",
    title: "Date time picker",
    description: "A date and time field with a calendar.",
    group: Group::DateTime,
    build: |_, cx| cx.new(DateTimePickerPage::new).into(),
};

struct DateTimePickerPage {
    date_time: Entity<DateState>,
    sizes: Entity<DateState>,
    small: Entity<DateState>,
    twenty_four: Entity<DateState>,
    seconds: Entity<DateState>,
    bounded: Entity<DateState>,
    disabled: Entity<DateState>,
    field_date_time: Entity<DateState>,
    empty: Entity<DateState>,
}

impl DateTimePickerPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let now = DateState::today();
        let at = |hour, minute, second| Time::new(hour, minute, second, 0).unwrap();
        Self {
            date_time: cx.new(|_| DateState::date_time(Some(now), Some(at(9, 30, 0)))),
            sizes: cx.new(|_| DateState::date_time(Some(now), Some(at(9, 30, 0)))),
            small: cx.new(|_| DateState::date_time(Some(now), Some(at(9, 30, 0)))),
            twenty_four: cx.new(|_| DateState::date_time(Some(now), Some(at(17, 45, 0))).hour_cycle_24()),
            seconds: cx
                .new(|_| DateState::date_time(Some(now), Some(at(9, 30, 15))).granularity(TimeGranularity::Second)),
            bounded: cx.new(|_| DateState::date_time(Some(now), Some(at(10, 0, 0))).date_bounds(now, now + 14.days())),
            disabled: cx.new(|_| DateState::date_time(Some(now), Some(at(9, 30, 0)))),
            field_date_time: cx.new(|_| DateState::date_time(Some(now), Some(at(14, 0, 0)))),
            empty: cx.new(|_| DateState::date_time(None, None)),
        }
    }
}

impl Render for DateTimePickerPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(
                Stack::column()
                    .w(px(256.))
                    .child(DateField::new("date-time-picker-date-time", &self.date_time).picker()),
            ),
            Section::new("Sizes").child(
                Stack::column()
                    .w(px(256.))
                    .gap(Space::S3)
                    .child(DateField::new("date-time-picker-sizes", &self.sizes).picker())
                    .child(DateField::new("date-time-picker-small", &self.small).picker().size(Size::Sm)),
            ),
            Section::new("24-hour").child(
                Stack::column()
                    .w(px(256.))
                    .child(DateField::new("date-time-picker-twenty-four", &self.twenty_four).picker()),
            ),
            Section::new("Seconds").child(
                Stack::column().w(px(256.)).child(DateField::new("date-time-picker-seconds", &self.seconds).picker()),
            ),
            Section::new("Min and max").child(
                Stack::column().w(px(256.)).child(DateField::new("date-time-picker-bounded", &self.bounded).picker()),
            ),
            Section::new("Disabled").child(
                Stack::column()
                    .w(px(256.))
                    .child(DateField::new("date-time-picker-disabled", &self.disabled).picker().disabled(true)),
            ),
            Section::new("In a field").child(Stack::column().w(px(256.)).child(field(
                "Meeting",
                Some("Sent to the team as an invite"),
                None,
                DateField::new("date-time-picker-field-date-time", &self.field_date_time).picker(),
            ))),
            Section::new("Error").child(Stack::column().w(px(256.)).child(field(
                "Publish at",
                None,
                Some("Pick a time in the future"),
                DateField::new("date-time-picker-empty", &self.empty).picker(),
            ))),
        ];
        page(&INFO, sections, window, cx)
    }
}
