use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use super::settings::{PAGES, PEOPLE, Preferences, ROLES, title};
use super::sidebar::workspace;
use gpui_kit::{App, Entity, SharedString, WindowBounds, WindowOptions};

pub const INFO: PageInfo = PageInfo {
    slug: "app-shell",
    title: "App shell",
    group: Group::Layout,
    description: "A sidebar that hides completely beside the content shell.",
    build: |w, cx| cx.new(|cx| Examples(std::array::from_fn(|i| cx.new(|cx| Demo::new(i, false, w, cx))))).into(),
};

const TITLES: [&str; 5] = ["", "Flat", "Settings", "List and detail", "Resizable sidebar"];
const INITIAL: [&str; 5] = ["Inbox", "Inbox", "General", "Members", "Inbox"];
const TEAMS: [&str; 3] = ["Design", "Engineering", "Operations"];
const SUBJECTS: [&str; 8] = [
    "Quarterly planning",
    "Access to the shared drive",
    "Team offsite dates",
    "New member onboarding",
    "Budget review",
    "Roadmap feedback",
    "Office move",
    "Weekly sync notes",
];
const COMMANDS: [(&str, Icon, &str); 5] = [
    ("Inbox", Icon::Inbox, ""),
    ("Members", Icon::Users, ""),
    ("Settings", Icon::Settings, ""),
    ("New message", Icon::PenLine, "add"),
    ("Invite people", Icon::UserPlus, "add member"),
];

struct Examples([Entity<Demo>; 5]);
impl Render for Examples {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = self
            .0
            .iter()
            .enumerate()
            .map(|(i, demo)| {
                let mut section = if i == 0 { Section::example() } else { Section::new(TITLES[i]) };
                if i != 4 {
                    section = section.action(
                        Button::new(("full", i), "Open full screen")
                            .size(Size::Sm)
                            .trailing(Icon::ArrowUpRight)
                            .on_click(move |_, w, cx| {
                                let options = WindowOptions {
                                    window_bounds: Some(WindowBounds::Maximized(w.bounds())),
                                    ..Default::default()
                                };
                                let task = gpui_kit::open_window(options, cx, move |w, cx| {
                                    cx.new(|cx| Demo::new(i, true, w, cx))
                                });
                                cx.spawn(async move |cx| {
                                    if let Err(err) = task.await {
                                        cx.update(|cx| {
                                            toast(Toast::danger(format!("Could not open layout: {err}")), cx);
                                        });
                                    }
                                })
                                .detach();
                            }),
                    );
                }
                section.frame(640.).child(demo.clone())
            })
            .collect();
        Stack::column().size_full().child(page(&INFO, sections, w, cx)).child(ToastViewport::new())
    }
}

pub(super) struct Demo {
    example: usize,
    standalone: bool,
    view: &'static str,
    workspace: SharedString,
    filter: usize,
    search: Entity<InputState>,
    selected: usize,
    role: SharedString,
    preferences: Entity<Preferences>,
}

fn announce(label: &'static str, cx: &mut App) {
    toast(Toast::new(label), cx);
}

fn member(i: usize) -> String {
    let name = PEOPLE[i % 7];
    if i < 7 { name.to_owned() } else { format!("{name} {}", i / 7 + 1) }
}

impl Demo {
    pub(super) fn new(example: usize, standalone: bool, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let view = INITIAL[example];
        let preferences = cx.new(|cx| Preferences::new(false, w, cx));
        let search = cx.new(|cx| {
            InputState::new(w, cx).placeholder(if view == "Members" { "Search members…" } else { "Search…" })
        });
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        Self {
            example,
            standalone,
            view,
            workspace: "Acme".into(),
            filter: 0,
            search,
            selected: 1,
            role: "Admin".into(),
            preferences,
        }
    }
    fn choose(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        match i {
            0 => self.navigate("Inbox", w, cx),
            1 => self.navigate("Members", w, cx),
            2 => self.navigate("General", w, cx),
            _ => announce(COMMANDS[i].0, cx),
        }
        cx.notify();
    }
    fn navigate(&mut self, view: &'static str, w: &mut Window, cx: &mut Context<Self>) {
        if view == self.view {
            return;
        }
        if view == "Members" || self.view == "Members" || PAGES.contains(&view) != PAGES.contains(&self.view) {
            self.search = cx.new(|cx| {
                InputState::new(w, cx).placeholder(if view == "Members" { "Search members…" } else { "Search…" })
            });
            cx.observe(&self.search, |_, _, cx| cx.notify()).detach();
            self.filter = 0;
            self.selected = 1;
            self.role = "Admin".into();
        }
        self.view = view;
        if PAGES.contains(&view) {
            self.preferences.update(cx, |p, cx| {
                p.page = view;
                cx.notify()
            });
        }
        cx.notify();
    }

