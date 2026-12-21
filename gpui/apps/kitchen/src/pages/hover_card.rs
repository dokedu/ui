use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "hover-card",
    title: "Hover card",
    group: Group::Overlays,
    description: "A preview that opens while hovering a link. Mouse only, so keep it optional.",
    build: |_, cx| cx.new(|_| HoverCardPage).into(),
};

pub struct HoverCardPage;

impl Render for HoverCardPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // `KITCHEN_OPEN=hover-card` starts with the team preview open, for screenshots
        let shown = std::env::var("KITCHEN_OPEN").as_deref() == Ok("hover-card");
        let team = HoverCard::new("team-card", HoverCardLink::new("team-link", "design team")).child(
            Stack::row().gap(Space::S3).align(Align::Start).child(IconSquare::new(Icon::Users)).child(
                Stack::column()
                    .gap(Space::S0_5)
                    .min_w_0()
                    .child(Text::new("Design team").weight(Weight::Medium).color(Fg::Strong))
                    .child(Text::new("12 members, part of the organization since March.").color(Fg::Subtle)),
            ),
        );
        let team = if shown { team.open(true) } else { team };
        let sections = vec![
            Section::new("Team preview").child(
                Stack::row()
                    .gap(Space::S1)
                    .wrap()
                    .child(Text::new("Files are shared with the").color(Fg::Subtle))
                    .child(team)
                    .child(Text::new("and everyone in the workspace.").color(Fg::Subtle)),
            ),
            Section::new("Placement").child(
                HoverCard::new("right-card", HoverCardLink::new("right-link", "On the right"))
                    .side(Side::Right)
                    .align(SideAlign::Center)
                    .width(px(224.))
                    .child(Text::new("Opens beside the link.").color(Fg::Subtle)),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
