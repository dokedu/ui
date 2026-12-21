use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use gpui_kit::{Entity, SharedString};
pub const INFO: PageInfo = PageInfo {
    slug: "content-shell",
    title: "Content shell",
    group: Group::Layout,
    description: "The page area next to the sidebar: a raised panel with a header, an optional toolbar and footer, and a body that scrolls on its own.",
    build: |w, cx| {
        cx.new(|cx| ContentPage {
            selected: 1,
            view: 0,
            search: cx.new(|cx| InputState::new(w, cx).placeholder("Search…")),
            name: cx.new(|cx| InputState::new(w, cx).default_value("Acme")),
            description: cx.new(|cx| TextareaState::new(w, cx).rows(3)),
        })
        .into()
    },
};
struct ContentPage {
    selected: usize,
    view: usize,
    search: Entity<InputState>,
    name: Entity<InputState>,
    description: Entity<TextareaState>,
}
impl Render for ContentPage {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = |prefix: &'static str| {
            List::new()
                .density(ListDensity::Compact)
                .rows((1..=24).map(|i| {
                    let row = ListRow::new(SharedString::from(format!("{prefix}-{i}"))).title(format!("Row {i}"));
                    if prefix == "aside" {
                        row.selected(self.selected == i).on_click(cx.listener(move |this, _, _, cx| {
                            this.selected = i;
                            cx.notify()
                        }))
                    } else {
                        row
                    }
                }))
                .m(Space::S1)
        };
        let sections = vec![
            Section::example().frame(384.).child(
                ContentShell::new("members")
                    .title("Members")
                    .header(Button::new("invite", "Invite").variant(Variant::Solid))
                    .child(rows("member")),
            ),
            Section::new("Breadcrumb").frame(384.).child(
                ContentShell::new("team")
                    .header(
                        Breadcrumb::new("teams")
                            .item(BreadcrumbItem::new("parent", "Teams"))
                            .item(BreadcrumbItem::new("team-current", "Design").current())
                            .flex_1(),
                    )
                    .header(Button::icon("more", Icon::MoreHorizontal, "More").variant(Variant::Ghost))
                    .child(Text::new("Team content").color(Fg::Subtle).m(Space::S4)),
            ),
            Section::new("Toolbar").frame(384.).child(
                ContentShell::new("toolbar")
                    .title("Inbox")
                    .toolbar(
                        Segmented::new("view")
                            .size(Size::Sm)
                            .item(SegmentedItem::label("All"))
                            .item(SegmentedItem::label("Unread"))
                            .selected(self.view)
                            .on_change(cx.listener(|this, i, _, cx| {
                                this.view = *i;
                                cx.notify()
                            })),
                    )
                    .toolbar(Stack::row().flex_1())
                    .toolbar(Input::new(&self.search).size(Size::Sm).leading(Icon::Search).w(px(176.)))
                    .child(rows("message")),
            ),
            Section::new("Readable width and footer").frame(384.).child(
                ContentShell::new("form")
                    .title("Settings")
                    .readable()
                    .padded()
                    .child(
                        Stack::column()
                            .gap(Space::S4)
                            .child(Field::new().label("Workspace name").control(Input::new(&self.name)))
                            .child(Field::new().label("Description").control(Textarea::new(&self.description))),
                    )
                    .footer(Stack::row().flex_1())
                    .footer(Button::new("cancel", "Cancel"))
                    .footer(Button::new("save", "Save").variant(Variant::Solid)),
            ),
            Section::new("Aside").frame(384.).child(
                ContentShell::new("split").title("Members").child(rows("aside")).aside(
                    Stack::column()
                        .gap(Space::S2)
                        .p(Space::S5)
                        .child(Text::new(format!("Row {}", self.selected)).weight(Weight::Medium).color(Fg::Strong))
                        .children((1..=20).map(|i| Text::new(format!("Detail line {i}")).color(Fg::Subtle))),
                ),
            ),
            Section::new("Fixed header and footer").frame(384.).child(
                ContentShell::new("activity")
                    .title("Activity")
                    .scroll(false)
                    .child(ScrollArea::new("activity-log").flex_1().child(rows("log")))
                    .footer(Text::new("24 rows").color(Fg::Subtle).mx(Space::S2)),
            ),
        ];
        page(&INFO, sections, w, cx)
    }
}