    fn command(&self, cx: &Context<Self>) -> Command {
        let item = |i:usize| {
            let (title, icon, keywords) = COMMANDS[i];
            let me = cx.entity().downgrade();
            CommandItem::new(("command", i), title).leading(icon)
                .keywords(keywords.split_whitespace())
                .on_select(move |w,cx| { _ = me.update(cx, |this,cx|this.choose(i,w,cx)); })
        };
        let trigger = Button::icon("search-layout", Icon::Search, "Search").variant(Variant::Ghost);
        let command = Command::new("layout-command",trigger)
            .placeholder("Search or jump to…").empty("No results.")
            .group("Pages",(0..3).map(item))
            .group("Actions",(3..COMMANDS.len()).map(item));
        if self.standalone {command.shortcut("mod+k")} else {command}
    }

    fn sidebar(&self, cx: &Context<Self>) -> Sidebar {
        let sidebar = Sidebar::new("layout-sidebar").selected(self.view).on_select(cx.listener(
            |this, key: &SharedString, w, cx| {
                if let Some(view) = ["Inbox", "Members", "Notifications"]
                    .into_iter()
                    .chain(TEAMS)
                    .chain(PAGES)
                    .find(|v| *v == key.as_ref())
                {
                    this.navigate(view, w, cx);
                }
            },
        ));
        if PAGES.contains(&self.view) {
            let link = |i: usize, icon| SidebarLink::new(PAGES[i], title(PAGES[i])).leading(icon);
            return sidebar
                .header(
                    Button::new("back", "Back to app")
                        .leading(ChevronDirection::Left)
                        .variant(Variant::Ghost)
                        .on_click(cx.listener(|this, _, w, cx| this.navigate("Inbox", w, cx))),
                )
                .group(
                    SidebarGroup::new("workspace-settings")
                        .label("Workspace")
                        .link(link(0, Icon::Settings))
                        .link(link(1, Icon::Users))
                        .link(link(2, Icon::CreditCard)),
                )
                .group(
                    SidebarGroup::new("account-settings")
                        .label("Account")
                        .link(link(3, Icon::UserCircle))
                        .link(link(4, Icon::Bell)),
                );
        }
        let me = cx.entity().downgrade();
        let account = Dropdown::new(
            "account",
            Button::new("account-trigger", "Alex Morgan")
                .variant(Variant::Ghost)
                .leading(Avatar::new("Alex Morgan").size(Size::Sm))
                .trailing(ChevronDirection::UpDown)
                .spread()
                .w_full(),
        )
        .label("alex@example.com")
        .item(MenuItem::new("profile", "Profile").leading(Icon::UserCircle).on_select(|_, cx| announce("Profile", cx)))
        .item(MenuItem::new("settings-menu", "Settings").leading(Icon::Settings).on_select(move |w, cx| {
            _ = me.update(cx, |this, cx| this.navigate("General", w, cx));
        }))
        .separator()
        .item(
            MenuItem::new("sign-out", "Sign out").leading(Icon::DoorOpen).on_select(|_, cx| announce("Signed out", cx)),
        );
        sidebar
            .header(Stack::row().flex_1().min_w_0().child(
                workspace("layout-workspace", &self.workspace, true).on_change(cx.listener(
                    |this, values: &Vec<SharedString>, _, cx| {
                        if let Some(v) = values.first() {
                            this.workspace = v.clone();
                            cx.notify()
                        }
                    },
                )),
            ))
            .header(self.command(cx))
            .group(
                SidebarGroup::new("main-links")
                    .link(SidebarLink::new("Inbox", "Inbox").leading(Icon::Inbox).count(12))
                    .link(SidebarLink::new("Members", "Members").leading(Icon::Users))
                    .link(SidebarLink::new("Notifications", "Notifications").leading(Icon::Bell).indicator()),
            )
            .group(SidebarGroup::new("teams").label("Teams").collapsible().links(
                TEAMS.into_iter().enumerate().map(|(i, name)| {
                    let link=SidebarLink::new(name,name).leading(Icon::Folder);
                    match i {1=>link.count(3),2=>link.decoration(Badge::new("New").tone(Tone::Info)),_=>link}
                }),
            ))
            .footer(
                Button::new("settings-link", "Settings")
                    .leading(Icon::Settings)
                    .variant(Variant::Ghost)
                    .spread()
                    .on_click(cx.listener(|this, _, w, cx| this.navigate("General", w, cx))),
            )
            .footer(account)
    }

