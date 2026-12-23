//! The kitchen: every kit component in every variant, size and state. If it isn't here, it isn't in
//! the kit. Laid out like Dokedu UI's kitchen.
//!
//! The kitchen is an app like any other, so it may only use the kit: no `div`, no colors, no raw
//! styling. `cargo clippy` enforces that.
//!
//! Pages live in `pages/`, one file each, registered in `pages/mod.rs`.

mod assets;
mod pages;
mod scaffold;

use std::collections::HashMap;

use dokedu_ui::prelude::*;
use dokedu_ui::{SchemeChoice, scheme_choice, set_scheme};
use gpui_kit::{
    AnyView, AppContext as _, Bounds, Context, IntoElement, ParentElement as _, Render, SharedString, TitlebarOptions,
    Window, WindowBounds, WindowOptions, point, px, size,
};
use scaffold::{Group, Navigator};

pub struct Kitchen {
    current: &'static str,
    views: HashMap<&'static str, AnyView>,

    mobile_open: bool,

    last_frame: Option<std::time::Instant>,
}

impl Kitchen {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        window.observe_window_appearance(|window, _| window.refresh()).detach();
        let nav = Navigator(cx.entity().downgrade());
        cx.set_global(nav);
        // `KITCHEN_PAGE=<slug>` opens that page first, so screenshots don't need clicks
        let wanted = std::env::var("KITCHEN_PAGE").unwrap_or_default().to_lowercase();
        let current = pages::ALL.iter().find(|p| p.slug == wanted).map(|p| p.slug).unwrap_or("overview");
        Self { mobile_open: false, current, views: HashMap::new(), last_frame: None }
    }

    pub fn go_to(&mut self, slug: &'static str, cx: &mut Context<Self>) {
        self.current = slug;
        self.mobile_open = false;
        cx.notify();
    }

    fn view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyView {
        let info = pages::find(self.current);
        self.views.entry(info.slug).or_insert_with(|| (info.build)(window, cx)).clone()
    }

    fn header(&self, width: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let search = Button::new("search-docs", "Search…").placeholder().leading(Icon::Search).spread();
        let search = if width < 640. {
            search.w(px(128.))
        } else {
            search.w(px(224.)).trailing(Kbd::new(["mod", "k"]).size(Size::Sm))
        };
        let mut search = Command::new("docs-command", search)
            .shortcut("mod+k")
            .placeholder("Search components…")
            .empty("No pages found.");
        let pages = pages::ordered();
        for group in Group::ALL.into_iter().skip(1) {
            search = search.group(
                group.title(),
                pages.iter().filter(|p| p.group == group).map(|p| {
                    let slug = p.slug;
                    CommandItem::new(slug, p.title).keywords([slug, group.title()]).on_select(move |_, cx| {
                        let nav = cx.global::<Navigator>().0.clone();
                        _ = nav.update(cx, |this, cx| this.go_to(slug, cx));
                    })
                }),
            );
        }
        Stack::row()
            .h(px(64.))
            .flex_shrink_0()
            .px(Space::S5)
            .justify(Justify::Between)
            .child(
                Hover::new("home")
                    .hoverable(false)
                    .pressable(false)
                    .on_click(cx.listener(|this, _, _, cx| this.go_to("overview", cx)))
                    .child(
                        Stack::row()
                            .gap(Space::S2)
                            .child(Artwork::new("logo.svg").w(px(91.)).h(px(16.)))
                            .child(Badge::new("UI").variant(BadgeVariant::Tag)),
                    ),
            )
            .child(
                Stack::row()
                    .gap(if width < 640. { Space::S2 } else { Space::S4 })
                    .child(search)
                    .children((width >= 640.).then(|| theme_picker("theme", true, cx)))
                    .children((width < 1024.).then(|| {
                        Button::icon("open-nav", Icon::MoreHorizontal, "Open navigation").size(Size::Sm).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.mobile_open = true;
                                cx.notify();
                            }),
                        )
                    })),
            )
    }

    fn navigation(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut nav = Stack::column().w_full().gap(Space::S5).px(Space::S3).py(Space::S8);
        let pages = pages::ordered();
        for group in Group::ALL {
            if !pages.iter().any(|p| p.group == group) {
                continue;
            }
            let mut column = Stack::column().gap(Space::S0_5);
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
            nav =
                nav.child(column.children(pages.iter().filter(|p| p.group == group).map(|page| {
                    let slug = page.slug;
                    Hover::new(SharedString::from(format!("nav-{slug}")))
                        .full_width()
                        .pressable(false)
                        .active(slug == self.current)
                        .child(Stack::row().px(Space::S2).h(px(32.)).child(
                            Text::new(page.title).color(if self.current == slug { Fg::Strong } else { Fg::Subtle }),
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| this.go_to(slug, cx)))
                })));
        }
        nav
    }
}

