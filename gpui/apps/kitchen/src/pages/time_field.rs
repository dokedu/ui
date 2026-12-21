use super::fields::field;
use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Window, px};

pub const INFO: PageInfo = PageInfo {
    slug: "time-field",
    title: "Time field",
    description: "Types a time segment by segment.",
    group: Group::DateTime,
    build: |_, cx| cx.new(TimeFieldPage::new).into(),
};

struct TimeFieldPage {
    time: Entity<DateState>,
    sizes: Entity<DateState>,
    small: Entity<DateState>,
    empty: Entity<DateState>,
    twenty_four: Entity<DateState>,
    seconds: Entity<DateState>,
    hours: Entity<DateState>,
    bounded: Entity<DateState>,
    field_time: Entity<DateState>,
    error: Entity<DateState>,
    disabled: Entity<DateState>,
}

impl TimeFieldPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let at = |hour, minute, second| Time::new(hour, minute, second, 0).unwrap();
        Self {
            time: cx.new(|_| DateState::time(Some(at(9, 30, 0)))),
            sizes: cx.new(|_| DateState::time(Some(at(9, 30, 0)))),
            small: cx.new(|_| DateState::time(Some(at(9, 30, 0)))),
            empty: cx.new(|_| DateState::time(None)),
            twenty_four: cx.new(|_| DateState::time(Some(at(17, 45, 0))).hour_cycle_24()),
            seconds: cx.new(|_| DateState::time(Some(at(9, 30, 15))).granularity(TimeGranularity::Second)),
            hours: cx.new(|_| DateState::time(Some(at(14, 0, 0))).granularity(TimeGranularity::Hour)),
            bounded: cx.new(|_| DateState::time(Some(at(10, 0, 0))).time_bounds(at(9, 0, 0), at(17, 0, 0))),
            field_time: cx.new(|_| DateState::time(Some(at(8, 0, 0)))),
            error: cx.new(|_| DateState::time(Some(at(11, 0, 0)))),
            disabled: cx.new(|_| DateState::time(Some(at(12, 0, 0)))),
        }
    }
}

impl Render for TimeFieldPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(Stack::column().w(px(160.)).child(DateField::new("time-field-time", &self.time))),
            Section::new("Sizes").child(
                Stack::column()
                    .w(px(160.))
                    .gap(Space::S3)
                    .child(DateField::new("time-field-sizes", &self.sizes))
                    .child(DateField::new("time-field-small", &self.small).size(Size::Sm)),
            ),
            Section::new("Empty")
                .child(Stack::column().w(px(160.)).child(DateField::new("time-field-empty", &self.empty))),
            Section::new("24-hour")
                .child(Stack::column().w(px(160.)).child(DateField::new("time-field-twenty-four", &self.twenty_four))),
            Section::new("Granularity").child(
                Stack::column()
                    .w(px(160.))
                    .gap(Space::S3)
                    .child(DateField::new("time-field-seconds", &self.seconds))
                    .child(DateField::new("time-field-hours", &self.hours)),
            ),
            Section::new("Min and max")
                .child(Stack::column().w(px(160.)).child(DateField::new("time-field-bounded", &self.bounded))),
            Section::new("In a field").child(
                Stack::column()
                    .w(px(224.))
                    .gap(Space::S4)
                    .child(field(
                        "Daily summary",
                        Some("Sent to the team at this time"),
                        None,
                        DateField::new("time-field-field-time", &self.field_time),
                    ))
                    .child(field(
                        "Meeting",
                        None,
                        Some("The room is booked then"),
                        DateField::new("time-field-error", &self.error),
                    ))
                    .child(field(
                        "Disabled",
                        None,
                        None,
                        DateField::new("time-field-disabled", &self.disabled).disabled(true),
                    )),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
