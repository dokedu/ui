//! The frame every kitchen page uses: header, sections, "On this page" and previous/next links.
//!
//! A page is a file in `pages/` with an `INFO` constant and a view whose `render` returns
//! `page(&INFO, sections, window, cx)`. Register it in `pages/mod.rs`.

use dokedu_ui::prelude::*;
use gpui_kit::{
    AnyElement, AnyView, App, Global, IntoElement, ParentElement, ScrollHandle, SharedString, WeakEntity, Window, px,
};

/// Navigation groups, in sidebar order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// The overview; listed first, without a heading.
    GettingStarted,
    Foundations,
    Actions,
    Forms,
    Navigation,
    Overlays,
    Feedback,
    Display,
}

impl Group {
    pub const ALL: [Group; 8] = [
        Group::GettingStarted,
        Group::Foundations,
        Group::Actions,
        Group::Forms,
        Group::Navigation,
        Group::Overlays,
        Group::Feedback,
        Group::Display,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Group::GettingStarted => "Getting started",
            Group::Foundations => "Foundations",
            Group::Actions => "Actions",
            Group::Forms => "Forms",
            Group::Navigation => "Navigation",
            Group::Overlays => "Overlays",
            Group::Feedback => "Feedback",
            Group::Display => "Display",
        }
    }
}

/// A kitchen page: where it sits in the navigation and how to build its view.
pub struct PageInfo {
    /// Lowercase, hyphenated; also the value for `KITCHEN_PAGE`.
    pub slug: &'static str,
    pub title: &'static str,
    pub group: Group,
    pub description: &'static str,
    pub build: fn(&mut Window, &mut App) -> AnyView,
}

/// The kitchen view, so page links can switch pages. Set once at startup.
pub struct Navigator(pub WeakEntity<crate::Kitchen>);

impl Global for Navigator {}

fn navigate(slug: &'static str, _: &mut Window, cx: &mut App) {
    if let Some(kitchen) = cx.try_global::<Navigator>().map(|n| n.0.clone()) {
        _ = kitchen.update(cx, |kitchen, cx| kitchen.go_to(slug, cx));
    }
}

/// One labelled example: a title, an optional description, and the example centered in a panel.
pub struct Section {
    title: &'static str,
    description: Option<&'static str>,
    column: bool,
    plain: bool,
    intro: bool,
    children: Vec<AnyElement>,
}

impl Section {
    pub fn new(title: &'static str) -> Self {
        Self { title, description: None, column: false, plain: false, intro: false, children: Vec::new() }
    }
    pub fn description(mut self, description: &'static str) -> Self {
        self.description = Some(description);
        self
    }
    /// Untitled content before the first section, like Dokedu's intro paragraphs. Not listed in "On this
    /// page".
    pub fn intro() -> Self {
        let mut section = Self::new("");
        section.intro = true;
        section.plain = true;
        section
    }
    /// An untitled example panel before the named sections.
    pub fn example() -> Self {
        Self { plain: false, ..Self::intro() }
    }
    /// Content without the centered example panel, for documentation like token tables and link grids.
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }
    /// Stacks the examples vertically instead of wrapping them in a row.
    pub fn column(mut self) -> Self {
        self.column = true;
        self
    }

    fn render(self) -> impl IntoElement {
        let mut heading = Stack::column()
            .gap(Space::S0_5)
            .child(Text::new(self.title).size(TextSize::Lg).weight(Weight::Medium).color(Fg::Strong));
        if let Some(description) = self.description {
            heading = heading.child(Text::new(description).color(Fg::Subtle));
        }
        if self.intro && self.plain {
            return Stack::column().gap(Space::S3).children(self.children);
        }
        if self.plain {
            return Stack::column().gap(Space::S3).child(heading).children(self.children);
        }
        let panel = Surface::layer(Layer::L1).outlined().radius(Radius::Xl).p(Space::S8).min_h(px(144.)).gap(Space::S3);
        let panel = panel.row().wrap().align(Align::Center).justify(Justify::Center);
        let panel = if self.column {
            // Dokedu wraps stacked rows in one flex column: the rows share a left edge, the block is centered
            panel.child(Stack::column().gap(Space::S3).align(Align::Start).children(self.children))
        } else {
            panel.children(self.children)
        };
        Stack::column().gap(Space::S3).children((!self.intro).then_some(heading)).child(panel)
    }
}

