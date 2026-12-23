//! Rows of things (members, files, sessions) with separators, density and an optional whole-row action.
//! Separators sit under each row, centered in the gap, so hover and selection fills never cover them.
//! Controls in a row's trailing slot stay separately clickable.
//!
//! ```ignore
//! List::new()
//!     .density(ListDensity::Compact)
//!     .row(ListRow::new("alex").title("Alex Morgan").description("alex@example.com")
//!         .trailing(Text::new("Owner").color(Fg::Subtle)))
//!     .row(ListRow::new("sam").title("Sam Lee").selected(true).on_click(|_, _, _| ...)
//!         .trailing(Button::icon("sam-more", Icon::MoreHorizontal, "More").variant(Variant::Ghost).size(Size::Sm)))
//!
//! List::new().status(EmptyState::new("No open invites"))   // stands in for the rows
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle, edge};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement, Pixels, RenderOnce, SharedString, Styled, Window, base, div, prelude::FluentBuilder as _, px,
};
use smallvec::SmallVec;

use crate::theme::colors;
use crate::tokens::Radius;

/// How tightly rows pack.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListDensity {
    /// 12px above and below the text.
    #[default]
    Comfortable,
    /// At least 40px tall.
    Compact,
    /// At least 32px, no gaps, title and description side by side, like a menu.
    Menu,
}

/// Where the line between rows runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListSeparator {
    /// Leaves 12px on both sides.
    #[default]
    Inset,
    /// The row's full width.
    Full,
    None,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One row: a title and description, or any children, with leading and trailing slots.
#[derive(IntoElement)]
pub struct ListRow {
    id: ElementId,
    title: Option<SharedString>,
    description: Option<SharedString>,
    wrap: bool,
    indicator: Option<bool>,
    leading: Option<AnyElement>,
    trailing: SmallVec<[AnyElement; 1]>,
    children: SmallVec<[AnyElement; 1]>,
    link: bool,
    selected: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
    // Set by the list
    density: ListDensity,
    separator: Option<Pixels>,
    layout: LayoutStyle,
}

impl ListRow {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            description: None,
            wrap: false,
            indicator: None,
            leading: None,
            trailing: SmallVec::new(),
            children: SmallVec::new(),
            link: false,
            selected: false,
            disabled: false,
            on_click: None,
            density: ListDensity::Comfortable,
            separator: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
    /// Secondary text under the title (beside it in `Menu` density).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// Lets the title and description wrap instead of truncating.
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }
    /// A status dot at the start; false leaves its space for alignment with neighbouring rows.
    pub fn indicator(mut self, visible: bool) -> Self {
        self.indicator = Some(visible);
        self
    }
    /// Something before the text, like an avatar or icon.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }
    /// Something at the end, like a role, a chevron or a row action. Clicks on it don't reach the row.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing.push(element.into_any_element());
        self
    }
    /// Shows the row as the current one.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Makes the whole row clickable: it highlights on hover and takes keyboard focus.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.link = false;
        self.on_click = Some(Rc::new(handler));
        self
    }
    /// A whole-row link, including a decorative trailing chevron. The caller handles navigation.
    pub fn on_navigate(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.link = true;
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Layout for ListRow {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for ListRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ListRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let radius = Radius::Lg.px();
        let menu = self.density == ListDensity::Menu;
        let gap = if menu { px(0.) } else { px(2.) };

        let label = self.title.clone();
        let text = if self.title.is_some() || self.description.is_some() {
            let mut block = div().flex().flex_1().min_w_0();
            block = if menu { block.flex_row().items_baseline().gap(px(8.)) } else { block.flex_col().gap(px(2.)) };
            let truncate = |d: gpui_kit::Div| if self.wrap { d } else { d.truncate() };
            if let Some(title) = self.title {
                let t = truncate(
                    div().text_color(c.fg_strong).child(crate::components::wrapped_text::label(title, !self.wrap)),
                );
                block = block.child(if menu { t.flex_none().max_w_full().font_weight(FontWeight::MEDIUM) } else { t });
            }
            if let Some(description) = self.description {
                block = block.child(truncate(
                    div()
                        .min_w_0()
                        .text_color(c.fg_subtle)
                        .child(crate::components::wrapped_text::label(description, !self.wrap)),
                ));
            }
            Some(block)
        } else {
            None
        };

        let interactive = self.on_click.is_some() && !self.disabled;
        let focus = window
            .use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "focus".into()), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let show_ring = interactive && focus.is_focused(window) && window.last_input_was_keyboard();

        let mut row = base::Button::new(self.id.clone())
            .role(if self.link {
                gpui_kit::Role::Link
            } else if self.on_click.is_some() {
                gpui_kit::Role::Button
            } else {
                gpui_kit::Role::ListItem
            })
            .focusable(interactive)
            .tab_stop(interactive)
            .track_focus(&focus)
            .disabled(self.disabled)
            .relative()
            .flex()
            .items_center()
            .justify_start()
            .min_w_0()
            .rounded(radius)
            .body_text(crate::typography(cx))
            .line_height(px(20.))
            .text_color(c.fg_strong);
        if let Some(label) = label {
            row = row.accessibility_label(label);
        }
        row = match self.density {
            ListDensity::Comfortable => row.gap(px(12.)).px(px(12.)).py(px(12.)),
            ListDensity::Compact => row.gap(px(12.)).px(px(12.)).py(px(4.)).min_h(px(40.)),
            ListDensity::Menu => row.gap(px(10.)).px(px(8.)).py(px(4.)).min_h(px(32.)),
        };
        if self.selected || show_ring {
            row = row.bg(c.tint_subtle);
        }
        if show_ring {
            row = row.shadow(vec![edge(2., c.ring_strong)]);
        }
        if interactive {
            let hover = c.tint_subtle;
            row = row.hover(move |s| s.bg(hover));
        }
        if self.disabled {
            row = row.opacity(0.4);
        }
        if let Some(handler) = self.on_click.filter(|_| interactive) {
            row = row.on_click(move |event, window, cx| handler(event, window, cx));
        }

        // The line under the row, centered in the gap to the next one
        if let Some(inset) = self.separator {
            row = row.child(
                div().absolute().left(inset).right(inset).bottom(-(px(1.) + gap) / 2.).h(px(1.)).bg(c.border_subtle),
            );
        }
        if let Some(show) = self.indicator {
            row = row.child(div().flex_none().size(px(6.)).rounded_full().when(show, |d| d.bg(c.accent.solid)));
        }
        if let Some(leading) = self.leading {
            row = row.child(div().flex().flex_none().items_center().child(leading));
        }
        if let Some(text) = text {
            row = row.child(text);
        }
        row = row.children(self.children);
        if !self.trailing.is_empty() {
            row = row.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_end()
                    .gap(px(8.))
                    .text_color(c.fg_subtle)
                    // Controls here stay separate from the row's own action
                    .when(interactive && !self.link, |d| {
                        d.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    })
                    .children(self.trailing),
            );
        }
        self.layout.apply(row)
    }
}

