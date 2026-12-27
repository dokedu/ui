use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Window, px};

pub const INFO: PageInfo = PageInfo {
    slug: "table",
    title: "Table",
    group: Group::Display,
    description: "Rows and columns of data on a native table.",
    build: |window, cx| cx.new(|cx| TablePage::new(window, cx)).into(),
};

struct Member {
    id: usize,
    name: &'static str,
    email: &'static str,
    role: &'static str,
    team: &'static str,
    status: &'static str,
    joined: &'static str,
    date: &'static str,
    storage: f32,
    note: &'static str,
}
const MEMBERS: [Member; 8] = [
    Member {
        id: 1,
        name: "Alex Morgan",
        email: "alex@example.com",
        role: "Owner",
        team: "Leadership",
        status: "Active",
        joined: "2024-02-12",
        date: "Feb 12, 2024",
        storage: 18.4,
        note: "Set up the workspace and manages billing for the whole organization",
    },
    Member {
        id: 2,
        name: "Sam Lee",
        email: "sam@example.com",
        role: "Admin",
        team: "Operations",
        status: "Active",
        joined: "2024-05-03",
        date: "May 3, 2024",
        storage: 6.2,
        note: "Handles onboarding",
    },
    Member {
        id: 3,
        name: "Robin Park",
        email: "robin@example.com",
        role: "Member",
        team: "Design",
        status: "Invited",
        joined: "2026-11-02",
        date: "Nov 2, 2026",
        storage: 0.,
        note: "Invite sent, waiting for a reply",
    },
    Member {
        id: 4,
        name: "Jordan Blake",
        email: "jordan@example.com",
        role: "Member",
        team: "Engineering",
        status: "Active",
        joined: "2025-01-21",
        date: "Jan 21, 2025",
        storage: 42.9,
        note: "Uploads recordings of every team meeting, which is why storage is high",
    },
    Member {
        id: 5,
        name: "Casey Nguyen",
        email: "casey@example.com",
        role: "Member",
        team: "Engineering",
        status: "Suspended",
        joined: "2025-03-14",
        date: "Mar 14, 2025",
        storage: 3.1,
        note: "Paused while on leave",
    },
    Member {
        id: 6,
        name: "Taylor Reed",
        email: "taylor@example.com",
        role: "Admin",
        team: "Finance",
        status: "Active",
        joined: "2024-09-30",
        date: "Sep 30, 2024",
        storage: 11.7,
        note: "Owns invoices and exports",
    },
    Member {
        id: 7,
        name: "Morgan Diaz",
        email: "morgan@example.com",
        role: "Member",
        team: "Design",
        status: "Active",
        joined: "2025-08-08",
        date: "Aug 8, 2025",
        storage: 27.5,
        note: "Keeps the shared asset library",
    },
    Member {
        id: 8,
        name: "Jamie Fox",
        email: "jamie@example.com",
        role: "Member",
        team: "Support",
        status: "Invited",
        joined: "2026-11-15",
        date: "Nov 15, 2026",
        storage: 0.,
        note: "Invite sent",
    },
];

