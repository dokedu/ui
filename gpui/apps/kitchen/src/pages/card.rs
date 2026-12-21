use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "card",
    title: "Card",
    group: Group::Display,
    description: "A raised box that groups related content.",
    build: |_, cx| cx.new(|_| CardPage).into(),
};

pub struct CardPage;

impl Render for CardPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::new("Body only")
                .child(Card::new().w_full().child(Text::new("The workspace has 12 members across 3 teams."))),
            Section::new("Header, actions and footer").child(
                Card::new()
                    .w_full()
                    .title("Members")
                    .description("People who can access this workspace.")
                    .action(Button::new("card-invite", "Invite").size(Size::Sm).leading(Icon::Plus))
                    .child(Text::new("Invite people by email or share a link.").color(Fg::Subtle))
                    .footer(Button::new("card-cancel", "Cancel"))
                    .footer(Button::new("card-save", "Save").variant(Variant::Solid)),
            ),
            Section::new("Flush").description("No body padding, for lists and tables.").child(
                Card::new().w_full().title("Teams").flush().child(Stack::column().children(
                    ["Design", "Engineering", "Support"].into_iter().enumerate().flat_map(|(ix, team)| {
                        let row = Stack::row().px(Space::S4).py(Space::S2_5).child(Text::new(team)).into_any_element();
                        if ix == 0 { vec![row] } else { vec![Separator::horizontal().subtle().into_any_element(), row] }
                    }),
                )),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
