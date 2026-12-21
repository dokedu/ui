//! The type system: families, the size scale, weights and tabular numbers, after Dokedu's typography page.
//!
//! Also home to the token row the foundations pages share: a live preview, the token with its value, and when
//! to use it.

use dokedu_ui::prelude::*;
use gpui_kit::{AnyElement, AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "typography",
    title: "Typography",
    group: Group::Foundations,
    description: "Font families, sizes and weights.",
    build: |_, cx| cx.new(|_| TypographyPage).into(),
};

pub struct TypographyPage;

/// One row on a foundations page, like Dokedu's `k-token-row`: the preview, the token and its value in a 208px
/// column, and the description. Three columns with 24px between them and 20px above and below.
pub struct TokenRow {
    compact: bool,
    mono:bool,
    token: &'static str,
    value: Option<&'static str>,
    description: Option<&'static str>,
}

impl TokenRow {
    pub fn new(token: &'static str) -> Self {
        Self { mono:false,compact: false, token, value: None, description: None }
    }
    pub fn mono(mut self)->Self {self.mono=true; self}
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
    pub fn value(mut self, value: &'static str) -> Self {
        self.value = Some(value);
        self
    }
    pub fn description(mut self, description: &'static str) -> Self {
        self.description = Some(description);
        self
    }
    pub fn preview(self, preview: impl IntoElement) -> AnyElement {
        let mut name = Stack::column()
            .flex_shrink_0()
            .gap(Space::S0_5)
            .child(Text::new(self.token).mono().weight(Weight::Medium).color(Fg::Strong));
        if let Some(value) = self.value {
            let value=Text::new(value).color(Fg::Weak); name=name.child(if self.mono {value.mono()} else {value});
        }
        let mut about = Stack::column().min_w_0();
        if let Some(description) = self.description {
            let text=Text::new(description).leading(Leading::Relaxed).pretty().color(Fg::Subtle); about=about.child(if self.mono{text.mono()} else {text});
        }
        if self.compact {
            return Stack::column()
                .gap(Space::S3)
                .py(Space::S5)
                .child(Stack::row().child(preview))
                .child(name)
                .child(about)
                .into_any_element();
        }
        Stack::row()
            .w_full()
            .gap(Space::S6)
            .py(Space::S5)
            .child(Stack::row().flex_1().min_w_0().child(preview))
            .child(name.w(px(208.)))
            .child(about.flex_1())
            .into_any_element()
    }
}

/// Rows with a hairline between each pair, like Tailwind's `divide-y`.
pub fn divided(rows: impl IntoIterator<Item = AnyElement>) -> impl IntoElement {
    let mut column = Stack::column().w_full();
    for (ix, row) in rows.into_iter().enumerate() {
        if ix > 0 {
            column = column.child(Separator::horizontal().subtle());
        }
        column = column.child(row);
    }
    column
}


impl Render for TypographyPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let row = |token| TokenRow::new(token).compact(window.viewport_size().width < px(640.));
        let families = [
            (false, "Sans", "font-sans", "Inter", "Default interface and document text."),
            (true, "Mono", "font-mono", "JetBrains Mono", "Code, tokens, and fixed-width values."),
        ];
        let sizes = [
            (TextSize::X3l, "3XL 30", "text-3xl", "30px / 36px", "Page titles."),
            (TextSize::X2l, "2XL 24", "text-2xl", "24px / 32px", "Large headings and empty-state titles."),
            (TextSize::Xl, "XL 20", "text-xl", "20px / 28px", "Subheadings and prominent introductions."),
            (TextSize::Lg, "Large 18", "text-lg", "18px / 28px", "Section headings, card and dialog titles."),
            (TextSize::Base, "Base 16", "text-base", "16px / 24px", "Longer reading text."),
            (
                TextSize::Sm,
                "Small 14",
                "text-sm",
                "14px / 20px",
                "Default body text, button labels, inputs, and navigation.",
            ),
            (TextSize::Xs, "Extra small 12", "text-xs", "12px / 16px", "Captions, badges, and metadata."),
        ];
        let weights = [
            (
                Weight::Regular,
                "Normal",
                "font-normal",
                "400",
                "Default interface and document text, buttons, labels, and inputs.",
            ),
            (Weight::Medium, "Medium", "font-medium", "500", "Headings, titles, and emphasized labels."),
            (Weight::Semibold, "Semibold", "font-semibold", "600", "Rare emphasis that needs stronger hierarchy."),
        ];
        let sections = vec![
            Section::new("Family").plain().child(divided(families.map(|(mono, name, token, value, about)| {
                let sample = Text::new(name).size(TextSize::Base).color(Fg::Strong);
                let row = row(token).value(value).description(about);
                if mono { row.mono().preview(sample.mono()) } else { row.preview(sample) }
            }))),
            Section::new("Type scale").plain().child(divided(sizes.map(|(size, name, token, value, about)| {
                row(token)
                    .value(value)
                    .description(about)
                    .preview(Text::new(name).size(size).color(Fg::Strong).truncate())
            }))),
            Section::new("Weight").plain().child(divided(weights.map(|(weight, name, token, value, about)| {
                row(token).value(value).description(about).preview(Text::new(name).weight(weight).color(Fg::Strong))
            }))),
            Section::new("Numbers").plain().child(divided([row("tabular-nums")
                .value("Equal-width digits")
                .description("Counts, prices, dates, and anything that changes in place or lines up in columns.")
                .preview(Text::new("1,284.50").tabular().color(Fg::Strong))])),
        ];
        page(&INFO, sections, window, cx)
    }
}
