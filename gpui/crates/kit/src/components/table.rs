//! Tables compose kit elements in shared columns. The owner supplies data in display order.
use super::{Button, Chevron, ChevronDirection, Icon, ScrollArea, Variant, icon::icon_svg, wrapped_text::label};
use crate::typography::BodyText as _;
use crate::{
    Radius, Size,
    theme::{Colors, colors},
};
use foundation::{Layout, LayoutStyle};
use gpui_kit::StatefulInteractiveElement as _;
use gpui_kit::base::ElementExt as _;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement, Pixels, RenderOnce,
    ScrollHandle, SharedString, Styled, Window, base, div, prelude::*, px, relative,
};
use std::{collections::HashSet, hash::Hash};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableSort {
    #[default]
    None,
    Ascending,
    Descending,
}
impl TableSort {
    pub fn next(self) -> Self {
        if self == Self::Ascending { Self::Descending } else { Self::Ascending }
    }
}

/// Selection survives filtering and paging. The header only reflects visible keys.
pub struct TableSelection<K>(HashSet<K>);
impl<K> Default for TableSelection<K> {
    fn default() -> Self {
        Self(HashSet::new())
    }
}
impl<K: Eq + Hash> TableSelection<K> {
    pub fn count(&self) -> usize {
        self.0.len()
    }
    pub fn has(&self, key: &K) -> bool {
        self.0.contains(key)
    }
    pub fn all(&self, page: &[K]) -> bool {
        !page.is_empty() && page.iter().all(|k| self.has(k))
    }
    pub fn some(&self, page: &[K]) -> bool {
        !self.all(page) && page.iter().any(|k| self.has(k))
    }
    pub fn toggle(&mut self, key: K, selected: bool) {
        if selected {
            self.0.insert(key);
        } else {
            self.0.remove(&key);
        }
    }
    pub fn toggle_all(&mut self, page: impl IntoIterator<Item = K>, selected: bool) {
        for k in page {
            self.toggle(k, selected)
        }
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.0.iter()
    }
}

#[derive(IntoElement)]
pub struct TableSelectionBar {
    count: usize,
    clear: Button,
    size: Size,
    children: Vec<AnyElement>,
    layout: LayoutStyle,
}
impl TableSelectionBar {
    pub fn new(id: impl Into<ElementId>, count: usize) -> Self {
        Self {
            count,
            clear: Button::new(id, "Clear").variant(Variant::Ghost),
            size: Size::Md,
            children: vec![],
            layout: LayoutStyle::default(),
        }
    }
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
    pub fn on_clear(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.clear = self.clear.on_click(f);
        self
    }
}
impl Layout for TableSelectionBar {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}
impl ParentElement for TableSelectionBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}
impl RenderOnce for TableSelectionBar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(w, cx);
        self.layout.apply(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.))
                .min_w_0()
                .child(
                    div()
                        .mr(px(4.))
                        .text_color(c.fg_strong)
                        .child(label(format!("{} selected", self.count).into(), false)),
                )
                .children(self.children)
                .child(div().ml_auto().child(self.clear.size(self.size))),
        )
    }
}