fn text(value: impl Into<gpui_kit::SharedString>) -> Text {
    Text::new(value).color(Fg::Strong).truncate()
}
fn subtle(value: &'static str) -> Text {
    text(value).color(Fg::Subtle)
}
fn storage(amount: f32) -> Text {
    text(format!("{amount:.1} GB")).tabular()
}
fn status(member: &Member) -> Badge {
    Badge::new(member.status).tone(match member.status {
        "Active" => Tone::Success,
        "Invited" => Tone::Info,
        _ => Tone::Warning,
    })
}
fn column(name: &'static str, percent: f32) -> TableColumn {
    let col = TableColumn::new(name).fraction(percent / 100.);
    if name == "Storage" { col.numeric() } else { col }
}
fn basic() -> Table {
    Table::new(
        "members",
        [
            column("Name", 24.65),
            column("Role", 17.),
            column("Status", 17.),
            column("Joined", 23.65),
            column("Storage", 17.7),
        ],
    )
    .accessibility_label("Members")
    .rows(MEMBERS[..4].iter().map(|m| {
        TableRow::new()
            .cell(text(m.name))
            .cell(subtle(m.role))
            .cell(status(m))
            .cell(subtle(m.date))
            .cell(storage(m.storage))
    }))
}
fn sizes(size: Size) -> Table {
    Table::new(("sizes", size as usize), [column("Name", 31.5), column("Email", 46.), column("Storage", 22.5)])
        .accessibility_label(if size == Size::Sm { "Members, sm" } else { "Members, md" })
        .size(size)
        .rows(
            MEMBERS[..3]
                .iter()
                .map(|m| TableRow::new().cell(text(m.name)).cell(subtle(m.email)).cell(storage(m.storage))),
        )
}
fn member_row(m: &Member) -> TableRow {
    TableRow::new().cell(text(m.name)).cell(subtle(m.role)).cell(storage(m.storage))
}
fn card() -> Card {
    Card::new()
        .title("Members")
        .description("People in this workspace")
        .flush()
        .w_full()
        .action(Button::new("invite", "Invite").size(Size::Sm))
        .child(
            Table::new("card-members", [column("Name", 40.), column("Role", 28.), column("Storage", 32.)])
                .accessibility_label("Members")
                .rows(MEMBERS[..3].iter().map(member_row)),
        )
}
fn sticky() -> Table {
    let col = |name, width| TableColumn::new(name).width(px(width));
    Table::new(
        "sticky",
        [
            col("Name", 160.),
            col("Email", 193.),
            col("Role", 86.),
            col("Team", 114.),
            col("Status", 100.),
            col("Joined", 104.),
            col("Storage", 96.).numeric(),
        ],
    )
    .accessibility_label("Members")
    .sticky_header()
    .sticky_column()
    .h(px(288.))
    .rows(MEMBERS.iter().map(|m| {
        TableRow::new()
            .cell(text(m.name))
            .cell(subtle(m.email))
            .cell(subtle(m.role))
            .cell(subtle(m.team))
            .cell(status(m))
            .cell(subtle(m.date))
            .cell(storage(m.storage))
    }))
}
fn notes(wrap: bool) -> Table {
    Table::new(
        ("notes", usize::from(wrap)),
        [TableColumn::new("Name").width(px(130.)), TableColumn::new("Note"), TableColumn::new("Team").width(px(117.))],
    )
    .accessibility_label(if wrap { "Notes, wrap" } else { "Notes, truncate" })
    .rows(MEMBERS[..4].iter().map(|m| {
        let row = TableRow::new().cell(text(m.name));
        let row = if wrap {
            row.cell(Text::new(m.note).color(Fg::Subtle).min_w_0())
        } else {
            row.truncate(("note", m.id), m.note, Fg::Subtle)
        };
        row.cell(subtle(m.team))
    }))
}
fn footer() -> Table {
    let few = &MEMBERS[..4];
    Table::new("totals", [column("Name", 36.), column("Team", 35.), column("Storage", 29.)])
        .accessibility_label("Storage by member")
        .rows(few.iter().map(|m| TableRow::new().cell(text(m.name)).cell(subtle(m.team)).cell(storage(m.storage))))
        .footer(
            TableRow::new()
                .span(2, text("Total").weight(Weight::Medium))
                .cell(storage(few.iter().map(|m| m.storage).sum()).weight(Weight::Medium)),
        )
}
fn empty() -> Table {
    Table::new("invites", [column("Email", 36.), column("Role", 32.), column("Sent", 32.)])
        .accessibility_label("Invites")
        .status(
            EmptyState::new("No open invites")
                .description("People you invite show up here until they join.")
                .icon(Icon::Users)
                .action(Button::new("invite-people", "Invite people").size(Size::Sm)),
        )
}

const PER_PAGE: usize = 5;
const COLUMNS: [(&str, f32); 4] = [("Role", 96.), ("Status", 112.), ("Joined", 128.), ("Storage", 112.)];

