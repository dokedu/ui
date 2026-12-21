use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "list",
    title: "List",
    group: Group::Display,
    description: "Rows of things with separators, density and a whole-row action.",
    build: |_, cx| cx.new(|_| ListPage { selected: 2 }).into(),
};

pub struct ListPage {
    selected: usize,
}

const MEMBERS: [(usize, &str, &str, &str); 3] = [
    (1, "Alex Morgan", "alex@example.com", "Owner"),
    (2, "Sam Lee", "sam@example.com", "Admin"),
    (3, "Robin Park", "robin@example.com", "Member"),
];

fn id(parts: impl std::fmt::Display) -> SharedString {
    SharedString::from(parts.to_string())
}

/// Lists sit on the content layer, inset from the panel's edge.
fn panel(list: List) -> Surface {
    Surface::layer(Layer::L1).radius(Radius::Xl).py(Space::S1).w_full().child(list)
}

/// A list with only a status line: the status brings its own padding.
fn status_panel(list: List) -> Surface {
    Surface::layer(Layer::L1).radius(Radius::Xl).w_full().child(list)
}

impl Render for ListPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let densities =
            [(ListDensity::Comfortable, "comfortable"), (ListDensity::Compact, "compact"), (ListDensity::Menu, "menu")];
        let separators =
            [(ListSeparator::Inset, "inset"), (ListSeparator::Full, "full"), (ListSeparator::None, "none")];
        let mut sections: Vec<Section> = densities
            .map(|(density, name)| {
                Section::new(match density {
                    ListDensity::Comfortable => "Density: comfortable",
                    ListDensity::Compact => "Density: compact",
                    ListDensity::Menu => "Density: menu",
                })
                .child(panel(List::new().density(density).rows(MEMBERS.map(
                    |(n, member, email, role)| {
                        ListRow::new(id(format_args!("{name}-{n}")))
                            .title(member)
                            .description(email)
                            .trailing(Text::new(role).color(Fg::Subtle))
                    },
                ))))
            })
            .into_iter()
            .collect();
        sections.extend(separators.map(|(separator, name)| {
            Section::new(match separator {
                ListSeparator::Inset => "Separator: inset",
                ListSeparator::Full => "Separator: full",
                ListSeparator::None => "Separator: none",
            })
            .child(panel(
                List::new().separator(separator).rows(
                    MEMBERS.map(|(n, member, _, _)| ListRow::new(id(format_args!("sep-{name}-{n}"))).title(member)),
                ),
            ))
        }));
        sections.push(
            Section::new("Cells and a row action")
                .description("The whole row is clickable; the button stays separate.")
                .child(panel(List::new().rows(MEMBERS.map(|(n, member, email, _)| {
                    ListRow::new(id(format_args!("action-{n}")))
                        .title(member)
                        .description(email)
                        .selected(self.selected == n)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.selected = n;
                            cx.notify();
                        }))
                        .trailing(
                            Button::icon(id(format_args!("action-more-{n}")), Icon::MoreHorizontal, "More")
                                .variant(Variant::Ghost)
                                .size(Size::Sm),
                        )
                })))),
        );
        sections.push(Section::new("Links as rows").child(panel(List::new().density(ListDensity::Compact).rows(
            ["Button", "Input", "Dropdown"].map(|page| {
                ListRow::new(id(format_args!("link-{page}")))
                    .title(page)
                    .on_click(|_, _, _| {})
                    .trailing(Chevron::new(ChevronDirection::Right).color(Fg::Weak))
            }),
        ))));
        sections.push(
            Section::new("Empty")
                .description("A list's status holds an EmptyState, or plain text while rows load.")
                .child(status_panel(
                    List::new().status(
                        EmptyState::new("No open invites")
                            .icon(Icon::Mail)
                            .description("People you invite show up here.")
                            .action(Button::new("list-invite", "Invite people")),
                    ),
                )),
        );
        sections.push(
            Section::new("Loading")
                .child(status_panel(List::new().status(Text::new("Loading invites…").color(Fg::Subtle)))),
        );
        page(&INFO, sections, window, cx)
    }
}
