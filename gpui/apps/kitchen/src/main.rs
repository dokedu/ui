//! The kitchen: every kit component in every variant, size and state. If it isn't here, it isn't in
//! the kit. Laid out like Dokedu UI's kitchen.
//!
//! The kitchen is an app like any other, so it may only use the kit: no `div`, no colors, no raw
//! styling. `cargo clippy` enforces that.
//!
//! Pages live in `pages/`, one file each, registered in `pages/mod.rs`.

mod pages;
mod scaffold;

use std::collections::HashMap;

use dokedu_ui::prelude::*;
use dokedu_ui::{SchemeChoice, scheme_choice, set_scheme};
use gpui_kit::{
    AnyView, AppContext as _, Bounds, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    TitlebarOptions, Window, WindowBounds, WindowOptions, point, px, size,
};
use scaffold::{Group, Navigator, PageInfo};

pub struct Kitchen {
    current: &'static str,
    views: HashMap<&'static str, AnyView>,
    query: Entity<InputState>,
    last_frame: Option<std::time::Instant>,
}

impl Kitchen {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        window.observe_window_appearance(|window, _| window.refresh()).detach();
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Search…"));
        // The navigation filters as you type
        cx.observe(&query, |_, _, cx| cx.notify()).detach();
        let me = cx.entity().downgrade();
        cx.set_global(Navigator(me));
        // `KITCHEN_PAGE=<slug>` opens that page first, so screenshots don't need clicks
        let wanted = std::env::var("KITCHEN_PAGE").unwrap_or_default().to_lowercase();
        let current = pages::ALL.iter().find(|p| p.slug == wanted).map(|p| p.slug).unwrap_or("overview");
        Self { current, views: HashMap::new(), query, last_frame: None }
    }

    pub fn go_to(&mut self, slug: &'static str, cx: &mut Context<Self>) {
        self.current = slug;
        cx.notify();
    }

    fn view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyView {
        let info = pages::find(self.current);
        self.views.entry(info.slug).or_insert_with(|| (info.build)(window, cx)).clone()
    }

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let schemes = [SchemeChoice::System, SchemeChoice::Light, SchemeChoice::Dark];
        let current = schemes.iter().position(|s| *s == scheme_choice(cx)).unwrap_or(0);
        Stack::row().h(px(64.)).flex_shrink_0().justify(Justify::Center).child(
            Stack::row()
                .w_full()
                .max_w(px(1280.))
                .px(Space::S6)
                .justify(Justify::Between)
                .child(
                    Stack::row()
                        .gap(Space::S2)
                        .child(Text::new("Dokedu UI").weight(Weight::Medium).color(Fg::Strong))
                        .child(Badge::new("GPUI").variant(BadgeVariant::Tag)),
                )
                .child(
                    Stack::row().gap(Space::S4).child(Input::new(&self.query).leading(Icon::Search).w(px(224.))).child(
                        Segmented::new("theme")
                            .item(SegmentedItem::icon(Icon::Monitor, "Auto"))
                            .item(SegmentedItem::icon(Icon::Sun, "Light"))
                            .item(SegmentedItem::icon(Icon::Moon, "Dark"))
                            .selected(current)
                            .on_change(move |ix: &usize, _, cx| set_scheme(schemes[*ix], cx)),
                    ),
                ),
        )
    }

    fn navigation(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.query.read(cx).value().to_lowercase();
        let query = query.trim().to_owned();
        let mut nav = Stack::column().w(px(224.)).h_full().flex_shrink_0().scroll("nav").py(Space::S8).pr(Space::S3);
        let mut any = false;
        for group in Group::ALL {
            let matching: Vec<&'static PageInfo> = pages::ordered()
                .into_iter()
                .filter(|p| p.group == group)
                .filter(|p| format!("{} {}", p.title, group.title()).to_lowercase().contains(&query))
                .collect();
            if matching.is_empty() {
                continue;
            }
            any = true;
            let mut column = Stack::column().gap(Space::S0_5).mb(Space::S5);
            if group != Group::GettingStarted {
                column = column.child(
                    Text::new(group.title())
                        .size(TextSize::Xs)
                        .weight(Weight::Medium)
                        .color(Fg::Weak)
                        .mx(Space::S2)
                        .mb(Space::S1_5),
                );
            }
            nav = nav.child(column.children(matching.into_iter().map(|page| {
                let slug = page.slug;
                Button::new(SharedString::from(format!("nav-{slug}")), page.title)
                    .variant(Variant::Ghost)
                    .spread()
                    .selected(slug == self.current)
                    .on_click(cx.listener(move |this, _, _, cx| this.go_to(slug, cx)))
            })));
        }
        if !any {
            nav = nav.child(Text::new("No pages found.").color(Fg::Subtle).mx(Space::S2).my(Space::S6));
        }
        nav
    }
}

