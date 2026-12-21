use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "breadcrumb",
    title: "Breadcrumb",
    group: Group::Navigation,
    description: "Where the page sits in the hierarchy. Every item is a ghost button box; items that don't fit fold into a menu.",
    build: |_, cx| {
        cx.new(|_| BreadcrumbPage {
            project: 0,
            switcher_project: "website".into(),
            environment: "production".into(),
            team: "design".into(),
        })
        .into()
    },
};

pub struct BreadcrumbPage {
    project: usize,
    switcher_project: SharedString,
    environment: SharedString,
    team: SharedString,
}

const PROJECTS: [&str; 4] = ["All projects", "Website", "Mobile app", "Design system"];
const SWITCHER_PROJECTS: [&str; 8] =
    ["Website", "Mobile app", "Design system", "Marketing", "Documentation", "Billing", "Analytics", "Onboarding"];
const ENVIRONMENTS: [&str; 3] = ["production", "staging", "preview"];
const TEAMS: [(&str, &str); 3] = [("design", "Design"), ("engineering", "Engineering"), ("support", "Support")];
const TRAIL: [&str; 5] = ["Sessions", "Session 2048", "Task 12", "Subtask 3", "Run 7"];

fn id(parts: impl std::fmt::Display) -> SharedString {
    SharedString::from(parts.to_string())
}

fn value_of(label: &str) -> SharedString {
    label.to_lowercase().replace(' ', "-").into()
}

/// A link item; the kitchen has nowhere to go, so selecting does nothing.
fn link(key: impl std::fmt::Display, label: &'static str) -> BreadcrumbItem {
    BreadcrumbItem::new(id(key), label).on_select(|_, _| {})
}

fn acme(key: &str) -> BreadcrumbItem {
    link(format_args!("{key}-acme"), "Acme").leading(Avatar::new("Acme").square().size(Size::Sm))
}