#[derive(Clone, Copy)]
enum Width {
    Fill,
    Fixed(Pixels),
    Fraction(f32),
}
impl Width {
    fn apply(self, cell: gpui_kit::Div) -> gpui_kit::Div {
        match self {
            Self::Fixed(w) => cell.w(w).flex_none(),
            Self::Fraction(f) => cell.w(relative(f)),
            Self::Fill => cell.flex_1(),
        }
    }
}
type SortHandler = Box<dyn Fn(&TableSort, &mut Window, &mut App)>;
pub struct TableColumn {
    title: SharedString,
    custom: Option<AnyElement>,
    width: Width,
    numeric: bool,
    sort: Option<(ElementId, TableSort, SortHandler)>,
}
impl TableColumn {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), custom: None, width: Width::Fill, numeric: false, sort: None }
    }
    pub fn header(mut self, content: impl IntoElement) -> Self {
        self.custom = Some(content.into_any_element());
        self
    }
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Width::Fixed(width);
        self
    }
    pub fn fraction(mut self, fraction: f32) -> Self {
        self.width = Width::Fraction(fraction);
        self
    }
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }
    pub fn sortable(
        mut self,
        id: impl Into<ElementId>,
        direction: TableSort,
        on_sort: impl Fn(&TableSort, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.sort = Some((id.into(), direction, Box::new(on_sort)));
        self
    }
    fn heading(&mut self, c: &Colors, small: bool, w: &mut Window, cx: &mut App) -> AnyElement {
        if let Some(custom) = self.custom.take() {
            return custom;
        }
        let Some((id, direction, on_sort)) = self.sort.take() else { return label(self.title.clone(), false) };
        let group: SharedString = format!("sort-{id}").into();
        let icon = match direction {
            TableSort::Ascending => Icon::ArrowUp.path(),
            TableSort::Descending => Icon::ArrowDown.path(),
            TableSort::None => Chevron::path(ChevronDirection::UpDown),
        };
        let active = direction != TableSort::None;
        let arrow = div()
            .id("indicator")
            .flex_none()
            .when(!active, |a| a.opacity(0.).group_hover(group.clone(), |s| s.opacity(1.)))
            .child(icon_svg(icon, if active { c.fg_strong } else { c.fg_weak }).size(px(14.)));
        let tint = c.tint;
        let strong = c.fg_strong;
        let focus = super::control::focus_handle(&id, w, cx);
        let focused = focus.is_focused(w) && w.last_input_was_keyboard();
        base::Button::new(id)
            .track_focus(&focus)
            .when(focused, |b| b.shadow(vec![foundation::edge(2., c.ring_strong)]))
            .group(group)
            .flex()
            .items_center()
            .gap(px(4.))
            .mx(px(-6.))
            .px(px(6.))
            .h(px(if small { 24. } else { 28. }))
            .rounded(Radius::Md.px())
            .when(self.numeric, |b| b.flex_row_reverse())
            .when(active, |b| b.text_color(strong))
            .hover(move |s| s.bg(tint).text_color(strong))
            .focus(move |s| s.bg(tint))
            .child(label(self.title.clone(), false))
            .child(arrow)
            .on_click(move |_, w, cx| on_sort(&direction.next(), w, cx))
            .into_any_element()
    }
}

/// A single-line cell that shows its full value on hover only when the text is clipped.
#[derive(IntoElement)]
struct TruncatedCell {
    id: ElementId,
    value: SharedString,
    color: crate::Fg,
}