    fn messages(&self, preview: bool, cx: &Context<Self>) -> ContentShell {
        let query = self.search.read(cx).value().to_lowercase();
        let shell = ContentShell::new("messages");
        let shell = if TEAMS.contains(&self.view) {
            let me = cx.entity().downgrade();
            shell.header(
                Breadcrumb::new("team-breadcrumb")
                    .flex_1()
                    .item(BreadcrumbItem::new("all-teams", "Teams").on_select(move |w, cx| {
                        _ = me.update(cx, |this, cx| this.navigate("Inbox", w, cx));
                    }))
                    .item(BreadcrumbItem::new("current-team", self.view).current()),
            )
        } else {
            shell.title(self.view)
        };
        let mut list = List::new().density(ListDensity::Compact);
        let mut any = false;
        for i in 0..32usize {
            let from = PEOPLE[i % 6];
            let subject = SUBJECTS[i % 8];
            let unread = i % 3 == 0;
            if (self.filter == 1 && !unread) || !format!("{from} {subject}").to_lowercase().contains(&query) {
                continue;
            }
            any = true;
            let time = if i < 4 {
                format!("{}:{}", 9 + i, if i % 2 == 0 { "05" } else { "30" })
            } else {
                format!("{} Oct", i % 27 + 1)
            };
            list = list.row(
                ListRow::new(("message", i))
                    .indicator(unread)
                    .leading(Avatar::new(from).size(Size::Sm))
                    .child(
                        Text::new(from)
                            .color(Fg::Subtle)
                            .weight(if unread { Weight::Medium } else { Weight::Regular })
                            .w(px(128.))
                            .flex_shrink_0()
                            .truncate(),
                    )
                    .child(
                        Stack::row()
                            .flex_1()
                            .min_w_0()
                            .child(Text::new(subject).color(Fg::Strong).truncate().min_w_0())
                            .children(preview.then(|| {
                                Text::new(
                                    " · Here are the details we talked about, plus a few open questions for the team.",
                                )
                                .color(Fg::Subtle)
                                .truncate()
                                .min_w_0()
                                .flex_1()
                            })),
                    )
                    .trailing(Text::new(time).color(Fg::Subtle).size(TextSize::Xs).tabular().ml(Space::S3))
                    .on_click(move |_, _, cx| announce(subject, cx)),
            );
        }
        if !any {
            list = list
                .status(EmptyState::new("No messages").description("Nothing matches this filter.").icon(Icon::Inbox));
        }
        shell
            .header(
                Button::new("new-message", "New message")
                    .leading(Icon::PenLine)
                    .variant(Variant::Solid)
                    .on_click(|_, _, cx| announce("New message", cx)),
            )
            .toolbar(
                Segmented::new("filter")
                    .size(Size::Sm)
                    .item(SegmentedItem::label("All"))
                    .item(SegmentedItem::label("Unread"))
                    .item(SegmentedItem::label("Assigned"))
                    .selected(self.filter)
                    .on_change(cx.listener(|this, i, _, cx| {
                        this.filter = *i;
                        cx.notify()
                    })),
            )
            .toolbar(
                Stack::row()
                    .flex_1()
                    .min_w(px(212.))
                    .justify(Justify::End)
                    .gap(Space::S2)
                    .child(Input::new(&self.search).size(Size::Sm).leading(Icon::Search).w(px(176.)).flex_shrink_0())
                    .child(Button::icon("filters", Icon::Filter, "Filters").variant(Variant::Ghost).size(Size::Sm)),
            )
            .child(Stack::column().p(Space::S1).child(list))
    }

