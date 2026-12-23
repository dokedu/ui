use dokedu_ui::prelude::*;
use gpui_kit::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window,
    prelude::FluentBuilder as _,
};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "tabs",
    title: "Tabs",
    group: Group::Navigation,
    description: "Switches between panels in place.",
    build: |_, cx| cx.new(|_| TabsPage::default()).into(),
};

#[derive(Default)]
pub struct TabsPage {
    // Intro, three variants, three static lists, then three lists for each size.
    selected: [usize; 13],
}
const PANELS: [&str; 3] =
    ["Everyone in the workspace.", "Invitations waiting for an answer.", "Name, icon and defaults."];

impl Render for TabsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = |slot: usize, variant: TabsVariant, size: Size, animated: bool, details: bool| {
            let tabs = Tabs::new(SharedString::from(format!("tabs-{slot}")))
                .variant(variant)
                .size(size)
                .animated(animated)
                .tab(if details || !animated {TabItem::new("Members").leading(Icon::Users)} else {TabItem::new("Members")})
                .tab(if details {TabItem::new("Invites").trailing("3")} else {TabItem::new("Invites")})
                .tab(TabItem::new(if animated { "Settings" } else { "Workspace settings" }))
                .when(details, |t| t.tab(TabItem::new("Billing").disabled(true)))
                .selected(self.selected[slot])
                .on_change(cx.listener(move |this, ix: &usize, _, cx| {
                    this.selected[slot] = *ix;
                    cx.notify();
                }));
            Stack::row().align(Align::Stretch).child(tabs.when(variant != TabsVariant::Pill, |t| t.flex_1()))
        };
        let panel = |slot: usize, variant| {
            Stack::column()
                .w_full()
                .gap(Space::S3)
                .child(list(slot, variant, Size::Md, true, slot != 0))
                .child(Text::new(PANELS[self.selected[slot].min(2)]).color(Fg::Subtle))
        };
        let mut sections = vec![Section::example().child(panel(0, TabsVariant::Line))];
        let mut still = Stack::column().w_full().gap(Space::S4);
        for (v, variant) in TabsVariant::ALL.into_iter().enumerate() {
            let title = match variant {
                TabsVariant::Line => "Line",
                TabsVariant::Pill => "Pill",
                TabsVariant::Plain => "Plain",
            };
            sections.push(Section::new(title).child(panel(1 + v, variant)));
            still = still.child(list(4 + v, variant, Size::Md, false, false));
        }
        sections.push(Section::new("Without animation").child(still));
        let mut sizes = Section::new("Sizes");
        for (s, size) in [Size::Md, Size::Sm].into_iter().enumerate() {
            sizes = sizes.child(
                Stack::column().w_full().gap(Space::S3).children(
                    TabsVariant::ALL
                        .into_iter()
                        .enumerate()
                        .map(|(v, variant)| list(7 + 3 * s + v, variant, size, true, false)),
                ),
            );
        }
        sections.push(sizes);
        page(&INFO, sections, window, cx)
    }
}