impl RenderOnce for TruncatedCell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let measured =
            window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "clipped".into()), cx, |_, _| false);
        let clipped = *measured.read(cx);
        let mut run = window.text_style().to_run(self.value.len());
        run.font.family = crate::typography(cx).family().into();
        let width = window
            .text_system()
            .shape_line(self.value.clone(), crate::typography(cx).body_size(), &[run], None)
            .width();
        let text = super::Text::new(self.value.clone()).truncate().color(self.color).w_full();
        let trigger = div().min_w_0().w_full().child(text).on_prepaint(move |bounds, _, cx| {
            let next = width > bounds.size.width;
            if next != clipped {
                measured.update(cx, |v, cx| {
                    *v = next;
                    cx.notify();
                });
            }
        });
        super::Tooltip::new(self.id, self.value).disabled(!clipped).trigger(trigger).min_w_0().w_full()
    }
}
#[derive(Default)]
pub struct TableRow {
    cells: Vec<(usize, AnyElement)>,
    selected: bool,
    disabled: bool,
    action: Option<(ElementId, base::Button)>,
}
impl TableRow {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn cell(self, cell: impl IntoElement) -> Self {
        self.span(1, cell)
    }
    pub fn truncate(self, id: impl Into<ElementId>, value: impl Into<SharedString>, color: crate::Fg) -> Self {
        self.cell(TruncatedCell { id: id.into(), value: value.into(), color })
    }
    pub fn span(mut self, columns: usize, cell: impl IntoElement) -> Self {
        self.cells.push((columns.max(1), cell.into_any_element()));
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// An independent button behind the cells so row menus keep their own click targets.
    pub fn primary_action(
        mut self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let id = id.into();
        self.action = Some((id.clone(), base::Button::new(id).accessibility_label(name.into()).on_click(handler)));
        self
    }
}
#[derive(IntoElement)]
pub struct Table {
    id: ElementId,
    name: Option<SharedString>,
    busy: bool,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    footer: Option<TableRow>,
    status: Option<AnyElement>,
    small: bool,
    sticky_header: bool,
    sticky_column: bool,
    layout: LayoutStyle,
}
impl Table {
    pub fn new(id: impl Into<ElementId>, columns: impl IntoIterator<Item = TableColumn>) -> Self {
        Self {
            id: id.into(),
            name: None,
            busy: false,
            columns: columns.into_iter().collect(),
            rows: vec![],
            footer: None,
            status: None,
            small: false,
            sticky_header: false,
            sticky_column: false,
            layout: LayoutStyle::default(),
        }
    }
    pub fn size(mut self, size: Size) -> Self {
        self.small = size == Size::Sm;
        self
    }
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.name = Some(label.into());
        self
    }
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
    pub fn sticky_header(mut self) -> Self {
        self.sticky_header = true;
        self
    }
    pub fn sticky_column(mut self) -> Self {
        self.sticky_column = true;
        self
    }
    pub fn row(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }
    pub fn rows(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows.extend(rows);
        self
    }
    pub fn footer(mut self, row: TableRow) -> Self {
        self.footer = Some(row);
        self
    }
    pub fn status(mut self, content: impl IntoElement) -> Self {
        self.status = Some(content.into_any_element());
        self
    }
}
impl Layout for Table {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

#[derive(PartialEq)]
enum Section {
    Head,
    Body,
    Last,
    Foot,
}
struct Grid<'a> {
    columns: &'a [TableColumn],
    c: &'a Colors,
    small: bool,
    pinned: Option<Pixels>,
    min_width: Pixels,
}
impl Grid<'_> {
    fn row(&self, row: TableRow, section: Section, w: &mut Window, cx: &mut App) -> gpui_kit::Div {
        let c = self.c;
        let head = section == Section::Head;
        let mut line = div()
            .relative()
            .flex()
            .flex_none()
            .w_full()
            .min_w(self.min_width)
            .rounded(Radius::Lg.px())
            .when(head, |d| d.whitespace_nowrap().h(px(if self.small { 32. } else { 36. })).text_color(c.fg_subtle))
            .when(section == Section::Foot, |d| d.font_weight(gpui_kit::FontWeight::MEDIUM))
            .when(row.selected, |d| d.bg(c.tint_subtle))
            .when(row.disabled, |d| d.opacity(0.5));
        if let Some((id, action)) = row.action {
            let focus = super::control::focus_handle(&id, w, cx);
            let focused = focus.is_focused(w) && w.last_input_was_keyboard();
            let hover = if row.selected { c.tint } else { c.tint_subtle };
            line = line.child(
                action
                    .track_focus(&focus)
                    .when(focused, |b| b.shadow(vec![foundation::edge(2., c.ring_strong)]))
                    .absolute()
                    .inset_0()
                    .disabled(row.disabled)
                    .rounded(Radius::Lg.px())
                    .hover(move |s| s.bg(hover))
                    .focus(move |s| s.bg(hover)),
            );
        }
        let mut col = 0;
        let mut pinned = None;
        for (span, content) in row.cells {
            let Some(column) = self.columns.get(col) else { break };
            let last = col + span >= self.columns.len();
            let width = if span == 1 { column.width } else { Width::Fill };
            let mut cell = width.apply(
                div()
                    .flex()
                    .items_center()
                    .min_w_0()
                    .pl(px(if col == 0 { 16. } else { 12. }))
                    .pr(px(if last { 16. } else { 12. }))
                    .when(!head, |d| {
                        d.py(px(if self.small { 6. } else { 10. })).min_h(px(if self.small { 32. } else { 40. }))
                    })
                    .when(column.numeric, |d| d.justify_end())
                    .child(content),
            );
            if let Some(x) = self.pinned.filter(|_| col == 0) {
                line = line.child(width.apply(div()));
                cell = cell
                    .absolute()
                    .left(x)
                    .top_0()
                    .bottom_0()
                    .bg(c.layer[1])
                    .when(x > px(0.), |d| d.border_r_1().border_color(c.border_subtle));
                pinned = Some(cell);
            } else {
                line = line.child(cell);
            }
            col += span;
        }
        line = line.children(pinned);
        if section != Section::Last {
            let rule = div().absolute().left(px(16.)).right(px(16.)).h(px(1.)).bg(c.border_subtle);
            line = line.child(if section == Section::Foot { rule.top_0() } else { rule.bottom_0() });
        }
        line
    }
}
impl RenderOnce for Table {
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(w, cx);
        let mut root = div()
            .id(self.id.clone())
            .role(gpui_kit::Role::Table)
            .when_some(self.name, |r, n| {
                r.aria_label(if self.busy { SharedString::from(format!("{n}, loading")) } else { n })
            })
            .relative()
            .flex()
            .flex_col()
            .min_w_0()
            .w_full()
            .body_text(crate::typography(cx))
            .line_height(px(20.))
            .text_color(c.fg_strong);
        let scroll = w
            .use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "viewport".into()), cx, |_, _| {
                ScrollHandle::new()
            })
            .read(cx)
            .clone();
        let mut heading = TableRow::new();
        for column in &mut self.columns {
            heading = heading.cell(column.heading(&c, self.small, w, cx));
        }
        let minimum = self.columns.iter().fold(px(0.), |sum, col| match col.width {
            Width::Fixed(w) => sum + w,
            _ => sum,
        });
        let grid = Grid {
            columns: &self.columns,
            c: &c,
            small: self.small,
            pinned: self.sticky_column.then(|| -scroll.offset().x),
            min_width: minimum,
        };
        let header = grid.row(heading, Section::Head, w, cx);
        let mut body = div().flex().flex_col().flex_none().min_w(minimum);
        if self.sticky_header {
            root = root.child(div().overflow_hidden().flex_none().child(header.left(scroll.offset().x)));
        } else {
            body = body.child(header);
        }
        let count = self.rows.len();
        for (index, row) in self.rows.into_iter().enumerate() {
            body = body.child(grid.row(row, if index + 1 == count { Section::Last } else { Section::Body }, w, cx));
        }
        if let Some(status) = self.status {
            body = body.child(div().flex().justify_center().px(px(16.)).py(px(40.)).child(status));
        }
        if let Some(row) = self.footer {
            body = body.child(grid.row(row, Section::Foot, w, cx));
        }
        if self.sticky_header || self.sticky_column {
            root = root.child(
                ScrollArea::new(ElementId::NamedChild(self.id.into(), "scroll-area".into()))
                    .both()
                    .track_scroll(&scroll)
                    .flex_1()
                    .child(body),
            );
        } else {
            root = root.child(body);
        }
        self.layout.apply(root)
    }
}

#[test]
fn page_selection_preserves_other_pages() {
    let mut s = TableSelection::default();
    s.toggle_all([1, 2], true);
    assert!(s.all(&[1, 2]));
    assert!(!s.all(&[]));
    assert!(s.some(&[2, 3]));
    s.toggle_all([2, 3], false);
    assert_eq!(s.count(), 1);
    assert!(s.has(&1));
    s.clear();
    assert_eq!(s.count(), 0);
}
