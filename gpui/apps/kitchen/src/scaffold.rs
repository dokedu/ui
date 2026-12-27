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
    DateTime,
    Navigation,
    Overlays,
    Feedback,
    Display,
    Layout,
    Components,
}

impl Group {
    pub const ALL: [Group; 11] = [
        Group::GettingStarted,
        Group::Foundations,
        Group::Actions,
        Group::Forms,
        Group::DateTime,
        Group::Navigation,
        Group::Overlays,
        Group::Feedback,
        Group::Display,
        Group::Layout,
        Group::Components,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Group::GettingStarted => "Getting started",
            Group::Foundations => "Foundations",
            Group::Actions => "Actions",
            Group::DateTime => "Date and time",
            Group::Layout => "Layout",
            Group::Components => "Components",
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

    column: bool,
    plain: bool,
    intro: bool,
    frame: Option<f32>,
    action: Option<AnyElement>,
    children: Vec<AnyElement>,
}

impl Section {
    pub fn new(title: &'static str) -> Self {
        Self { title, column: false, plain: false, intro: false, frame: None, action: None, children: Vec::new() }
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
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
    pub fn frame(mut self, height: f32) -> Self {
        self.frame = Some(height);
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
            .child(Text::new(self.title).tight().size(TextSize::Lg).weight(Weight::Medium).color(Fg::Strong));

        if self.intro && self.plain {
            return Stack::column().gap(Space::S3).children(self.children);
        }
        if self.plain {
            return Stack::column().gap(Space::S3).child(heading).children(self.children);
        }
        let show_heading = !self.intro || self.action.is_some();
        if let Some(action) = self.action {
            heading = Stack::row()
                .align(Align::End)
                .gap(Space::S4)
                .child(if self.intro { Stack::column().flex_1() } else { heading.flex_1() })
                .child(action);
        }
        let container = Stack::column().gap(Space::S3).children(show_heading.then_some(heading));
        if let Some(height) = self.frame {
            return container.child(
                Surface::layer(Layer::L0)
                    .outlined()
                    .radius(Radius::Xl)
                    .h(px(height))
                    .clip()
                    .row()
                    .align(Align::Stretch)
                    .children(self.children),
            );
        }
        let panel = Surface::layer(Layer::L1)
            .outlined()
            .radius(Radius::Xl)
            .p(Space::S8)
            .min_h(px(if self.intro { 288. } else { 144. }))
            .gap(Space::S3);
        let panel = panel.row().wrap().align(Align::Center).justify(Justify::Center);
        let panel = if self.column {
            // Dokedu wraps stacked rows in one flex column: the rows share a left edge, the block is centered
            panel.child(Stack::column().gap(Space::S3).align(Align::Start).children(self.children))
        } else {
            panel.children(self.children)
        };
        container.child(panel)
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

pub fn article_width(viewport: f32, wide: bool) -> f32 {
    let nav = if viewport >= 1024. { 240. } else { 0. };
    let inset = if viewport < 640. { 32. } else { 48. };
    (viewport - nav - inset).clamp(0., if wide { 1280. } else { 768. })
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

    let header =
        Stack::column()
            .gap(Space::S3)
            .mb(Space::S8)
            .child(Text::new(info.title).tight().size(TextSize::X3l).weight(Weight::Medium).color(Fg::Strong))
            .children((!info.description.is_empty()).then(|| {
                Text::new(info.description).leading(Leading::Relaxed).pretty().color(Fg::Subtle).max_w(px(672.))
            }));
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
    let mut adjacent = Stack::row().gap(Space::S4).align(Align::Start);
    adjacent = match previous {
        Some(p) => adjacent.child(Stack::row().flex_1().child(adjacent_link(p, "Previous", false))),
        None => adjacent.child(Stack::row().flex_1()),
    };
    adjacent = match next {
        Some(n) => adjacent.child(Stack::row().flex_1().child(adjacent_link(n, "Next", true))),
        None => adjacent.child(Stack::row().flex_1()),
    };
    let adjacent = if has_adjacent { Stack::column().mt(Space::S12).child(adjacent) } else { Stack::column() };

    if article_only() {
        return article_capture(header, sections, adjacent).into_any_element();
    }

    let width = f32::from(window.viewport_size().width);
    let wide = info.slug == "app-shell";
    let show_toc = !wide && width >= 1536. && !titles.is_empty();
    let gutter = if width < 640. { Space::S4 } else { Space::S6 };
    let wrap = |item: AnyElement| {
        Stack::row().w_full().justify(Justify::Center).flex_shrink_0().child(
            Stack::column().w_full().max_w(px(article_width(width, wide)) + gutter.px() * 2.).px(gutter).child(item),
        )
    };
    let padding = if width < 640. { Space::S8 } else { Space::S10 };
    let article = ScrollArea::new(SharedString::from(format!("page-{}", info.slug)))
        .fade((info.slug != "icons").then_some(Layer::L0))
        .track_scroll(&scroll)
        .size_full()
        .child(wrap(header.into_any_element()).pt(padding))
        .children(spaced(sections).map(wrap))
        .child(wrap(adjacent.into_any_element()).pb(padding));

    let toc = Stack::column()
        .scroll("toc")
        .max_h(window.viewport_size().height - px(144.))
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

    Stack::row()
        .relative()
        .size_full()
        .justify(Justify::Center)
        .align(Align::Start)
        .child(article)
        .children(show_toc.then(|| toc.absolute().right(px(24.)).top(px(0.))))
        .into_any_element()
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

/// The article column without scrolling, using the measured Vue article width without outer padding.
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
