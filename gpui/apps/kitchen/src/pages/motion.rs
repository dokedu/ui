//! Easing curves, after Dokedu's motion page. Hover a row to play its preview.

use dokedu_ui::prelude::*;
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString, Window,
};

use super::typography::{TokenRow, divided, prose};
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "motion",
    title: "Motion",
    group: Group::Foundations,
    description: "Easing curves.",
    build: |_, cx| cx.new(|_| MotionPage { hovered: None }).into(),
};

/// The row under the pointer plays its preview, like Dokedu's `group-hover`.
pub struct MotionPage {
    hovered: Option<Easing>,
}

fn control_points(easing: Easing) -> &'static str {
    match easing {
        Easing::OutQuad => "cubic-bezier(0.25, 0.46, 0.45, 0.94)",
        Easing::OutCubic => "cubic-bezier(0.215, 0.61, 0.355, 1)",
        Easing::OutQuart => "cubic-bezier(0.165, 0.84, 0.44, 1)",
        Easing::OutQuint => "cubic-bezier(0.23, 1, 0.32, 1)",
        Easing::OutExpo => "cubic-bezier(0.19, 1, 0.22, 1)",
        Easing::OutCirc => "cubic-bezier(0.075, 0.82, 0.165, 1)",
        Easing::InQuad => "cubic-bezier(0.55, 0.085, 0.68, 0.53)",
        Easing::InCubic => "cubic-bezier(0.55, 0.055, 0.675, 0.19)",
        Easing::InQuart => "cubic-bezier(0.895, 0.03, 0.685, 0.22)",
        Easing::InQuint => "cubic-bezier(0.755, 0.05, 0.855, 0.06)",
        Easing::InExpo => "cubic-bezier(0.95, 0.05, 0.795, 0.035)",
        Easing::InCirc => "cubic-bezier(0.6, 0.04, 0.98, 0.335)",
        Easing::InOutQuad => "cubic-bezier(0.455, 0.03, 0.515, 0.955)",
        Easing::InOutCubic => "cubic-bezier(0.645, 0.045, 0.355, 1)",
        Easing::InOutQuart => "cubic-bezier(0.77, 0, 0.175, 1)",
        Easing::InOutQuint => "cubic-bezier(0.86, 0, 0.07, 1)",
        Easing::InOutExpo => "cubic-bezier(1, 0, 0, 1)",
        Easing::InOutCirc => "cubic-bezier(0.785, 0.135, 0.15, 0.86)",
    }
}

fn rows(easings: [Easing; 6], hovered: Option<Easing>, view: &Entity<MotionPage>) -> impl IntoElement {
    divided(easings.map(|easing| -> AnyElement {
        let view = view.clone();
        Stack::column()
            .w_full()
            .on_hover(SharedString::from(format!("row-{}", easing.name())), move |over, _, cx| {
                view.update(cx, |this, cx| {
                    let next = if *over { Some(easing) } else { this.hovered.filter(|h| *h != easing) };
                    if this.hovered != next {
                        this.hovered = next;
                        cx.notify();
                    }
                })
            })
            .child(TokenRow::new(easing.name()).value(control_points(easing)).preview(
                EasingPreview::new(SharedString::from(easing.name()), easing).playing(hovered == Some(easing)).w_full(),
            ))
            .into_any_element()
    }))
}

impl Render for MotionPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let groups = [
            ("Ease-out", "Elements entering or responding to the user. The default for UI.", Easing::OUT),
            ("Ease-in", "Elements leaving the screen. Feels sluggish for anything else.", Easing::IN),
            ("Ease-in-out", "Elements already on screen that move or morph.", Easing::IN_OUT),
        ];
        let mut sections = vec![Section::intro().child(prose(
            "Motion is short and purposeful: hover surfaces respond instantly, presses and floating panels use brief transitions. Hover a row to play its preview.",
        ))];
        sections.extend(groups.into_iter().map(|(title, description, easings)| {
            Section::new(title).plain().child(prose(description)).child(rows(easings, self.hovered, &view))
        }));
        page(&INFO, sections, window, cx)
    }
}