impl Render for Kitchen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // `KITCHEN_FPS=1` redraws continuously and prints each frame's interval, for performance checks
        if std::env::var("KITCHEN_FPS").is_ok() {
            let now = std::time::Instant::now();
            if let Some(previous) = self.last_frame.replace(now) {
                eprintln!("frame {:.1}ms", (now - previous).as_secs_f64() * 1000.);
            }
            window.request_animation_frame();
        }
        let view = self.view(window, cx);
        if scaffold::article_only() {
            return Screen::new().child(Surface::layer(Layer::L1).size_full().child(view)).into_any_element();
        }
        Screen::new()
            .child(
                Surface::layer(Layer::L1).size_full().child(self.header(cx)).child(Separator::horizontal()).child(
                    Stack::row().flex_1().min_h_0().justify(Justify::Center).align(Align::Stretch).child(
                        Stack::row()
                            .w_full()
                            .max_w(px(1280.))
                            .px(Space::S6)
                            // The 32px between the sidebar and the page is padding inside the page's scroll area
                            // (scaffold.rs), so rings and shadows at the page's edge aren't clipped
                            .align(Align::Stretch)
                            .child(self.navigation(cx))
                            .child(Stack::row().flex_1().min_w_0().align(Align::Stretch).child(view)),
                    ),
                ),
            )
            .into_any_element()
    }
}

fn main() {
    gpui_kit::application().with_assets(dokedu_ui::Assets).run(|cx| {
        dokedu_ui::init(cx);
        // `KITCHEN_SCHEME=light|dark` overrides the system appearance
        match std::env::var("KITCHEN_SCHEME").as_deref() {
            Ok("light") => set_scheme(SchemeChoice::Light, cx),
            Ok("dark") => set_scheme(SchemeChoice::Dark, cx),
            _ => {}
        }
        // `KITCHEN_SCREENSHOT=1` (set by scripts/screenshot.sh) opens the window off-screen without
        // focusing it, so screenshots don't pop windows up or steal focus from whoever is working
        let screenshot = std::env::var("KITCHEN_SCREENSHOT").is_ok();
        let origin = if screenshot { point(px(-4000.), px(-4000.)) } else { point(px(80.), px(80.)) };
        // `KITCHEN_ARTICLE=1` renders only the article column in a tall window without a titlebar
        let article = scaffold::article_only();
        let window_size = if article {
            let height = std::env::var("KITCHEN_HEIGHT").ok().and_then(|h| h.parse().ok()).unwrap_or(6000.);
            // `KITCHEN_WIDTH` matches the article width of the page being compared (784, or 976 without "On
            // this page")
            let width = std::env::var("KITCHEN_WIDTH").ok().and_then(|w| w.parse().ok()).unwrap_or(784.);
            size(px(width), px(height))
        } else {
            size(px(1280.), px(880.))
        };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(origin, window_size))),
            titlebar: if article {
                None
            } else {
                Some(TitlebarOptions { title: Some("Dokedu UI · GPUI".into()), ..Default::default() })
            },
            focus: !screenshot,
            // Measuring frame times needs the inactive-window 30fps cap off
            inactive_frame_interval: if std::env::var("KITCHEN_FPS").is_ok() {
                None
            } else {
                Some(std::time::Duration::from_micros(33_333))
            },
            ..Default::default()
        };
        let opening = gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| Kitchen::new(window, cx)));
        cx.spawn(async move |cx| {
            opening.await.expect("open window");
            if !screenshot {
                cx.update(|cx| cx.activate(true));
            }
        })
        .detach();
    });
}
