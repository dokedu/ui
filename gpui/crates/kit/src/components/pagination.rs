//! Page numbers with previous and next. Pages start at 1. `total` counts items, not pages.
//!
//! The first and last page always show (unless `show_edges(false)`); `sibling_count` pages sit on each
//! side of the current one, and the gaps between become "…".
//!
//! ```ignore
//! Pagination::new("results")
//!     .total(240)
//!     .items_per_page(20)
//!     .page(self.page)
//!     .on_change(cx.listener(|this, page: &usize, _, cx| { this.page = *page; cx.notify() }))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle, halo};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled, Window, base, div, prelude::*, px,
};

use crate::components::icon::{Chevron, ChevronDirection, icon_svg};
use crate::theme::colors;
use crate::tokens::{Material, Radius, Size};

type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A slot in the page list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Page(usize),
    Gap,
}

/// The visible pages, like reka-ui's: with edges, the list always has `2 * siblings + 5` slots once there
/// are that many pages, so it doesn't change width as the current page moves.
pub(crate) fn slots(current: usize, pages: usize, siblings: usize, edges: bool) -> Vec<Slot> {
    if pages == 0 {
        return Vec::new();
    }
    let current = current.clamp(1, pages);
    if !edges {
        let start = current.saturating_sub(siblings).max(1);
        let end = (current + siblings).min(pages);
        return (start..=end).map(Slot::Page).collect();
    }
    let total_slots = siblings * 2 + 5;
    if pages <= total_slots {
        return (1..=pages).map(Slot::Page).collect();
    }
    let left = current.saturating_sub(siblings).max(1);
    let right = (current + siblings).min(pages);
    let left_gap = left > 3;
    let right_gap = right < pages - 2;
    let edge_run = 3 + 2 * siblings;
    let mut out = Vec::new();
    match (left_gap, right_gap) {
        (false, true) => {
            out.extend((1..=edge_run).map(Slot::Page));
            out.push(Slot::Gap);
            out.push(Slot::Page(pages));
        }
        (true, false) => {
            out.push(Slot::Page(1));
            out.push(Slot::Gap);
            out.extend((pages + 1 - edge_run..=pages).map(Slot::Page));
        }
        _ => {
            out.push(Slot::Page(1));
            out.push(Slot::Gap);
            out.extend((left..=right).map(Slot::Page));
            out.push(Slot::Gap);
            out.push(Slot::Page(pages));
        }
    }
    out
}

#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    page: usize,
    total: usize,
    items_per_page: usize,
    sibling_count: usize,
    show_edges: bool,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler>,
    layout: LayoutStyle,
}