impl Render for BreadcrumbPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut projects = Dropdown::new(
            "bc-projects",
            Button::new("bc-projects-trigger", PROJECTS[self.project]).trailing(ChevronDirection::UpDown),
        );
        for (ix, name) in PROJECTS.into_iter().enumerate() {
            let mut item = MenuItem::new(id(format_args!("bc-project-{ix}")), name);
            if ix == self.project {
                item = item.leading(Icon::Check);
            }
            let this = cx.entity().downgrade();
            projects = projects.item(item.on_select(move |_, cx| {
                _ = this.update(cx, |this, cx| {
                    this.project = ix;
                    cx.notify();
                });
            }));
        }

        let project_name = SWITCHER_PROJECTS
            .into_iter()
            .find(|p| value_of(p) == self.switcher_project)
            .unwrap_or(SWITCHER_PROJECTS[0]);
        let team_name = TEAMS.into_iter().find(|(v, _)| *v == self.team.as_ref()).map_or("Design", |(_, l)| l);

        // `KITCHEN_OPEN=breadcrumb-switcher` starts with the project switcher's list open, for screenshots
        let switcher_open = std::env::var("KITCHEN_OPEN").as_deref() == Ok("breadcrumb-switcher");
        let sections = vec![
            Section::new("Basic").child(
                Breadcrumb::new("bc-basic")
                    .item(link("basic-org", "Organization"))
                    .item(link("basic-ws", "Workspace"))
                    .item(BreadcrumbItem::new("basic-members", "Members").current()),
            ),
            Section::new("Leading content").child(
                Breadcrumb::new("bc-leading")
                    .item(acme("leading"))
                    .item(link("leading-team", "Team").leading(Icon::Users))
                    .item(BreadcrumbItem::new("leading-settings", "Settings").leading(Icon::Settings).current()),
            ),
            Section::new("Switcher")
                .description("The label links to the project; the chevron opens a searchable list anchored to both.")
                .child(
                    Breadcrumb::new("bc-switcher")
                        .item(acme("switcher"))
                        .switcher(
                            BreadcrumbSwitcher::new("switcher-project", project_name)
                                .leading(Avatar::new(project_name).square().size(Size::Sm))
                                .on_select(|_, _| {})
                                .options(SWITCHER_PROJECTS.map(|p| SelectOption::new(value_of(p), p)))
                                .value(Some(self.switcher_project.clone()))
                                .trigger_label("Switch project")
                                .default_open(switcher_open)
                                .search_placeholder("Search projects…")
                                .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                                    this.switcher_project = value.clone();
                                    cx.notify();
                                })),
                        )
                        .switcher(
                            BreadcrumbSwitcher::new("switcher-env", self.environment.clone())
                                .on_select(|_, _| {})
                                .options(ENVIRONMENTS.map(|e| SelectOption::new(e, e)))
                                .value(Some(self.environment.clone()))
                                .trigger_label("Switch environment")
                                .search_placeholder("Search environments…")
                                .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                                    this.environment = value.clone();
                                    cx.notify();
                                })),
                        )
                        .item(BreadcrumbItem::new("switcher-settings", "Settings").current()),
                ),
            Section::new("Switcher on the label").description("Without `to`, the label itself opens the list.").child(
                Breadcrumb::new("bc-switcher-label").item(link("label-org", "Organization")).switcher(
                    BreadcrumbSwitcher::new("switcher-team", team_name)
                        .leading(Icon::Users)
                        .current()
                        .options(TEAMS.map(|(v, l)| SelectOption::new(v, l)))
                        .value(Some(self.team.clone()))
                        .search_placeholder("Search teams…")
                        .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                            this.team = value.clone();
                            cx.notify();
                        })),
                ),
            ),
            Section::new("Item as a menu trigger")
                .description("An item inside a dropdown trigger renders a button.")
                .child(Breadcrumb::new("bc-menu").item(acme("menu")).menu(projects)),
            Section::new("Plain item").description("Without `to`, an item is text in the same box.").child(
                Breadcrumb::new("bc-plain")
                    .item(link("plain-org", "Organization"))
                    .item(BreadcrumbItem::new("plain-archived", "Archived"))
                    .item(BreadcrumbItem::new("plain-reports", "Reports").current()),
            ),
            Section::new("Sizes").children([Size::Md, Size::Sm].map(|size| {
                Breadcrumb::new(id(format_args!("bc-size-{}", size.name())))
                    .size(size)
                    .item(link(format_args!("size-org-{}", size.name()), "Organization").leading(Icon::Globe))
                    .item(link(format_args!("size-ws-{}", size.name()), "Workspace"))
                    .item(BreadcrumbItem::new(id(format_args!("size-cur-{}", size.name())), size.name()).current())
            })),
            Section::new("Separators").children(
                [(BreadcrumbSeparator::Slash, "Slash"), (BreadcrumbSeparator::Chevron, "Chevron")].map(
                    |(separator, name)| {
                        Breadcrumb::new(id(format_args!("bc-sep-{name}")))
                            .separator(separator)
                            .item(link(format_args!("sep-org-{name}"), "Organization"))
                            .item(link(format_args!("sep-team-{name}"), "Team"))
                            .item(BreadcrumbItem::new(id(format_args!("sep-cur-{name}")), name).current())
                    },
                ),
            ),
            Section::new("Overflow")
                .description(
                    "Middle items fold into the menu, from the left, until the trail fits. Drag the corner to resize.",
                )
                .child(
                    ResizeBox::new("bc-overflow-box").width(px(448.)).min_width(px(96.)).child(
                        Breadcrumb::new("bc-overflow")
                            .item(acme("overflow"))
                            .item(link("overflow-ws", "Workspace").leading(Icon::Globe))
                            .item(link("overflow-team", "Design team").leading(Icon::Users))
                            .item(link("overflow-projects", "Projects"))
                            .item(link("overflow-website", "Website"))
                            .item(link("overflow-pages", "Pages"))
                            .item(
                                BreadcrumbItem::new("overflow-settings", "Settings").leading(Icon::Settings).current(),
                            ),
                    ),
                ),
            Section::new("Max visible")
                .description("`max-visible` caps how many items show, even with room to spare.")
                .children([true, false].map(|keep_root| {
                    let key = if keep_root { "root" } else { "noroot" };
                    let mut trail = Breadcrumb::new(id(format_args!("bc-max-{key}")))
                        .max_visible(2)
                        .keep_root(keep_root)
                        .item(link(format_args!("max-{key}-ws"), "Workspace"));
                    for (ix, name) in TRAIL.into_iter().enumerate() {
                        trail = trail.item(link(format_args!("max-{key}-{ix}"), name));
                    }
                    trail.item(BreadcrumbItem::new(id(format_args!("max-{key}-logs")), "Logs").current())
                })),
            Section::new("Truncated").description("Long names shorten instead of wrapping.").child(
                Stack::row().w(px(256.)).child(
                    Breadcrumb::new("bc-truncated")
                        .item(link("trunc-ws", "A workspace with a very long name"))
                        .item(BreadcrumbItem::new("trunc-team", "A team with an even longer name").current()),
                ),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
