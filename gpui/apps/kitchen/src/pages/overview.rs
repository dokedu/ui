use crate::scaffold::{Group, Navigator, PageInfo};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString, Window, px};

pub const INFO: PageInfo = PageInfo {
    slug: "overview",
    title: "Overview",
    group: Group::GettingStarted,
    description: "",
    build: |window, cx| {
        cx.new(|cx| OverviewPage {
            workspace: cx.new(|cx| InputState::new(window, cx).placeholder("Workspace name")),
            notify: true,
            archived: false,
        })
        .into()
    },
};

struct OverviewPage {
    workspace: Entity<InputState>,
    notify: bool,
    archived: bool,
}

fn tile() -> Surface {
    Surface::material(Material::Small).radius(Radius::Xl).min_h(px(208.)).min_w_0()
}

fn demo(content: impl IntoElement) -> Surface {
    tile().flex_1().align(Align::Center).justify(Justify::Center).p(Space::S6).child(content)
}

fn foundation(info: &PageInfo, description: &'static str, content: impl IntoElement) -> impl IntoElement {
    let slug = info.slug;
    tile().flex_1().child(
        Hover::new(SharedString::from(format!("tile-{slug}")))
            .radius(Radius::Xl)
            .full_width()
            .pressable(false)
            .on_click(move |_, _, cx| {
                let kitchen = cx.global::<Navigator>().0.clone();
                _ = kitchen.update(cx, |k, cx| k.go_to(slug, cx));
            })
            .child(
                Stack::column()
                    .w_full()
                    .min_h(px(208.))
                    .child(Stack::row().flex_1().p(Space::S6).justify(Justify::Center).child(content))
                    .child(
                        Stack::column()
                            .px(Space::S4)
                            .pb(Space::S3)
                            .child(Text::new(info.title).weight(Weight::Medium).color(Fg::Strong))
                            .child(Text::new(description).color(Fg::Subtle)),
                    ),
            ),
    )
}

fn color_sample() -> impl IntoElement {
    Stack::row().w_full().max_w(px(384.)).justify(Justify::Between).children(
        [Tone::Neutral, Tone::Info, Tone::Purple, Tone::Danger, Tone::Warning, Tone::Success].map(|tone| {
            Surface::clear()
                .w(px(48.))
                .h(px(48.))
                .radius(Radius::Full)
                .outlined()
                .align(Align::Center)
                .justify(Justify::Center)
                .child(Surface::tone(tone).radius(Radius::Full).w(px(24.)).h(px(24.)))
        }),
    )
}

fn type_sample() -> impl IntoElement {
    Stack::row()
        .relative()
        .gap(Space::S6)
        .justify(Justify::Center)
        .w(px(282.))
        .child(Artwork::new("guides.svg").absolute().inset_0().size_full())
        .child(
            Stack::row()
                .child(Text::new("A").size(TextSize::X6l).weight(Weight::Medium).color(Fg::Tone(Tone::Info)))
                .child(Text::new("a").size(TextSize::X6l).weight(Weight::Medium).color(Fg::Weak)),
        )
        .child(Text::new("Aa").size(TextSize::X6l).mono().color(Fg::Weak))
}

fn icon_sample() -> impl IntoElement {
    use Icon::*;
    use dokedu_ui::Space;
    let icons = [
        Inbox, Calendar, Users, Settings, Search, Bell, Folder, Sparkles, Star, Heart, Mail, Image, Music, Camera,
        Globe, Lock, Cloud, Link, Tag, Trash, Clock, ChartBar, MapPin, Home, Bookmark, Flag, Gift, Code, Layers, Send,
    ];
    Stack::column().w_full().max_w(px(448.)).gap(Space::S5).children(icons.chunks(10).map(|row| {
        Stack::row().justify(Justify::Between).children(row.iter().map(|icon| {
            icon.color(if matches!(icon, Calendar | Sparkles | Globe | MapPin | Layers) {
                Fg::Tone(Tone::Info)
            } else {
                Fg::Subtle
            })
        }))
    }))
}

fn shadow_sample() -> impl IntoElement {
    Stack::row().gap(Space::S3).children(
        [(40., Material::Small, Radius::Lg), (48., Material::Menu, Radius::Xl), (56., Material::Modal, Radius::Xl)]
            .map(|(side, material, radius)| Surface::material(material).radius(radius).w(px(side)).h(px(side))),
    )
}