impl ParentElement for Section {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// The page's scroll handle. Its items are the header (0), then each section in order, so a page can read
/// where a section is and what's on screen (the icons page renders only the visible rows).
pub fn page_scroll(slug: &str, window: &mut Window, cx: &mut App) -> ScrollHandle {
    window
        .use_keyed_state(SharedString::from(format!("page-scroll-{slug}")), cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone()
}

/// Renders a page: its header, sections, previous/next links, and "On this page".
pub fn page(info: &PageInfo, sections: Vec<Section>, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let scroll = page_scroll(info.slug, window, cx);
    // Intro sections come first and aren't listed; section items in the scroll list start after the header
    // and the intros
    let intros = sections.iter().filter(|s| s.intro).count();
    let titles: Vec<&'static str> = sections.iter().filter(|s| !s.intro).map(|s| s.title).collect();
    // `KITCHEN_SCROLL_TO=<section title>` scrolls there once, for screenshots of lower sections
    let scrolled = window.use_keyed_state(SharedString::from(format!("page-scrolled-{}", info.slug)), cx, |_, _| false);
    if !*scrolled.read(cx) {
        scrolled.update(cx, |s, _| *s = true);
        // `KITCHEN_SCROLL_Y=<px>` starts the page scrolled that far down
        if let Some(y) = std::env::var("KITCHEN_SCROLL_Y").ok().and_then(|y| y.parse::<f32>().ok()) {
            scroll.set_offset(gpui_kit::point(px(0.), px(-y)));
        }
        let wanted = std::env::var("KITCHEN_SCROLL_TO").unwrap_or_default();
        if let Some(ix) = titles.iter().position(|t| t.eq_ignore_ascii_case(&wanted)) {
            scroll.scroll_to_top_of_item(ix + 1 + intros);
        }
    }
    // Dokedu's overview isn't in the page sequence, so it has no previous/next links
    let (previous, next) = neighbours(info.slug);
    let has_adjacent = previous.is_some() || next.is_some();

    let show_source = window.use_keyed_state(SharedString::from(format!("page-source-{}", info.slug)), cx, |_, _| {
        // `KITCHEN_SOURCE=1` opens the code panel, for screenshots
        std::env::var("KITCHEN_SOURCE").is_ok()
    });
    let source = crate::pages::source(info.slug);
    let source_open = *show_source.read(cx);

    let mut title_row = Stack::row().wrap().gap(Space::S3).justify(Justify::Between).child(
        Text::new(if info.slug == "overview" { "Build with Dokedu UI" } else { info.title })
            .size(TextSize::X3l)
            .weight(Weight::Medium)
            .color(Fg::Strong),
    );
    // Dokedu's overview has no source to show
    if !source.is_empty() && info.slug != "overview" {
        let toggle = show_source.clone();
        title_row = title_row.child(
            Button::new("page-view-code", if source_open { "Hide code" } else { "View code" })
                .size(Size::Sm)
                .variant(Variant::Soft)
                .on_click(move |_, _, cx| {
                    toggle.update(cx, |open, cx| {
                        *open = !*open;
                        cx.notify();
                    })
                }),
        );
    }
    // Dokedu: a 12px gap inside the header, 32px below it
    let mut header = Stack::column()
        .gap(Space::S3)
        .mb(Space::S8)
        .child(Text::new(info.group.title()).size(TextSize::Xs).weight(Weight::Medium).color(Fg::Weak))
        .child(title_row)
        .child(Text::new(info.description).leading(Leading::Relaxed).pretty().color(Fg::Subtle).max_w(px(672.)));
    if source_open {
        let file = format!("pages/{}.rs", info.slug.replace('-', "_"));
        header = header.child(
            Surface::layer(Layer::L0)
                .outlined()
                .radius(Radius::Xl)
                .mt(Space::S5)
                .child(
                    Stack::row()
                        .justify(Justify::Between)
                        .px(Space::S4)
                        .py(Space::S2)
                        .child(Text::new(file).mono().size(TextSize::Xs).color(Fg::Subtle))
                        .child(
                            Button::new("page-copy-code", "Copy code").size(Size::Sm).variant(Variant::Ghost).on_click(
                                move |_, _, cx| {
                                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(source.to_string()))
                                },
                            ),
                        ),
                )
                .child(Separator::horizontal())
                .child(
                    Stack::column()
                        .scroll(SharedString::from(format!("page-source-scroll-{}", info.slug)))
                        .max_h(px(512.))
                        .p(Space::S4)
                        .child(Text::new(source).mono().size(TextSize::Xs).color(Fg::Strong)),
                ),
        );
    }

    let adjacent_link = |page: &'static PageInfo, label: &'static str, end: bool| {
        Hover::new(SharedString::from(format!("page-{}", label.to_lowercase())))
            .radius(Radius::Lg)
            .full_width()
            .on_click(move |_, window, cx| navigate(page.slug, window, cx))
            .child(
                Stack::column()
                    .w_full()
                    .gap(Space::S1)
                    .p(Space::S3)
                    .align(if end { Align::End } else { Align::Start })
                    .child(Text::new(label).size(TextSize::Xs).color(Fg::Weak))
                    .child(Text::new(page.title).weight(Weight::Medium).color(Fg::Strong)),
            )
    };
    // Dokedu: 48px above, a top border, 24px padding, two equal columns
    let mut adjacent = Stack::row().gap(Space::S4).align(Align::Start).pt(Space::S6);
    adjacent = match previous {
        Some(p) => adjacent.child(Stack::row().flex_1().child(adjacent_link(p, "Previous", false))),
        None => adjacent.child(Stack::row().flex_1()),
    };
    adjacent = match next {
        Some(n) => adjacent.child(Stack::row().flex_1().child(adjacent_link(n, "Next", true))),
        None => adjacent.child(Stack::row().flex_1()),
    };
    let adjacent = if has_adjacent {
        Stack::column().mt(Space::S12).child(Separator::horizontal()).child(adjacent)
    } else {
        Stack::column()
    };

    if article_only() {
        return article_capture(header, sections, adjacent).into_any_element();
    }

    let article = Stack::column()
        .id(SharedString::from(format!("page-{}", info.slug)))
        .scroll(SharedString::from(format!("page-{}", info.slug)))
        .track_scroll(&scroll)
        .flex_1()
        .min_w_0()
        .h_full()
        .py(Space::S10)
        // A scroll area clips everything outside it, so the gaps beside the article are padding inside it:
        // rings and shadows that reach past the content's edge (a ring swatch, a focus ring) stay visible
        .pl(Space::S8)
        .pr(if titles.is_empty() { Space::S0 } else { Space::S8 })
        .child(header)
        .children(spaced(sections))
        .child(adjacent);

    let titles_empty = titles.is_empty();
    let toc = Stack::column()
        .w(px(160.))
        .flex_shrink_0()
        .pt(Space::S10)
        .gap(Space::S3)
        .child(Text::new("On this page").size(TextSize::Xs).weight(Weight::Medium).color(Fg::Strong))
        .child(Stack::row().align(Align::Stretch).child(Separator::vertical()).child(
            Stack::column().gap(Space::S0).align(Align::Start).children(titles.into_iter().enumerate().map(
                |(ix, title)| {
                    let scroll = scroll.clone();
                    Link::new(SharedString::from(format!("toc-{ix}")), title)
                        .quiet()
                        .size(TextSize::Xs)
                        // Dokedu's column is 160px with a 12px indent; long titles wrap inside it
                        .max_w(px(148.))
                        .ml(Space::S3)
                        .my(Space::S1_5)
                        .on_click(move |_, window, _| {
                            // The header is item 0, then the intros
                            scroll.scroll_to_top_of_item(ix + 1 + intros);
                            window.refresh();
                        })
                },
            )),
        ));

    if titles_empty {
        return Stack::row().size_full().child(article).into_any_element();
    }
    Stack::row().size_full().align(Align::Start).child(article).child(toc).into_any_element()
}

/// Each section as its own child (so "On this page" can scroll to it), 40px apart like Dokedu's sections.
fn spaced(sections: Vec<Section>) -> impl Iterator<Item = AnyElement> {
    sections.into_iter().enumerate().map(|(ix, section)| {
        let top = if ix == 0 { Space::S0 } else { Space::S10 };
        Stack::column().pt(top).child(section.render()).into_any_element()
    })
}

/// `KITCHEN_ARTICLE=1`: only the article column, at full length, for parity captures against Dokedu.
pub fn article_only() -> bool {
    std::env::var("KITCHEN_ARTICLE").is_ok()
}

/// The article column without scrolling, sized like Dokedu's (784px wide, no outer padding).
/// The window is sized to the article (`KITCHEN_WIDTH`), so the article fills it.
/// `KITCHEN_OFFSET=<px>` shifts it up, to capture pages taller than one screenshot in parts.
fn article_capture(header: impl IntoElement, sections: Vec<Section>, adjacent: impl IntoElement) -> impl IntoElement {
    let offset: f32 = std::env::var("KITCHEN_OFFSET").ok().and_then(|o| o.parse().ok()).unwrap_or(0.);
    Stack::column().w_full().relative().top(px(-offset)).child(header).children(spaced(sections)).child(adjacent)
}

/// The pages before and after `slug` in navigation order.
fn neighbours(slug: &str) -> (Option<&'static PageInfo>, Option<&'static PageInfo>) {
    // Like Dokedu's sequence: the overview isn't part of it, so Colors has no "Previous"
    let order: Vec<&'static PageInfo> = crate::pages::ordered().into_iter().filter(|p| p.slug != "overview").collect();
    let ix = order.iter().position(|p| p.slug == slug);
    match ix {
        Some(ix) => (ix.checked_sub(1).map(|i| order[i]), order.get(ix + 1).copied()),
        None => (None, None),
    }
}
