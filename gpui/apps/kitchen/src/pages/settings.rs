use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use gpui_kit::{Entity, SharedString};

pub const INFO: PageInfo = PageInfo {
    slug: "settings",
    title: "Settings",
    description: "Pages of settings: a header, titled sections and cards of rows.",
    group: Group::Layout,
    build: |w, cx| cx.new(|cx| Preferences::new(true, w, cx)).into(),
};
pub(super) const PEOPLE: [&str; 7] =
    ["Alex Morgan", "Sam Lee", "Robin Park", "Jordan Diaz", "Taylor Kim", "Casey Brooks", "Morgan Reed"];
pub(super) const ROLES: [&str; 5] = ["Owner", "Admin", "Member", "Member", "Guest"];
pub(super) const PAGES: [&str; 5] = ["General", "Workspace members", "Billing", "Profile", "Account notifications"];
pub(super) fn title(page: &str) -> &str {
    match page {
        "Workspace members" => "Members",
        "Account notifications" => "Notifications",
        other => other,
    }
}

pub(super) struct Preferences {
    gallery: bool,
    pub(super) page: &'static str,
    fields: [Entity<InputState>; 6],
    flags: [bool; 5],
    choices: [Option<SharedString>; 3],
}
fn notify_button(id: &'static str, label: &'static str, message: &'static str) -> Button {
    Button::new(id, label).on_click(move |_, _, cx| {
        toast(Toast::new(message), cx);
    })
}
fn row(label: &'static str, desc: &'static str) -> SettingsRow {
    SettingsRow::new(label).description(desc)
}
fn valid_slug(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

impl Preferences {
    pub(super) fn new(gallery: bool, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let fields = [
            if gallery { "Northwind" } else { "Acme" },
            if gallery { "northwind" } else { "acme" },
            "billing@example.com",
            "Alex Morgan",
            "alex@example.com",
            "",
        ]
        .map(|v| {
            let input = cx.new(|cx| {
                InputState::new(w, cx).default_value(v).placeholder(if v.is_empty() { "Workspace name" } else { "" })
            });
            cx.observe(&input, |_, _, cx| cx.notify()).detach();
            input
        });
        Self {
            gallery,
            page: "General",
            fields,
            flags: [true, true, !gallery, true, false],
            choices: [Some("English".into()), Some("Member".into()), (!gallery).then(|| "Europe/Berlin".into())],
        }
    }
    fn toggle(&self, id: &'static str, i: usize, label: &'static str, cx: &Context<Self>) -> Switch {
        Switch::new(id).accessibility_label(label).checked(self.flags[i]).on_change(cx.listener(
            move |this, v, _, cx| {
                this.flags[i] = *v;
                cx.notify()
            },
        ))
    }
    fn select(&self, id: &'static str, i: usize, cx: &Context<Self>) -> Select {
        let options = match i {
            0 => ["English", "German", "French"],
            1 => ["Admin", "Member", "Guest"],
            _ => ["UTC", "Europe/Berlin", "America/New York"],
        };
        Select::new(id)
            .options(options.map(|v| SelectOption::new(v, v)))
            .value(self.choices[i].clone())
            .placeholder("Choose a time zone")
            .on_change(cx.listener(move |this, v: &SharedString, _, cx| {
                this.choices[i] = Some(v.clone());
                cx.notify()
            }))
    }
    fn timezone(&self, id: &'static str, cx: &Context<Self>) -> SettingsRow {
        row("Time zone", "For digests and due dates.").responsive(id).control(self.select(id, 2, cx))
    }
    fn members(&self, all: bool) -> SettingsGroup {
        let n = if all { 4 } else { 3 };
        SettingsGroup::new()
            .header(
                row("Members", if all { "4 people" } else { "People with access to this workspace." }).child(
                    notify_button("invite-member", "Invite member", "Invite member")
                        .size(Size::Sm)
                        .variant(Variant::Ghost)
                        .leading(Icon::Plus),
                ),
            )
            .child(List::new().my(Space::S1).rows((0..n).map(|i| {
                let name = PEOPLE[i];
                let email = format!("{}@example.com", name.split_whitespace().next().unwrap().to_lowercase());
                ListRow::new(("settings-member", i))
                    .leading(Avatar::new(name).size(Size::Sm))
                    .title(name)
                    .description(email)
                    .trailing(Text::new(ROLES[i]).color(Fg::Subtle))
            })))
    }
    fn invites(&self) -> SettingsGroup {
        let mut heading = row("Invites", "People who haven't joined yet.");
        if self.gallery {
            heading = heading.child(Button::new("invite", "Invite").leading(Icon::Plus).size(Size::Sm));
        }
        SettingsGroup::new().header(heading).child(
            List::new().my(Space::S1).status(
                EmptyState::new("No open invites").description("People you invite show up here.").icon(Icon::Mail),
            ),
        )
    }
    fn general(&self, cx: &Context<Self>) -> Settings {
        let name = self.fields[0].read(cx).value().to_string();
        let invalid_name = name.trim().is_empty();
        let invalid_slug = !valid_slug(&self.fields[1].read(cx).value());
        let mut identity = SettingsGroup::new();
        if self.gallery {
            identity = identity.child(
                row("Logo", "Shown in the sidebar and in emails.")
                    .child(Avatar::new(name).square())
                    .child(Button::new("upload-logo", "Upload").size(Size::Sm)),
            );
        }
        let mut label = SettingsRow::new("Name").responsive("name");
        if invalid_name {
            label = label.error("A workspace needs a name.");
        }
        let mut url = row("URL", "Members sign in at this address.").responsive("url");
        if invalid_slug {
            url = url.error("Use lowercase letters, numbers and hyphens.");
        }
        identity = identity.child(label.control(Input::new(&self.fields[0]))).child(
            url.control(Input::new(&self.fields[1]).prefix(if self.gallery { "dokedu.app/" } else { "example.com/" })),
        );
        let profile = row(
            "Public profile",
            if self.gallery {
                "Anyone with the link can see the workspace name and logo."
            } else {
                "Anyone with the link can see the workspace name."
            },
        )
        .control(self.toggle("public", 0, "Public profile", cx));
        let language = row("Language", "For emails and new members.")
            .responsive("language")
            .control(self.select("language", 0, cx));
        let settings = Settings::new().header("General", "How the workspace looks to its members.");
        let settings = if self.gallery {
            settings.child(identity).child(SettingsGroup::new().child(profile).child(language))
        } else {
            settings.readable().child(identity.child(profile).child(language)).child(self.members(false))
        };
        settings.child(
            SettingsSection::new("Danger zone").mt(Space::S8).description("These changes can't be undone.").child(
                SettingsGroup::new().child(
                    row("Delete workspace", "Removes the workspace, its members and all data.")
                        .child(notify_button("delete", "Delete workspace", "Delete workspace").tone(Tone::Danger)),
                ),
            ),
        )
    }
    fn embedded(&self, cx: &Context<Self>) -> Settings {
        let settings = Settings::new().readable();
        match self.page {
            "Workspace members" => settings
                .header("Members", "Who has access to the workspace, and what they can do.")
                .child(
                    SettingsGroup::new().child(
                        row("Default role", "For people who join with a link.")
                            .responsive("default-role")
                            .control(self.select("default-role", 1, cx)),
                    ),
                )
                .child(self.members(true))
                .child(self.invites()),
            "Billing" => settings
                .header("Billing", "The plan, payment and invoices of the workspace.")
                .child(
                    SettingsGroup::new()
                        .child(row("Plan", "Team, billed monthly for 8 seats.").child(notify_button(
                            "plan",
                            "Change plan",
                            "Change plan",
                        )))
                        .child(
                            row("Billing email", "Invoices go to this address.")
                                .responsive("billing-email")
                                .control(Input::new(&self.fields[2])),
                        )
                        .child(row("Payment method", "Visa ending in 4242.").child(notify_button(
                            "payment",
                            "Update",
                            "Update payment method",
                        ))),
                )
                .child(SettingsGroup::new().header(SettingsRow::new("Invoices")).child(
                    List::new().my(Space::S1).rows(["October", "September", "August"].into_iter().enumerate().map(
                        |(i, month)| {
                            ListRow::new(("invoice", i))
                                .title(month)
                                .description(if i == 2 { "€180.00" } else { "€240.00" })
                                .trailing(
                                    Button::new(("download", i), "Download")
                                        .size(Size::Sm)
                                        .variant(Variant::Ghost)
                                        .on_click(move |_, _, cx| {
                                            toast(Toast::new(format!("{month} invoice")), cx);
                                        }),
                                )
                        },
                    )),
                )),
            "Profile" => settings.header("Profile", "How you appear to others in the workspace.").child(
                SettingsGroup::new()
                    .child(
                        row("Picture", "Shown next to your name.")
                            .child(Avatar::new(self.fields[3].read(cx).value().to_string()))
                            .child(notify_button("picture", "Upload", "Upload picture").size(Size::Sm)),
                    )
                    .child(SettingsRow::new("Name").responsive("profile-name").control(Input::new(&self.fields[3])))
                    .child(
                        row("Email", "For sign-in and notifications.")
                            .responsive("email")
                            .control(Input::new(&self.fields[4])),
                    )
                    .child(self.timezone("profile-zone", cx)),
            ),
            "Account notifications" => {
                settings
                    .header("Notifications", "What reaches you, and where.")
                    .child(
                        SettingsSection::new("Email").mt(Space::S4).child(
                            SettingsGroup::new()
                                .child(
                                    row("Daily digest", "A summary of the day, every morning.").control(self.toggle(
                                        "digest",
                                        1,
                                        "Daily digest",
                                        cx,
                                    )),
                                )
                                .child(
                                    row("Product updates", "News about features, a few times a year.")
                                        .control(self.toggle("updates", 4, "Product updates", cx)),
                                ),
                        ),
                    )
                    .child(
                        SettingsSection::new("In the app").mt(Space::S8).child(
                            SettingsGroup::new()
                                .child(
                                    row("Mentions and replies", "When someone mentions you or replies to you.")
                                        .control(self.toggle("mentions", 2, "Mentions and replies", cx)),
                                )
                                .child(
                                    row("Assigned to you", "When a conversation is assigned to you.")
                                        .control(self.toggle("assigned", 3, "Assigned to you", cx)),
                                ),
                        ),
                    )
            }
            _ => self.general(cx),
        }
    }
}
impl Render for Preferences {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.gallery {
            return self.embedded(cx).into_any_element();
        }
        let group = || SettingsGroup::new().max_w(px(576.));
        let digest = |id| {
            row("Email digest", "A summary of the day, every morning.").control(self.toggle(id, 1, "Email digest", cx))
        };
        let mentions =
            |id| row("Mentions", "Notify me when someone mentions me.").control(self.toggle(id, 2, "Mentions", cx));
        let icon = |icon| ToneIcon::new(icon).variant(ToneIconVariant::Outline).size(ToneIconSize::Lg);
        let sections = vec![
            Section::example().child(self.general(cx)),
            Section::new("Inline and responsive").child(
                Stack::column()
                    .w_full()
                    .gap(Space::S4)
                    .child(group().child(digest("wide-digest")).child(self.timezone("wide-zone", cx)))
                    .child(
                        SettingsGroup::new()
                            .max_w(px(320.))
                            .child(digest("narrow-digest"))
                            .child(self.timezone("narrow-zone", cx)),
                    ),
            ),
            Section::new("Leading").child(
                group()
                    .child(
                        row("Payment method", "Visa ending in 4242, expires 08/28.")
                            .leading(icon(Icon::CreditCard))
                            .child(Button::new("update", "Update").size(Size::Sm)),
                    )
                    .child(
                        row("Email", "alex@example.com")
                            .leading(icon(Icon::Mail))
                            .child(Button::new("manage", "Manage").size(Size::Sm)),
                    )
                    .child(row("Alex Morgan", "Owner").leading(Avatar::new("Alex Morgan").size(Size::Lg))),
            ),
            Section::new("Error").child(
                group()
                    .child(
                        SettingsRow::new("Name")
                            .responsive("error-name")
                            .error("A workspace needs a name.")
                            .control(Input::new(&self.fields[5])),
                    )
                    .child(mentions("error-mentions").error("Turn on email first.")),
            ),
            Section::new("Inset").child(group().child(digest("inset-digest")).child(mentions("inset-mentions"))),
            Section::new("Full")
                .child(group().full_separator().child(digest("full-digest")).child(mentions("full-mentions"))),
            Section::new("Group header").child(
                group()
                    .header(row("Notifications", "Where updates reach you."))
                    .child(digest("header-digest"))
                    .child(mentions("header-mentions")),
            ),
            Section::new("Section").child(
                Settings::new().max_w(px(576.)).child(
                    SettingsSection::new("Notifications")
                        .description("Where updates reach you.")
                        .child(group().child(digest("section-digest"))),
                ),
            ),
            Section::new("List").child(self.members(false).max_w(px(576.))),
            Section::new("Empty list").child(self.invites().max_w(px(576.))),
        ];
        page(&INFO, sections, w, cx).into_any_element()
    }
}
#[test]
fn workspace_slugs_are_ascii_and_nonempty() {
    assert!(valid_slug("team-42"));
    for invalid in ["", "Team", "a b", "a/b", "a_b", "ä"] {
        assert!(!valid_slug(invalid));
    }
}