struct TablePage {
    search: Entity<InputState>,
    sort: (&'static str, TableSort),
    visible: [bool; 4],
    page: usize,
    selection: TableSelection<usize>,
    opened: Option<usize>,
    loading: bool,
}
impl TablePage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search members"));
        cx.subscribe(&search, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.page = 1;
                cx.notify();
            }
        })
        .detach();
        Self {
            search,
            sort: ("Name", TableSort::Ascending),
            visible: [true; 4],
            page: 1,
            selection: TableSelection::default(),
            opened: None,
            loading: true,
        }
    }
    fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        if self.selection.count() > 0 {
            return TableSelectionBar::new("clear", self.selection.count())
                .size(Size::Sm)
                .on_clear(cx.listener(|this, _, _, cx| {
                    this.selection.clear();
                    cx.notify();
                }))
                .child(Button::new("archive", "Archive").size(Size::Sm).leading(Icon::Archive))
                .child(Button::new("remove", "Remove").size(Size::Sm).tone(Tone::Danger).leading(Icon::Trash))
                .into_any_element();
        }
        let mut menu =
            Dropdown::new("column-menu", Button::new("columns", "Columns").size(Size::Sm).leading(Icon::Columns3))
                .align_end()
                .label("Show columns");
        for (i, (name, _)) in COLUMNS.into_iter().enumerate() {
            let weak = cx.entity().downgrade();
            menu = menu.item(MenuItem::new(("column", i), name).keep_open().checked(self.visible[i]).on_select(move |_, cx| {
                _ = weak.update(cx, |this, cx| {
                    this.visible[i] = !this.visible[i];
                    cx.notify();
                });
            }));
        }
        Stack::row()
            .gap(Space::S2)
            .justify(Justify::Between)
            .child(Input::new(&self.search).size(Size::Sm).leading(Icon::Search).max_w(px(256.)))
            .child(menu)
            .into_any_element()
    }
    fn sortable(&self, col: TableColumn, name: &'static str, cx: &mut Context<Self>) -> TableColumn {
        let direction = if self.sort.0 == name { self.sort.1 } else { TableSort::None };
        col.sortable(
            name,
            direction,
            cx.listener(move |this, direction: &TableSort, _, cx| {
                this.sort = (name, *direction);
                cx.notify();
            }),
        )
    }
    fn data(&self, cx: &mut Context<Self>) -> Stack {
        let query = self.search.read(cx).value().trim().to_lowercase();
        let mut rows: Vec<_> =
            MEMBERS.iter().filter(|m| format!("{} {}", m.name, m.email).to_lowercase().contains(&query)).collect();
        rows.sort_by(|a, b| {
            let order = match self.sort.0 {
                "Role" => a.role.cmp(b.role),
                "Joined" => a.joined.cmp(b.joined),
                "Storage" => a.storage.total_cmp(&b.storage),
                _ => a.name.cmp(b.name),
            };
            if self.sort.1 == TableSort::Descending { order.reverse() } else { order }
        });
        let total = rows.len();
        let paged = rows.into_iter().skip((self.page - 1) * PER_PAGE).take(PER_PAGE);
        let ids: Vec<_> = paged.clone().map(|m| m.id).collect();
        let all = Checkbox::new("select-page")
            .accessibility_label("Select all on this page")
            .checked(self.selection.all(&ids))
            .indeterminate(self.selection.some(&ids))
            .on_change(cx.listener(move |this, value: &bool, _, cx| {
                this.selection.toggle_all(ids.iter().copied(), *value);
                cx.notify();
            }));
        let mut columns =
            vec![TableColumn::new("").width(px(44.)).header(all), self.sortable(TableColumn::new("Name"), "Name", cx)];
        for (i, (name, width)) in COLUMNS.into_iter().enumerate() {
            if !self.visible[i] {
                continue;
            }
            let mut col = TableColumn::new(name).width(px(width));
            if name == "Storage" {
                col = col.numeric();
            }
            if name != "Status" {
                col = self.sortable(col, name, cx);
            }
            columns.push(col);
        }
        let mut table = Table::new("data", columns).accessibility_label("Members");
        if total == 0 {
            table = table.status(EmptyState::new("No members found").description("Try a different name or email."));
        }
        for m in paged {
            let id = m.id;
            let selected = self.selection.has(&id);
            let checkbox = Checkbox::new(("select", id))
                .checked(selected)
                .accessibility_label(format!("Select {}", m.name))
                .on_change(cx.listener(move |this, value: &bool, _, cx| {
                    this.selection.toggle(id, *value);
                    cx.notify();
                }));
            let mut row = TableRow::new()
                .selected(selected)
                .cell(checkbox)
                .cell(Stack::column().min_w_0().child(text(m.name)).child(subtle(m.email)));
            if self.visible[0] {
                row = row.cell(subtle(m.role));
            }
            if self.visible[1] {
                row = row.cell(status(m));
            }
            if self.visible[2] {
                row = row.cell(subtle(m.date));
            }
            if self.visible[3] {
                row = row.cell(storage(m.storage));
            }
            table = table.row(row);
        }
        let mut bottom = Stack::row()
            .justify(Justify::Between)
            .px(Space::S4)
            .gap(Space::S3)
            .child(Text::new(format!("{total} members")).tabular().color(Fg::Subtle));
        if total > PER_PAGE {
            bottom = bottom.child(
                Pagination::new("members-page")
                    .page(self.page)
                    .total(total)
                    .items_per_page(PER_PAGE)
                    .size(Size::Sm)
                    .on_change(cx.listener(|this, page: &usize, _, cx| {
                        this.page = *page;
                        cx.notify();
                    })),
            );
        }
        Stack::column()
            .gap(Space::S3)
            .min_w_0()
            .w_full()
            .child(Stack::column().px(Space::S4).child(self.toolbar(cx)))
            .child(table)
            .child(bottom)
    }
    fn clickable(&self, cx: &mut Context<Self>) -> Table {
        Table::new("clickable", [column("Name", 52.), column("Team", 48.), TableColumn::new("").width(px(56.))])
            .accessibility_label("Members")
            .rows(MEMBERS[..4].iter().map(|m| {
                let id = m.id;
                let menu = Dropdown::new(
                    ("menu", id),
                    Button::icon(("more", id), Icon::MoreHorizontal, format!("More for {}", m.name))
                        .size(Size::Sm)
                        .variant(Variant::Ghost),
                )
                .align_end()
                .item(MenuItem::new(("change-role", id), "Change role"))
                .item(MenuItem::new(("remove", id), "Remove").tone(Tone::Danger));
                TableRow::new()
                    .selected(self.opened == Some(id))
                    .primary_action(
                        ("open", id),
                        format!("Open {}", m.name),
                        cx.listener(move |this, _, _, cx| {
                            this.opened = Some(id);
                            cx.notify();
                        }),
                    )
                    .cell(text(m.name))
                    .cell(subtle(m.team))
                    .cell(menu)
            }))
    }
    fn loading(&self, cx: &mut Context<Self>) -> Stack {
        let mut table = Table::new(
            "loading-members",
            [
                TableColumn::new("Name"),
                TableColumn::new("Role").width(px(128.)),
                TableColumn::new("Storage").numeric().width(px(112.)),
            ],
        )
        .accessibility_label("Members")
        .busy(self.loading);
        table = if self.loading {
            table.rows((0..3).map(|_| {
                TableRow::new()
                    .cell(Skeleton::text().w(px(128.)))
                    .cell(Skeleton::text().w(px(64.)))
                    .cell(Skeleton::text().w(px(56.)))
            }))
        } else {
            table.rows(MEMBERS[..3].iter().map(member_row))
        };
        Stack::column()
            .w_full()
            .gap(Space::S3)
            .child(Switch::new("loading").label("Loading").checked(self.loading).on_change(cx.listener(
                |this, value: &bool, _, cx| {
                    this.loading = *value;
                    cx.notify();
                },
            )))
            .child(table)
    }
}
impl Render for TablePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pair = || Stack::column().w_full().gap(Space::S8);
        let sections = vec![
            Section::example().child(basic()),
            Section::new("Sizes").child(pair().child(sizes(Size::Md)).child(sizes(Size::Sm))),
            Section::new("Data table").child(self.data(cx)),
            Section::new("Clickable rows").child(self.clickable(cx)),
            Section::new("In a card").child(card()),
            Section::new("Sticky header and column").child(sticky()),
            Section::new("Long text").child(pair().child(notes(false)).child(notes(true))),
            Section::new("Footer").child(footer()),
            Section::new("Loading").child(self.loading(cx)),
            Section::new("Empty").child(empty()),
        ];
        page(&INFO, sections, window, cx)
    }
}