    fn members(&self, cx: &Context<Self>) -> ContentShell {
        let query = self.search.read(cx).value().to_lowercase();
        let visible: Vec<_> = (0..28usize).filter(|&i| member(i).to_lowercase().contains(&query)).collect();
        let count = visible.len();
        let list = List::new().density(ListDensity::Compact).m(Space::S1).rows(visible.into_iter().map(|i| {
            let name = member(i);
            ListRow::new(("member", i))
                .leading(Avatar::new(name.clone()).size(Size::Sm))
                .title(name)
                .selected(self.selected == i)
                .trailing(Text::new(ROLES[i % 5]).color(Fg::Subtle))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.selected != i {
                        this.selected = i;
                        this.role = ROLES[i % 5].into();
                        cx.notify()
                    }
                }))
        }));
        let i = self.selected;
        let name = member(i);
        let email = format!("{}{i}@example.com", name.split_whitespace().next().unwrap().to_lowercase());
        let detail = Stack::column()
            .gap(Space::S6)
            .p(Space::S5)
            .child(
                Stack::row().gap(Space::S3).child(Avatar::new(name.clone()).size(Size::Lg)).child(
                    Stack::column()
                        .min_w_0()
                        .child(Text::new(name).weight(Weight::Medium).color(Fg::Strong).truncate())
                        .child(Text::new(email).color(Fg::Subtle).truncate()),
                ),
            )
            .child(
                Field::new().label("Role").control(
                    Select::new("role")
                        .options(["Owner", "Admin", "Member", "Guest"].map(|v| SelectOption::new(v, v)))
                        .value(Some(self.role.clone()))
                        .on_change(cx.listener(|this, v: &SharedString, _, cx| {
                            this.role = v.clone();
                            cx.notify()
                        })),
                ),
            )
            .child(
                Stack::column()
                    .gap(Space::S2)
                    .align(Align::Start)
                    .child(Text::new("Team").color(Fg::Strong))
                    .child(Badge::new(TEAMS[i % 3])),
            )
            .child(Stack::column().gap(Space::S3).child(Text::new("Activity").color(Fg::Strong)).children(
                (1..=12).map(|day| {
                    Stack::row()
                        .justify(Justify::Between)
                        .gap(Space::S3)
                        .child(
                            Text::new(if day % 2 == 1 { "Signed in" } else { "Updated a document" })
                                .color(Fg::Subtle)
                                .truncate(),
                        )
                        .child(Text::new(format!("{day} Oct")).tabular().color(Fg::Subtle))
                }),
            ))
            .child(
                Button::new("remove", "Remove from workspace")
                    .tone(Tone::Danger)
                    .on_click(|_, _, cx| announce("Remove from workspace", cx)),
            );
        ContentShell::new("members")
            .title("Members")
            .header(
                Button::new("invite", "Invite")
                    .variant(Variant::Solid)
                    .leading(Icon::UserPlus)
                    .on_click(|_, _, cx| announce("Invite people", cx)),
            )
            .toolbar(Input::new(&self.search).size(Size::Sm).leading(Icon::Search).w(px(224.)))
            .toolbar(Stack::row().flex_1())
            .toolbar(Text::new(format!("{count} members")).color(Fg::Subtle).mx(Space::S2).tabular())
            .child(list)
            .aside(detail)
    }
}
impl Render for Demo {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let settings = PAGES.contains(&self.view);
        let content = if settings {
            ContentShell::new("settings")
                .padded()
                .header(
                    Breadcrumb::new("settings-breadcrumb")
                        .item(BreadcrumbItem::new("current-setting", title(self.view)).current()),
                )
                .child(self.preferences.clone())
        } else if self.view == "Members" {
            self.members(cx)
        } else {
            self.messages(w.viewport_size().width >= px(640.), cx)
        };
        let shell = AppShell::new("layout", self.sidebar(cx), content)
            .flat(self.example == 1)
            .resizable(self.example == 4)
            .shortcut(self.example == 0 || self.standalone)
            .collapsible(!settings);
        let app =
            Stack::column().id(("layout-demo", self.example)).size_full().child(shell);
        if self.standalone {
            Screen::new().child(app).child(ToastViewport::new()).into_any_element()
        } else {
            app.into_any_element()
        }
    }
}
#[test]
fn member_numbers() {
    assert_eq!(member(7), "Alex Morgan 2");
    assert_eq!(member(27), "Morgan Reed 4");
}

#[gpui_kit::test]
fn standalone_search_switches_the_active_view(cx: &mut gpui_kit::TestAppContext) {
    use gpui_kit::{Bounds, point, size, test::TestWindowExt as _};
    let task = cx.update(|cx| {
        dokedu_ui::init(cx);
        let options = WindowOptions {
            window_bounds:Some(WindowBounds::Windowed(Bounds::new(point(px(0.),px(0.)),size(px(1040.),px(720.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options,cx,|w,cx|cx.new(|cx|Demo::new(0,true,w,cx)))
    });
    cx.run_until_parked();
    let (window, demo) = cx.foreground_executor().block_on(task).unwrap();
    for action in ["open", "query", "select"] {
        cx.update_window(window, |_,w,cx| {
            w.render_frame(cx);
            match action {
                "open" => w.click("search-layout",cx),
                "query" => w.input("members",cx),
                _ => w.press("enter",cx),
            }
            w.render_frame(cx);
        }).unwrap();
    }
    demo.read_with(cx,|demo,_|assert_eq!(demo.view,"Members"));
}