fn theme_picker(id: &'static str, icons: bool, cx: &gpui_kit::App) -> Segmented {
    let schemes = [SchemeChoice::System, SchemeChoice::Light, SchemeChoice::Dark];
    let current = schemes.iter().position(|s| *s == scheme_choice(cx)).unwrap_or(0);
    let mut picker = Segmented::new(id);
    for (icon, label) in [(Icon::Monitor, "Auto"), (Icon::Sun, "Light"), (Icon::Moon, "Dark")] {
        picker = picker.item(if icons { SegmentedItem::icon(icon, label) } else { SegmentedItem::label(label) });
    }
    picker.selected(current).on_change(move |ix: &usize, _, cx| set_scheme(schemes[*ix], cx))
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
            return Screen::new().child(Surface::layer(Layer::L0).size_full().child(view)).into_any_element();
        }
        let width = f32::from(window.viewport_size().width);
        let drawer = (width < 1024.).then(|| {
            Drawer::new("docs-drawer", cx)
                .open(self.mobile_open)
                .title("Dokedu UI")
                .side(DrawerSide::Left)
                .size(DrawerSize::Sm)
                .on_open_change(cx.listener(|this, open, _, cx| {
                    this.mobile_open = *open;
                    cx.notify();
                }))
                .child(theme_picker("mobile-theme", true, cx))
                .child(self.navigation(cx))
        });
        Screen::new()
            .child(
                Surface::layer(Layer::L0)
                    .size_full()
                    .child(self.header(width, cx))
                    .child(
                        Stack::row()
                            .flex_1()
                            .min_h_0()
                            .align(Align::Stretch)
                            .children((width >= 1024.).then(|| {
                                ScrollArea::new("docs-nav")
                                    .fade(Some(Layer::L0))
                                    .w(px(240.))
                                    .flex_shrink_0()
                                    .child(self.navigation(cx))
                            }))
                            .child(Stack::row().flex_1().min_w_0().align(Align::Stretch).child(view)),
                    )
                    .children(drawer),
            )
            .into_any_element()
    }
}

fn main() {
    gpui_kit::application().with_assets(assets::KitchenAssets).run(|cx| {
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
            // Full-page comparisons pass the measured Vue article width.
            let width = std::env::var("KITCHEN_WIDTH").ok().and_then(|w| w.parse().ok()).unwrap_or(768.);
            size(px(width), px(height))
        } else {
            size(px(1280.), px(880.))
        };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(origin, window_size))),
            titlebar: if article || screenshot {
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

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{TestAppContext, test::TestWindowExt as _};

    #[gpui_kit::test]
    fn search_and_navigation_share_the_same_kitchen(cx: &mut TestAppContext) {
        let task = cx.update(|cx| {
            dokedu_ui::init(cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(0.), px(0.)),
                    size(px(1280.), px(880.)),
                ))),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |w, cx| cx.new(|cx| Kitchen::new(w, cx)))
        });
        cx.run_until_parked();
        let (window, kitchen) = cx.foreground_executor().block_on(task).unwrap();
        for action in ["search", "query", "select"] {
            cx.update_window(window, |_, w, cx| {
                w.render_frame(cx);
                match action {
                    "search" => w.press(if cfg!(target_os = "macos") { "cmd-k" } else { "ctrl-k" }, cx),
                    "query" => w.input("input otp", cx),
                    _ => w.press("enter", cx),
                }
                w.render_frame(cx);
            })
            .unwrap();
        }
        kitchen.read_with(cx, |k, _| assert_eq!(k.current, "input-otp"));
        cx.executor().advance_clock(std::time::Duration::from_millis(250));
        cx.update_window(window, |_, w, cx| {
            w.render_frame(cx);
            w.click("nav-button", cx);
            w.render_frame(cx);
        })
        .unwrap();
        kitchen.read_with(cx, |k, _| assert_eq!(k.current, "button"));
    }
    #[gpui_kit::test]
    fn theme_selection_and_live_editing_keep_slots_independent(cx: &mut TestAppContext) {
        use dokedu_ui::{PRESETS, theme_pair};
        let task = cx.update(|cx| {
            dokedu_ui::init(cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(0.), px(0.)),
                    size(px(1280.), px(880.)),
                ))),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |w, cx| cx.new(|cx| Kitchen::new(w, cx)))
        });
        cx.run_until_parked();
        let (window, kitchen) = cx.foreground_executor().block_on(task).unwrap();
        kitchen.update(cx, |k, cx| k.go_to("colors", cx));
        for action in ["light-theme-trigger", "down", "enter", "edit-dark", "theme-contrast", "right", "edit-dark"] {
            cx.update_window(window, |_, w, cx| {
                w.render_frame(cx);
                match action {
                    "down" | "enter" | "right" => w.press(action, cx),
                    "theme-contrast" => w.click(
                        gpui_kit::ElementId::NamedChild(gpui_kit::ElementId::from(action).into(), "thumb".into()),
                        cx,
                    ),
                    _ => w.click(action, cx),
                }
                w.render_frame(cx);
            })
            .unwrap();
            cx.run_until_parked();
            cx.executor().advance_clock(std::time::Duration::from_millis(250));
        }
        cx.update(|cx| {
            let pair = theme_pair(cx);
            assert_eq!(pair.light, PRESETS[1].1.light);
            assert_eq!(pair.dark.background, PRESETS[0].1.dark.background);
            assert_ne!(pair.dark.contrast, 50);
        });
    }
}
