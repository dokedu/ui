use std::time::Duration;

use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "progress",
    title: "Progress",
    group: Group::Feedback,
    description: "How far a task has come.",
    build: |_, cx| cx.new(ProgressPage::new).into(),
};

pub struct ProgressPage {
    value: f32,
}

impl ProgressPage {
    fn new(cx: &mut Context<Self>) -> Self {
        // The live bar steps by 10 every 800ms and starts over at 100
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(800)).await;
                let alive = this.update(cx, |this, cx| {
                    this.value = if this.value >= 100. { 0. } else { this.value + 10. };
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
        Self { value: 10. }
    }
}

impl Render for ProgressPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(Progress::new("upload").value(60.).label("Uploading files")),
            Section::new("Live").child(Progress::new("live").value(self.value).label("Uploading files")),
            Section::new("Tones").child(Stack::column().w_full().gap(Space::S3).children(Tone::ALL.map(|tone| {
                Progress::new(SharedString::from(format!("tone-{}", tone.name())))
                    .tone(tone)
                    .value(60.)
                    .label(format!("Tone {}", tone.name()))
            }))),
            Section::new("Sizes").child(Stack::column().w_full().gap(Space::S3).children(Size::CONTROLS.map(|size| {
                Progress::new(SharedString::from(format!("size-{}", size.name())))
                    .size(size)
                    .value(40.)
                    .label(format!("Size {}", size.name()))
            }))),
            Section::new("Indeterminate").child(Progress::new("indeterminate").label("Preparing export")),
        ];
        page(&INFO, sections, window, cx)
    }
}
