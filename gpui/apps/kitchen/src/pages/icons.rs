//! Dokedu's grouped icon catalogue, with one shared tooltip and a fixed selection panel.

use std::time::Duration;

use dokedu_ui::prelude::*;
use gpui_kit::{
    AppContext as _, ClickEvent, ClipboardItem, Context, Entity, IntoElement, KeyboardButton, ParentElement as _,
    Render, ScrollHandle, Subscription, Window, px,
};

use crate::scaffold::{Group, PageInfo, Section, article_only, page, page_scroll};

pub const INFO: PageInfo = PageInfo {
    slug: "icons",
    title: "Icons",
    group: Group::Foundations,
    description: "Every icon in the kit, by group.",
    build: |window, cx| cx.new(|cx| IconsPage::new(window, cx)).into(),
};

pub struct IconsPage {
    filter: Entity<InputState>,
    icons: Vec<GalleryIcon>,
    searching: bool,
    reset_scroll: bool,
    selected: Option<GalleryIcon>,
    copied: bool,
    generation: usize,
    _subscriptions: [Subscription; 2],
}

impl IconsPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter icons…"));
        let changes = cx.subscribe(&filter, |this, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                let query = input.read(cx).value();
                this.icons = GalleryIcon::search(&query);
                this.searching = !query.trim().is_empty();
                this.reset_scroll = true;
                cx.notify();
            }
        });
        let escape = cx.observe_keystrokes(|this, event, _, cx| {
            if event.keystroke.key == "escape" && this.selected.take().is_some() {
                cx.notify();
            }
        });
        Self {
            filter,
            icons: GalleryIcon::all().to_vec(),
            searching: false,
            reset_scroll: false,
            selected: None,
            copied: false,
            generation: 0,
            _subscriptions: [changes, escape],
        }
    }

    fn copy_svg(&mut self, icon: GalleryIcon, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(icon.svg().to_owned()));
        self.copied = true;
        self.generation += 1;
        let generation = self.generation;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(1500)).await;
            _ = this.update(cx, |this, cx| {
                if this.generation == generation {
                    this.copied = false;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn details(&self, icon: GalleryIcon, width: f32, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let category = if icon.aliases.is_empty() {
            icon.category.to_owned()
        } else {
            format!("{}, also {}", icon.category, icon.aliases.join(", "))
        };
        let close = Button::icon("icon-close", Icon::Close, "Close").variant(Variant::Ghost).size(Size::Sm).on_click(
            cx.listener(|this, _, _, cx| {
                this.selected = None;
                cx.notify();
            }),
        );
        let copy = Button::new("icon-copy", if self.copied { "Copied" } else { "Copy SVG" })
            .variant(Variant::Solid)
            .size(Size::Sm)
            .flex_1()
            .on_click(cx.listener(move |this, _, _, cx| this.copy_svg(icon, cx)));
        let download =
            Button::new("icon-download", "Download").size(Size::Sm).leading(Icon::Download).flex_1().on_click(
                move |_, _, cx| {
                    let name = format!("{}.svg", icon.name);
                    let directory = std::env::home_dir().unwrap_or_default();
                    let result = cx.prompt_for_new_path(&directory, Some(&name));
                    cx.spawn(async move |_| {
                        if let Ok(Ok(Some(path))) = result.await
                            && let Err(error) = std::fs::write(path, icon.svg())
                        {
                            eprintln!("Cannot save {name}: {error}");
                        }
                    })
                    .detach();
                },
            );
        Surface::material(Material::Menu)
            .row()
            .radius(Radius::X2l)
            .p(Space::S2)
            .gap(Space::S3)
            .w(px(width.min(416.)))
            .align(Align::Stretch)
            .child(icon.preview())
            .child(
                Stack::column()
                    .flex_1()
                    .min_w_0()
                    .py(Space::S0_5)
                    .justify(Justify::Between)
                    .child(
                        Stack::row()
                            .align(Align::Start)
                            .gap(Space::S2)
                            .child(
                                Stack::column()
                                    .flex_1()
                                    .min_w_0()
                                    .pt(Space::S1)
                                    .gap(Space::S0_5)
                                    .child(Text::new(icon.name).truncate().weight(Weight::Medium).color(Fg::Strong))
                                    .child(Text::new(category).size(TextSize::Xs).truncate().color(Fg::Subtle)),
                            )
                            .child(Tooltip::new("icon-close-tip", "Close").trigger(close)),
                    )
                    .child(Stack::row().gap(Space::S2).child(copy).child(download)),
            )
    }

    fn grid(&self, scroll: &ScrollHandle, width: f32, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let columns = ((width + 4.) / 60.).floor().max(1.) as usize;
        let mut tips = TooltipGroup::new("icon-tips").side(Side::Bottom);
        let viewport = scroll.bounds();
        let top = scroll
            .bounds_for_item(2)
            .map_or(0., |item| f32::from(item.top() - viewport.top() + scroll.offset().y) + 40.);
        let mut y = top;
        let capture = article_only();
        let mut groups = Vec::new();
        // Keep each heading and the full height of its grid. Only visible rows
        // plus two rows either side need tile elements and event handlers.
        for icons in self.icons.chunk_by(|a, b| self.searching || a.category == b.category) {
            let title = if self.searching { "Results" } else { icons[0].category };
            let rows = icons.len().div_ceil(columns);
            y += 40.; // heading and gap
            let (first, last) = if capture {
                (0, rows)
            } else {
                let first = ((-y / 60.) as usize).saturating_sub(2).min(rows);
                let bottom = f32::from(viewport.size.height) + 120.;
                let last = (((bottom - y) / 60.).ceil() as usize).min(rows);
                (first, last)
            };
            for &icon in &icons[(first * columns).min(icons.len())..(last * columns).min(icons.len())] {
                let selected = self.selected.is_some_and(|s| s.tag == icon.tag);
                let tile = IconTile::new(icon.tag, icon.glyph).selected(selected).on_click(cx.listener(
                    move |this, event: &ClickEvent, _, cx| {
                        this.copied = false;
                        if selected && matches!(event, ClickEvent::Keyboard(k) if k.button == KeyboardButton::Enter) {
                            cx.write_to_clipboard(ClipboardItem::new_string(format!("<{} />", icon.tag)));
                        } else {
                            this.selected = (!selected).then_some(icon);
                        }
                        cx.notify();
                    },
                ));
                tips = tips.item(tile, icon.label());
            }
            groups.push((title, icons.len(), rows, first, last));
            y += rows as f32 * 60. - 4. + 40.;
        }
        tips.arrange(move |items| {
            let mut tiles = items.into_iter();
            let mut body = Stack::column().gap(Space::S10);
            for (title, count, rows, first, last) in groups {
                let heading = Stack::row()
                    .align(Align::Baseline)
                    .gap(Space::S2)
                    .child(Text::new(title).size(TextSize::Lg).weight(Weight::Medium).color(Fg::Strong))
                    .child(Text::new(count.to_string()).tabular().color(Fg::Weak));
                let mut grid = Stack::column().gap(Space::S1).h(px(rows as f32 * 60. - 4.));
                if first > 0 {
                    grid = grid.child(Stack::row().h(px(first as f32 * 60. - 4.)));
                }
                for row in first..last {
                    let n = columns.min(count - row * columns);
                    grid = grid.child(
                        Stack::row()
                            .justify(Justify::Between)
                            .children(tiles.by_ref().take(n))
                            .children((n..columns).map(|_| Stack::row().w(px(56.)))),
                    );
                }
                body = body.child(Stack::column().gap(Space::S3).child(heading).child(grid));
            }
            body.into_any_element()
        })
        .w_full()
    }
}

impl Render for IconsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scroll = page_scroll(INFO.slug, window, cx);
        let bounds = scroll.bounds();
        let bar = scroll.bounds_for_item(1);
        // Use the active page's handle: navigating away can discard keyed scroll state.
        if std::mem::take(&mut self.reset_scroll)
            && let Some(bar) = bar
        {
            let mut offset = scroll.offset();
            offset.y = offset.y.max(bounds.top() - bar.top() + px(12.));
            scroll.set_offset(offset);
        }
        let viewport = f32::from(window.viewport_size().width);
        let available = viewport - if viewport>=1024. {240.} else {0.};
        let width = if article_only() { viewport } else {crate::scaffold::article_width(viewport, false)};
        let left = px((available-width)/2.);
        let stuck = bar.is_some_and(|b| b.top() + scroll.offset().y <= bounds.top() + px(12.));
        if bar.is_none() && !article_only() {
            window.request_animation_frame();
        }
        let search = || Input::new(&self.filter).leading(Icon::Search).w_full();
        let mut sections = vec![Section::intro().child(Stack::column().h(px(36.)).children((!stuck).then(search)))];
        if self.icons.is_empty() {
            sections.push(
                Section::intro()
                    .child(EmptyState::new("No icons found").description("Try another name.").icon(Icon::Search)),
            );
        } else {
            sections.push(Section::intro().child(self.grid(&scroll, width, cx)));
        }
        if self.selected.is_some() {
            sections.push(Section::intro().child(Stack::row().h(px(144.))));
        }
        let content = page(&INFO, sections, window, cx);
        if article_only() {
            return content.into_any_element();
        }
        let mut root = Stack::column().relative().size_full().child(content);
        if stuck {
            root = root.child(
                Surface::layer(Layer::L0)
                    .absolute()
                    .top(px(0.))
                    .left(left)
                    .w(px(width))
                    .pt(Space::S3)
                    .pb(Space::S1)
                    .child(search()),
            );
        }
        if let Some(icon) = self.selected {
            root = root.child(
                Stack::row()
                    .absolute()
                    .bottom(px(16.))
                    .left(left)
                    .w(px(width))
                    .justify(Justify::Center)
                    .child(self.details(icon, width, cx)),
            );
        }
        root.into_any_element()
    }
}
