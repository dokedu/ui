use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "calendar",
    title: "Calendar",
    description: "A month grid to pick one date from.",
    group: Group::DateTime,
    build: |_, cx| cx.new(CalendarPage::new).into(),
};

struct CalendarPage {
    date: Entity<DateState>,
    two_months: Entity<DateState>,
    bounded: Entity<DateState>,
    weekday: Entity<DateState>,
    monday: Entity<DateState>,
    german: Entity<DateState>,
    disabled: Entity<DateState>,
}

impl CalendarPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let now = DateState::today();

        Self {
            date: cx.new(|_| DateState::date(Some(now))),
            two_months: cx.new(|_| DateState::date(Some(now)).two_months()),
            bounded: cx.new(|_| DateState::date(Some(now)).date_bounds(now, now + 14.days())),
            weekday: cx.new(|_| {
                DateState::date(None).unavailable(|date| matches!(date.weekday().to_sunday_zero_offset(), 0 | 6))
            }),
            monday: cx.new(|_| DateState::date(Some(now)).monday_first()),
            german: cx.new(|_| DateState::date(Some(now)).german()),
            disabled: cx.new(|_| DateState::date(Some(now))),
        }
    }
}

impl Render for CalendarPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(
                Surface::material(Material::Small)
                    .radius(Radius::Xl)
                    .p(Space::S3)
                    .child(Calendar::new("calendar-date", &self.date)),
            ),
            Section::new("Two months").child(
                Surface::material(Material::Small)
                    .radius(Radius::Xl)
                    .p(Space::S3)
                    .child(Calendar::new("calendar-two-months", &self.two_months)),
            ),
            Section::new("Min and max").child(
                Surface::material(Material::Small)
                    .radius(Radius::Xl)
                    .p(Space::S3)
                    .child(Calendar::new("calendar-bounded", &self.bounded)),
            ),
            Section::new("Unavailable dates").child(
                Surface::material(Material::Small)
                    .radius(Radius::Xl)
                    .p(Space::S3)
                    .child(Calendar::new("calendar-weekday", &self.weekday)),
            ),
            Section::new("Week start and locale").child(
                Stack::row()
                    .wrap()
                    .gap(Space::S4)
                    .child(
                        Surface::material(Material::Small)
                            .radius(Radius::Xl)
                            .p(Space::S3)
                            .child(Calendar::new("calendar-monday", &self.monday)),
                    )
                    .child(
                        Surface::material(Material::Small)
                            .radius(Radius::Xl)
                            .p(Space::S3)
                            .child(Calendar::new("calendar-german", &self.german)),
                    ),
            ),
            Section::new("Disabled").child(
                Surface::material(Material::Small)
                    .radius(Radius::Xl)
                    .p(Space::S3)
                    .child(Calendar::new("calendar-disabled", &self.disabled).disabled(true)),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