/// Rows with separators and a density, or a status line standing in for them.
#[derive(IntoElement)]
pub struct List {
    density: ListDensity,
    separator: ListSeparator,
    rows: Vec<ListRow>,
    status: Option<AnyElement>,
    layout: LayoutStyle,
}

impl List {
    pub fn new() -> Self {
        Self {
            density: ListDensity::Comfortable,
            separator: ListSeparator::Inset,
            rows: Vec::new(),
            status: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn density(mut self, density: ListDensity) -> Self {
        self.density = density;
        self
    }
    pub fn separator(mut self, separator: ListSeparator) -> Self {
        self.separator = separator;
        self
    }
    pub fn row(mut self, row: ListRow) -> Self {
        self.rows.push(row);
        self
    }
    pub fn rows(mut self, rows: impl IntoIterator<Item = ListRow>) -> Self {
        self.rows.extend(rows);
        self
    }
    /// Shown below the rows, centered: an `EmptyState` while there are none, or plain text while they load.
    pub fn status(mut self, status: impl IntoElement) -> Self {
        self.status = Some(status.into_any_element());
        self
    }
}

impl Default for List {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for List {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for List {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let menu = self.density == ListDensity::Menu;
        let (gap, inset) = if menu { (px(0.), px(0.)) } else { (px(2.), px(4.)) };
        let separator = match self.separator {
            ListSeparator::Inset => Some(px(12.)),
            ListSeparator::Full => Some(px(0.)),
            ListSeparator::None => None,
        };
        let count = self.rows.len();
        let mut list = div().flex().flex_col().w_full().min_w_0().gap(gap).px(inset);
        for (ix, mut row) in self.rows.into_iter().enumerate() {
            row.density = self.density;
            row.separator = if ix + 1 < count { separator } else { None };
            list = list.child(row);
        }
        let mut root = div().flex().flex_col().w_full().min_w_0().child(list);
        if let Some(status) = self.status {
            root = root.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px(px(16.))
                    .py(px(24.))
                    .text_center()
                    .body_text(crate::typography(cx))
                    .line_height(px(20.))
                    .text_color(c.fg_subtle)
                    .child(status),
            );
        }
        self.layout.apply(root)
    }
}