fn directory(width: f32) -> impl IntoElement {
    let pages = super::ordered();
    let groups = Group::ALL
        .into_iter()
        .skip(1)
        .map(|group| (group, pages.iter().filter(|p| p.group == group).copied().collect::<Vec<_>>()))
        .filter(|(_, items)| !items.is_empty())
        .collect::<Vec<_>>();
    let columns = if width >= 896. {
        5
    } else if width >= 672. {
        3
    } else {
        2
    };
    let heights = groups.iter().map(|(_, items)| 48 + items.len() * 28).collect::<Vec<_>>();
    let mut limit = heights.iter().sum::<usize>().div_ceil(columns).max(*heights.iter().max().unwrap_or(&0));
    // Keep groups together, like CSS break-inside: avoid in balanced columns.
    while heights.iter().fold((1, 0), |(n, h), len| if h + len > limit { (n + 1, *len) } else { (n, h + len) }).0
        > columns
    {
        limit += 1;
    }
    let mut row = Stack::row().gap(Space::S6).align(Align::Start);
    let mut col = Stack::column().flex_1().gap(Space::S8);
    let mut height = 0;
    for ((group, items), len) in groups.into_iter().zip(heights) {
        if height + len > limit {
            row = row.child(col);
            col = Stack::column().flex_1().gap(Space::S8);
            height = 0;
        }
        height += len;
        col = col.child(
            Stack::column()
                .gap(Space::S2)
                .align(Align::Start)
                .child(Text::new(group.title()).size(TextSize::Xs).weight(Weight::Medium).color(Fg::Subtle))
                .children(items.into_iter().map(|page| {
                    Link::new(SharedString::from(format!("all-{}", page.slug)), page.title).quiet().on_click(
                        move |_, _, cx| {
                            let kitchen = cx.global::<Navigator>().0.clone();
                            _ = kitchen.update(cx, |k, cx| k.go_to(page.slug, cx));
                        },
                    )
                })),
        );
    }
    Stack::column()
        .gap(Space::S6)
        .child(Text::new("All components").tight().size(TextSize::Lg).weight(Weight::Medium).color(Fg::Strong))
        .child(row.child(col))
}

impl Render for OverviewPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = f32::from(window.viewport_size().width);
        let width = (viewport - if viewport >= 1024. { 240. } else { 0. } - if viewport >= 640. { 48. } else { 32. })
            .min(1152.);
        let wide = width >= 864.;
        let single = width < 512.;
        let size = if viewport < 640. { 48. } else { 56. };
        let hero = tile()
            .relative()
            .clip()
            .align(Align::Center)
            .justify(Justify::Center)
            .gap(Space::S8)
            .h(px(if wide { 420. } else { 320. }))
            .child(Artwork::new("grid.svg").absolute().w(px(600.)).h(px(420.)))
            .child(
                Stack::row().gap(Space::S4).child(Artwork::new("mark.svg").w(px(size)).h(px(size))).child(
                    Text::new("Dokedu UI").tight()
                        .size(if viewport < 640. { TextSize::X5l } else { TextSize::X6l })
                        .weight(Weight::Semibold)
                        .color(Fg::Strong)
                        .relative()
                        .top(px(4.)),
                ),
            )
            .child(crate::theme_picker("overview-theme", false, cx));
        let input = demo(Input::new(&self.workspace).w_full().max_w(px(224.)));
        let buttons = demo(
            Stack::column()
                .align(Align::Center)
                .gap(Space::S3)
                .child(Button::new("get-started", "Get started").variant(Variant::Solid).trailing(Icon::ArrowRight))
                .child(Button::new("read-docs", "Read the docs")),
        );
        let checks = demo(
            Stack::row()
                .gap(Space::S4)
                .child(Checkbox::new("notify").accessibility_label("Notify").checked(self.notify).on_change(
                    cx.listener(|this, checked, _, cx| {
                        this.notify = *checked;
                        cx.notify();
                    }),
                ))
                .child(Switch::new("archived").accessibility_label("Archived").checked(self.archived).on_change(
                    cx.listener(|this, checked, _, cx| {
                        this.archived = *checked;
                        cx.notify();
                    }),
                )),
        );
        let avatars = demo(AvatarGroup::new().size(Size::Lg).overflow(12).cutout(Layer::L2).children(
            [("Aaron Mahlke", "aaronmahlke"), ("Tom Härter", "tomhaerter"), ("Felix Hromadko", "felixhromadko")].map(
                |(name, file)| {
                    Avatar::new(name).size(Size::Lg).src(
                        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                            .join(format!("../../../playground/public/avatars/{file}.jpg")),
                    )
                },
            ),
        ));
        let column = || Stack::column().gap(Space::S1);
        let row = || Stack::row().gap(Space::S1).align(Align::Stretch);
        let mut tiles = if wide {
            let side = px((width - 12.) / 4.);
            column().child(
                row()
                    .child(column().w(side).child(input).child(checks))
                    .child(hero.flex_1())
                    .child(column().w(side).child(buttons).child(avatars)),
            )
        } else if single {
            column().child(hero).child(input).child(buttons).child(checks).child(avatars)
        } else {
            column().child(hero).child(row().child(input).child(buttons)).child(row().child(checks).child(avatars))
        };
        let colors = foundation(&super::colors::INFO, "Semantic tokens that switch with the theme.", color_sample());
        let typography =
            foundation(&super::typography::INFO, "Inter for text, JetBrains Mono for code.", type_sample());
        let icons = foundation(&super::icons::INFO, "Over 2,000 icons, drawn on one grid.", icon_sample());
        let shadows = foundation(&super::shadows::INFO, "Depth for cards, menus and dialogs.", shadow_sample());
        tiles = if single {
            tiles.child(colors).child(typography).child(icons).child(shadows)
        } else {
            tiles.child(row().child(colors).child(typography)).child(row().child(icons).child(shadows))
        };
        ScrollArea::new("overview").size_full().fade(Some(Layer::L0)).child(
            Stack::column()
                .w_full()
                .align(Align::Center)
                .py(if viewport < 640. { Space::S8 } else { Space::S10 })
                .child(Stack::column().w(px(width)).gap(Space::S16).child(tiles).child(directory(width))),
        )
    }
}