impl Pagination {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            page: 1,
            total: 0,
            items_per_page: 10,
            sibling_count: 1,
            show_edges: true,
            size: Size::Md,
            disabled: false,
            on_change: None,
            layout: LayoutStyle::default(),
        }
    }
    /// The current page, from 1.
    pub fn page(mut self, page: usize) -> Self {
        self.page = page;
        self
    }
    /// The number of items, not pages.
    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }
    pub fn items_per_page(mut self, count: usize) -> Self {
        self.items_per_page = count.max(1);
        self
    }
    /// Pages shown on each side of the current one. 1 by default.
    pub fn sibling_count(mut self, count: usize) -> Self {
        self.sibling_count = count;
        self
    }
    /// Always shows the first and last page. On by default.
    pub fn show_edges(mut self, show: bool) -> Self {
        self.show_edges = show;
        self
    }
    /// `Md` (32px) or `Sm` (28px).
    pub fn size(mut self, size: Size) -> Self {
        self.size = match size {
            Size::Lg => Size::Md,
            Size::Inline => Size::Sm,
            other => other,
        };
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Layout for Pagination {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Pagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let pages = self.total.div_ceil(self.items_per_page).max(1);
        let current = self.page.clamp(1, pages);
        let height = self.size.height();
        let pad = if self.size == Size::Sm { px(4.) } else { px(6.) };
        let on_change = self.on_change.clone();
        let disabled = self.disabled;
        // Base pagination guards every request: disabled, out of range, or already the current page
        let state = base::PaginationState::new(current, pages).disabled(disabled).on_change(move |page, w, cx| {
            if let Some(h) = &on_change {
                h(&page, w, cx)
            }
        });
        let id = self.id.clone();

        let button = |key: SharedString,
                      target: Option<usize>,
                      selected: bool,
                      label: Option<String>,
                      chevron: Option<ChevronDirection>,
                      window: &mut Window,
                      cx: &mut App|
         -> AnyElement {
            let off = disabled || target.is_none();
            let el_id = ElementId::NamedChild(id.clone().into(), key.clone());
            let focus = window
                .use_keyed_state(ElementId::NamedChild(el_id.clone().into(), "focus".into()), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            let show_ring = focus.is_focused(window) && window.last_input_was_keyboard();
            let text = if selected { c.fg_strong } else { c.fg_subtle };
            let (hover_text, hover, active) = (c.fg_strong, c.tint, c.tint_strong);
            let state = state.clone();
            let mut b = base::Button::new(el_id)
                .track_focus(&focus)
                .selected(selected)
                .disabled(off)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .h(height)
                .min_w(height)
                .px(pad)
                .rounded(Radius::Lg.px())
                .body_text(crate::typography(cx))
                .line_height(px(20.))
                .text_color(text)
                .when(off, |b| b.opacity(0.4))
                .when(!off && selected, |b| b.hover(move |s| s.text_color(hover_text)))
                .when(!off && !selected, |b| {
                    b.hover(move |s| s.text_color(hover_text).bg(hover)).active(move |s| s.bg(active))
                })
                .on_click(move |_, w, cx| {
                    if let Some(page) = target {
                        state.request_page(page, w, cx);
                    }
                });
            if selected {
                b = b
                    .bg(c.layer[2])
                    .shadow(c.material_shadows(Material::Small))
                    .child(c.material_edge(Radius::Lg.px(), None));
            }
            if let Some(direction) = chevron {
                b = b
                    .accessibility_label(if direction == ChevronDirection::Left {
                        "Previous page"
                    } else {
                        "Next page"
                    })
                    .child(icon_svg(Chevron::path(direction), text));
            }
            if let Some(label) = label {
                b = b
                    .font_features(gpui_kit::FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])))
                    .child(super::wrapped_text::label(label.into(), false));
            }
            if show_ring {
                b = b.child(halo(Radius::Lg.px(), 0., 2., c.ring_strong));
            }
            b.into_any_element()
        };

        let mut row =
            base::Pagination::new(self.id.clone(), state.clone()).flex().flex_none().items_center().gap(px(4.));
        row = row.child(button(
            "previous".into(),
            state.previous_page(),
            false,
            None,
            Some(ChevronDirection::Left),
            window,
            cx,
        ));
        for (ix, slot) in slots(current, pages, self.sibling_count, self.show_edges).into_iter().enumerate() {
            row = row.child(match slot {
                Slot::Page(page) => button(
                    SharedString::from(format!("page-{page}")),
                    Some(page),
                    page == current,
                    Some(page.to_string()),
                    None,
                    window,
                    cx,
                ),
                Slot::Gap => div()
                    .id(ElementId::NamedChild(self.id.clone().into(), format!("gap-{ix}").into()))
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(height)
                    .min_w(height)
                    .body_text(crate::typography(cx))
                    .text_color(c.fg_weak)
                    .child(super::wrapped_text::label("…".into(), false))
                    .into_any_element(),
            });
        }
        row =
            row.child(button("next".into(), state.next_page(), false, None, Some(ChevronDirection::Right), window, cx));
        self.layout.apply(row)
    }
}

#[cfg(test)]
mod tests {
    use super::{Slot, Slot::*, slots};

    fn pages(s: &[Slot]) -> String {
        s.iter()
            .map(|s| match s {
                Page(p) => p.to_string(),
                Gap => "…".into(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn keeps_edges_and_siblings_like_reka() {
        assert_eq!(pages(&slots(1, 3, 1, true)), "1 2 3");
        assert_eq!(pages(&slots(4, 24, 1, true)), "1 2 3 4 5 … 24");
        assert_eq!(pages(&slots(10, 24, 1, true)), "1 … 9 10 11 … 24");
        assert_eq!(pages(&slots(23, 24, 1, true)), "1 … 20 21 22 23 24");
        assert_eq!(pages(&slots(4, 24, 0, true)), "1 … 4 … 24");
        assert_eq!(pages(&slots(5, 10, 1, false)), "4 5 6");
    }
}
