//! Every glyph in the kit in one grid, after Dokedu's icons page: a filter, 56px tiles that copy their code,
//! and a tooltip naming each one.

use std::time::Duration;

use dokedu_ui::prelude::*;
use gpui_kit::{
    AnyElement, AppContext as _, ClipboardItem, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Subscription, Window, px,
};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "icons",
    title: "Icons",
    group: Group::Foundations,
    description: "Every icon in the kit, used as its own component. Click one to copy its code.",
    build: |window, cx| cx.new(|cx| IconsPage::new(window, cx)).into(),
};

/// Tiles per row at the article's 784px width: 56px tiles spread edge to edge with at least 4px between,
/// like Dokedu's `grid-cols-[repeat(auto-fill,3.5rem)] justify-between gap-1`.
const COLUMNS: usize = 16;

pub struct IconsPage {
    filter: Entity<InputState>,
    glyphs: Vec<Glyph>,
    copied: Option<Glyph>,
    /// The glyph copied last, whose check keeps fading out after `copied` clears.
    last_copied: Option<Glyph>,
    generation: usize,
    _filter_changes: Subscription,
}

impl IconsPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter icons…"));
        let changes = cx.subscribe(&filter, |this, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                let query = input.read(cx).value();
                this.glyphs = Glyph::all().into_iter().filter(|g| g.matches(&query)).collect();
                cx.notify();
            }
        });
        Self { filter, glyphs: Glyph::all(), copied: None, last_copied: None, generation: 0, _filter_changes: changes }
    }

    /// Copies a glyph's code and shows the check for a second, like Dokedu's `copiedDuring: 1000`.
    fn copy(&mut self, glyph: Glyph, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(glyph.code()));
        self.copied = Some(glyph);
        self.last_copied = Some(glyph);
        self.generation += 1;
        let generation = self.generation;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(1000)).await;
            _ = this.update(cx, |this, cx| {
                if this.generation == generation {
                    this.copied = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

/// A tile row is 56px tall with 4px between rows.
const ROW_PITCH: f32 = 60.;
const GAP: f32 = 4.;
/// Rows built beyond the visible ones, so fast scrolling doesn't show empty space for a frame.
const OVERSCAN: usize = 2;

fn scroll_handle(window: &mut Window, cx: &mut Context<IconsPage>) -> gpui_kit::ScrollHandle {
    crate::scaffold::page_scroll(INFO.slug, window, cx)
}

/// The range of grid rows that intersect the page's viewport (plus overscan).
///
/// `ScrollHandle::bounds_for_item` reports the grid's place in the unscrolled content, so its distance from
/// the viewport's top is its content position whatever the scroll offset. Until a layout exists the first
/// screenful is built and another frame requested. Parity captures (which don't scroll) build everything.
fn visible_rows(scroll: &gpui_kit::ScrollHandle, total: usize, window: &mut Window) -> (usize, usize) {
    if crate::scaffold::article_only() {
        return (0, total);
    }
    // Page items: header 0, filter 1, grid 2; the grid's wrapper adds the 40px section gap above it
    let Some(item) = scroll.bounds_for_item(2) else {
        window.request_animation_frame();
        return (0, total.min(20));
    };
    let viewport = scroll.bounds();
    let grid_top = f32::from(item.top() - viewport.top()) + 40.;
    let scrolled = -f32::from(scroll.offset().y);
    let above = (scrolled - grid_top).max(0.);
    let below = (scrolled + f32::from(viewport.size.height) - grid_top).max(0.);
    let first = ((above / ROW_PITCH) as usize).saturating_sub(OVERSCAN).min(total);
    let last = ((below / ROW_PITCH).ceil() as usize + OVERSCAN).min(total).max(first);
    (first, last)
}

impl Render for IconsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let glyphs = &self.glyphs;
        let search = Stack::row().child(Input::new(&self.filter).leading(Icon::Search).w(px(320.)));
        let body: AnyElement = if glyphs.is_empty() {
            EmptyState::new("No icons found").description("Try another name.").icon(Icon::Search).into_any_element()
        } else {
            // Thousands of tiles with a tooltip each are too many to rebuild every frame (scrolling re-renders the page),
            // so only the rows on screen are built; spacers keep the grid's full height. Dokedu does the same
            // with `content-visibility: auto`.
            let rows: Vec<&[Glyph]> = glyphs.chunks(COLUMNS).collect();
            let total = rows.len();
            let scroll = scroll_handle(window, cx);
            let (first, last) = visible_rows(&scroll, total, window);
            // One tooltip follows the hovered tile, like Dokedu's: a tooltip per tile is far heavier
            let mut group = TooltipGroup::new("icon-tips").side(Side::Bottom).delay(Duration::from_millis(300));
            let visible = &rows[first..last];
            for &glyph in visible.iter().flat_map(|r| r.iter()) {
                let code = SharedString::from(glyph.code());
                let tile = IconTile::new(SharedString::from(format!("tile-{code}")), glyph)
                    .copied(self.copied == Some(glyph))
                    .settling(self.last_copied == Some(glyph))
                    .on_click(cx.listener(move |this, _, _, cx| this.copy(glyph, cx)));
                group = group.item(tile, code);
            }
            let lengths: Vec<usize> = visible.iter().map(|r| r.len()).collect();
            group
                .arrange(move |tiles| {
                    let mut tiles = tiles.into_iter();
                    let mut grid = Stack::column().w_full().gap(Space::S1);
                    if first > 0 {
                        grid = grid.child(Stack::row().h(px(first as f32 * ROW_PITCH - GAP)));
                    }
                    for len in lengths {
                        let mut row: Vec<AnyElement> = tiles.by_ref().take(len).collect();
                        // The last row keeps the grid's columns
                        while row.len() < COLUMNS {
                            row.push(Stack::row().w(px(56.)).into_any_element());
                        }
                        grid = grid.child(Stack::row().w_full().justify(Justify::Between).children(row));
                    }
                    if last < total {
                        grid = grid.child(Stack::row().h(px((total - last) as f32 * ROW_PITCH - GAP)));
                    }
                    grid.into_any_element()
                })
                .w_full()
                .into_any_element()
        };
        // Dokedu: the filter bar and the grid are separate blocks, 40px apart
        let sections = vec![Section::intro().child(search), Section::intro().child(body)];
        page(&INFO, sections, window, cx)
    }
}
