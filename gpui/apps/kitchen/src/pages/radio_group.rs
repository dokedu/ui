use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "radio-group",
    title: "Radio group",
    group: Group::Forms,
    description: "Pick one option from a short list.",
    build: |_, cx| cx.new(|_| RadioGroupPage::default()).into(),
};

pub struct RadioGroupPage {
    example: SharedString,
    cards: [SharedString; 8],
    error_plan: Option<SharedString>,
    role: SharedString,
    view: SharedString,
    plan: Option<SharedString>,
}

impl Default for RadioGroupPage {
    fn default() -> Self {
        let mut cards = std::array::from_fn(|_| "team".into());
        cards[Plans::Disabled as usize] = "free".into();
        Self {
            example: "member".into(),
            cards,
            error_plan: None,
            role: "member".into(),
            view: "list".into(),
            plan: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Plans {
    Cards,
    Icons,
    Stacked,
    Joined,
    JoinedRow,
    Titles,
    Tones,
    Disabled,
}

impl Plans {
    fn group(self, selected: &[SharedString], cx: &mut Context<RadioGroupPage>) -> Section {
        let title = match self {
            Self::Cards => "Cards",
            Self::Icons => "Cards with icons",
            Self::Stacked => "Stacked",
            Self::Joined => "Joined",
            Self::JoinedRow => "Joined side by side",
            Self::Titles => "Without description",
            Self::Tones => "With tone icons",
            Self::Disabled => "Disabled card",
        };
        let mut group = RadioGroup::new(title).cards();
        if matches!(self, Self::Joined | Self::JoinedRow) {
            group = group.joined();
        }
        if matches!(self, Self::Stacked | Self::Joined | Self::Tones) {
            group = group.max_w(px(448.));
        } else {
            group = group.horizontal();
        }
        for (value, label, description, icon, tone) in [
            ("free", "Free", "For trying things out on your own", Icon::User, Tone::Success),
            ("team", "Team", "Up to 20 members and shared workspaces", Icon::Users, Tone::Info),
            (
                "organization",
                "Organization",
                "Unlimited teams, single sign-on and audit logs",
                Icon::Building,
                Tone::Purple,
            ),
        ] {
            let mut item = RadioItem::new(value, label);
            if self == Self::Disabled && value == "organization" {
                item = item.disabled(true).description("Contact sales to unlock this plan");
            } else if self != Self::Titles {
                item = item.description(description);
            }
            item = match self {
                Self::Icons | Self::Stacked | Self::Joined | Self::Titles => item.leading(icon),
                Self::Tones => item.leading(ToneIcon::new(icon).tone(tone).variant(ToneIconVariant::Soft)),
                _ => item,
            };
            group = group.item(item);
        }
        Section::new(title).child(group.value(selected[self as usize].clone()).on_change(cx.listener(
            move |this, value: &SharedString, _, cx| {
                this.cards[self as usize] = value.clone();
                cx.notify();
            },
        )))
    }
}
impl Render for RadioGroupPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = vec![
            Section::example().child(
                RadioGroup::new("example")
                    .item(RadioItem::new("member", "Member"))
                    .item(RadioItem::new("admin", "Admin"))
                    .item(RadioItem::new("owner", "Owner"))
                    .value(self.example.clone())
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                        this.example = value.clone();
                        cx.notify();
                    })),
            ),
            Section::new("Vertical").child(
                RadioGroup::new("vertical")
                    .item(RadioItem::new("member", "Member"))
                    .item(RadioItem::new("admin", "Admin"))
                    .item(RadioItem::new("owner", "Owner").disabled(true))
                    .value(self.role.clone())
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                        this.role = value.clone();
                        cx.notify();
                    })),
            ),
            Section::new("Horizontal").child(
                RadioGroup::new("horizontal")
                    .horizontal()
                    .item(RadioItem::new("list", "List"))
                    .item(RadioItem::new("board", "Board"))
                    .item(RadioItem::new("calendar", "Calendar").suffix("(beta)"))
                    .value(self.view.clone())
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                        this.view = value.clone();
                        cx.notify();
                    })),
            ),
            Section::new("Disabled group").child(
                RadioGroup::new("disabled")
                    .disabled(true)
                    .item(RadioItem::new("list", "List"))
                    .item(RadioItem::new("board", "Board"))
                    .value(SharedString::from("list")),
            ),
            Plans::Cards.group(&self.cards, cx),
            Plans::Icons.group(&self.cards, cx),
            Plans::Stacked.group(&self.cards, cx),
            Plans::Joined.group(&self.cards, cx),
            Plans::JoinedRow.group(&self.cards, cx),
            Plans::Titles.group(&self.cards, cx),
            Plans::Tones.group(&self.cards, cx),
            Plans::Disabled.group(&self.cards, cx),
            Section::new("In a field").column().child(
                Stack::column().gap(Space::S4).w(px(288.)).child(
                    Field::new().label("Plan").description("You can change it later").control(
                        RadioGroup::new("field-plan")
                            .item(RadioItem::new("team", "Team"))
                            .item(RadioItem::new("organization", "Organization"))
                            .value(self.plan.clone())
                            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                                this.plan = Some(value.clone());
                                cx.notify();
                            })),
                    ),
                ),
            ),
            Section::new("Error").child({
                let mut field = Field::new().label("Plan").w(px(288.));
                if self.error_plan.is_none() {
                    field = field.error("Choose a plan");
                }
                field.control(
                    RadioGroup::new("error-plan")
                        .item(RadioItem::new("team", "Team"))
                        .item(RadioItem::new("organization", "Organization"))
                        .value(self.error_plan.clone())
                        .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                            this.error_plan = Some(value.clone());
                            cx.notify();
                        })),
                )
            }),
        ];
        page(&INFO, sections, window, cx)
    }
}
