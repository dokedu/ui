use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "slider",
    title: "Slider",
    group: Group::Forms,
    description: "Picks a number, or a range, by dragging along a track.",
    build: |_, cx| cx.new(SliderPage::new).into(),
};

pub struct SliderPage {
    example: Entity<SliderState>,
    volume: Entity<SliderState>,
    small_volume: Entity<SliderState>,
    range: Entity<SliderState>,
    disabled: Entity<SliderState>,
    seats: Entity<SliderState>,
    budget: Entity<SliderState>,
}

impl SliderPage {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            example: cx.new(|_| SliderState::new().default_value(40.)),
            volume: cx.new(|_| SliderState::new().default_value(40.)),
            small_volume: cx.new(|_| SliderState::new().default_value(40.)),
            range: cx.new(|_| SliderState::new().step(5.).default_value((20., 80.))),
            disabled: cx.new(|_| SliderState::new().default_value(60.)),
            seats: cx.new(|_| SliderState::new().max(50.).default_value(40.)),
            budget: cx.new(|_| SliderState::new().default_value((20., 80.))),
        }
    }
}

impl Render for SliderPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(
                Stack::column().w(px(288.)).child(Slider::new("example", &self.example).accessibility_label("Volume")),
            ),
            Section::new("Sizes").column().child(
                Stack::column()
                    .gap(Space::S4)
                    .w(px(288.))
                    .child(Slider::new("volume", &self.volume).accessibility_label("Volume"))
                    .child(
                        Slider::new("small-volume", &self.small_volume).size(Size::Sm).accessibility_label("Volume"),
                    ),
            ),
            Section::new("Range").column().child(
                Stack::column().w(px(288.)).child(Slider::new("range", &self.range).accessibility_label("Range")),
            ),
            Section::new("Disabled").column().child(
                Stack::column()
                    .w(px(288.))
                    .child(Slider::new("disabled", &self.disabled).disabled(true).accessibility_label("Disabled")),
            ),
            Section::new("In a field").column().child(
                Stack::column()
                    .gap(Space::S4)
                    .w(px(288.))
                    .child(
                        Field::new()
                            .label("Seats")
                            .description("How many people the team can add")
                            .control(Slider::new("seats", &self.seats)),
                    )
                    .child(
                        Field::new()
                            .label("Budget")
                            .error("Pick a narrower range")
                            .control(Slider::new("budget", &self.budget)),
                    ),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
