use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "range-calendar",
    title: "Range calendar",
    description: "A month grid to pick a start and an end date from.",
    group: Group::DateTime,
    build: |_, cx| cx.new(RangeCalendarPage::new).into(),
};

struct RangeCalendarPage {
    range: Entity<DateState>,
    two_months: Entity<DateState>,
    bounded: Entity<DateState>,
    weekdays: Entity<DateState>,
    disabled: Entity<DateState>,
}

impl RangeCalendarPage {
    fn new(cx: &mut Context<Self>) -> Self {
        let now = DateState::today();

        Self {
            range: cx.new(|_| DateState::range(Some((now, now + 9.days())))),
            two_months: cx.new(|_| DateState::range(Some((now, now + 21.days()))).two_months()),
            bounded: cx.new(|_| DateState::range(None).date_bounds(now, now + 1.month())),
            weekdays: cx.new(|_| {
                DateState::range(None).unavailable(|date| matches!(date.weekday().to_sunday_zero_offset(), 0 | 6))
            }),
            disabled: cx.new(|_| DateState::range(Some((now, now + 4.days())))),
        }
    }
}

impl Render for RangeCalendarPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(
                Surface::material(Material::Small)
                    .radius(Radius::Xl)
                    .p(Space::S3)
                    .child(Calendar::new("range-calendar-range", &self.range)),
            ),
            Section::new("Two months").child(
                Surface::material(Material::Small)
                    .radius(Radius::Xl)
                    .p(Space::S3)
                    .child(Calendar::new("range-calendar-two-months", &self.two_months)),
            ),
            Section::new("Min and max").child(
                Surface::material(Material::Small)
                    .radius(Radius::Xl)
                    .p(Space::S3)
                    .child(Calendar::new("range-calendar-bounded", &self.bounded)),
            ),
            Section::new("Unavailable dates").child(
                Surface::material(Material::Small)
                    .radius(Radius::Xl)
                    .p(Space::S3)
                    .child(Calendar::new("range-calendar-weekdays", &self.weekdays)),
            ),
            Section::new("Disabled").child(
                Surface::material(Material::Small)
                    .radius(Radius::Xl)
                    .p(Space::S3)
                    .child(Calendar::new("range-calendar-disabled", &self.disabled).disabled(true)),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
