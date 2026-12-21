//! Tabs switch between panels in place. `Line` underlines the active tab and sits on a page; `Pill` is a
//! compact switch for a toolbar or card. The tab list is the whole component: render the panel for the
//! selected index yourself, below it.
//!
//! Arrow keys move between tabs and select the one they land on (Home and End jump to the ends); only the
//! selected tab is a Tab stop.
//!
//! ```ignore
//! Tabs::new("workspace")
//!     .tab(TabItem::new("Members").leading(Icon::Users))
//!     .tab(TabItem::new("Invites").trailing("3"))
//!     .tab(TabItem::new("Billing").disabled(true))
//!     .selected(self.tab)
//!     .on_change(cx.listener(|this, ix: &usize, _, cx| { this.tab = *ix; cx.notify() }))
//! ```

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled, Window, base, div, prelude::*, px,
};
use strata::{Layout, LayoutStyle, halo};

use crate::components::icon::icon_svg;
use crate::components::pill::{ChangeHandler, Pill, PillItem};
use crate::components::roving;
use crate::theme::colors;
use crate::tokens::{Radius, Size};

/// A tab: the same item a `Pill` holds (label, optional leading icon, trailing count, disabled).
pub type TabItem = PillItem;

/// How a tab list looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsVariant {
    /// Tabs on a baseline; the active one is underlined. For a page.
    #[default]
    Line,
    /// A pill track; the active tab is raised. For a toolbar or card.
    Pill,
}

impl TabsVariant {
    pub const ALL: [TabsVariant; 2] = [TabsVariant::Line, TabsVariant::Pill];

    pub fn name(self) -> &'static str {
        match self {
            TabsVariant::Line => "line",
            TabsVariant::Pill => "pill",
        }
    }
}

#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    tabs: Vec<TabItem>,
    selected: usize,
    variant: TabsVariant,
    size: Size,
    on_change: Option<ChangeHandler>,
    layout: LayoutStyle,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            selected: 0,
            variant: TabsVariant::Line,
            size: Size::Md,
            on_change: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn tab(mut self, tab: TabItem) -> Self {
        self.tabs.push(tab);
        self
    }
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }
    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }
    /// `Md` (32px tabs) or `Sm` (28px).
    pub fn size(mut self, size: Size) -> Self {
        self.size = match size {
            Size::Lg => Size::Md,
            Size::Inline => Size::Sm,
            other => other,
        };
        self
    }
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Layout for Tabs {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.variant == TabsVariant::Pill {
            let mut pill = Pill::new(self.id)
                .items(self.tabs)
                .selected(self.selected)
                .size(self.size)
                .select_on_focus()
                .on_change_rc(self.on_change);
            *pill.layout_style() = self.layout;
            return pill.into_any_element();
        }

        let c = colors(window, cx);
        let height = if self.size == Size::Sm { px(28.) } else { px(32.) };
        let enabled: Vec<bool> = self.tabs.iter().map(|t| !t.disabled).collect();
        let handles = roving::handles(&self.id, &enabled, self.selected, window, cx);
        let selected_now = self.selected;
        let on_change: Option<ChangeHandler> = self.on_change.map(|h| {
            Rc::new(move |ix: &usize, w: &mut Window, cx: &mut App| {
                if *ix != selected_now {
                    h(ix, w, cx)
                }
            }) as ChangeHandler
        });
        let count = self.tabs.len();

        let tabs: Vec<AnyElement> = self
            .tabs
            .into_iter()
            .enumerate()
            .map(|(ix, tab)| {
                let selected = ix == self.selected;
                let disabled = tab.disabled;
                let focus = &handles[ix];
                let show_ring = focus.is_focused(window) && window.last_input_was_keyboard();
                let group = SharedString::from(format!("tab-{}-{ix}", self.id));
                let text = if selected { c.fg_strong } else { c.fg_subtle };
                let (hover_text, hover_bg) = (c.fg_strong, c.tint);
                let handler = on_change.clone();
                // Base tabs don't take focus on click; the kit's do, so the arrow keys work right after
                let click_focus = focus.clone();

                let mut el = base::Tab::new(ElementId::NamedChild(self.id.clone().into(), format!("tab-{ix}").into()))
                    .selected(selected)
                    .disabled(disabled)
                    .set_position(ix + 1, count)
                    .when_some(tab.icon_only.then(|| tab.label.clone()), |t, label| t.accessibility_label(label))
                    .track_focus(focus)
                    .group(group.clone())
                    .relative()
                    .h(height)
                    .mb(px(4.))
                    .px(px(8.))
                    .gap(px(6.))
                    .rounded(Radius::Lg.px())
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .whitespace_nowrap()
                    .text_color(text)
                    .when(disabled, |t| t.opacity(0.4))
                    .when(!disabled, |t| t.hover(move |s| s.bg(hover_bg).text_color(hover_text)))
                    .on_click(move |_, window, cx| {
                        click_focus.focus(window, cx);
                        if let Some(handler) = &handler {
                            handler(&ix, window, cx);
                        }
                    });
                if let Some(icon) = tab.leading {
                    let svg = icon_svg(icon.path(), text);
                    el = el.child(if disabled {
                        svg
                    } else {
                        svg.group_hover(group, move |s| s.text_color(hover_text))
                    });
                }
                if !tab.icon_only {
                    el = el.child(super::wrapped_text::label(tab.label, false));
                }
                if let Some(trailing) = tab.trailing {
                    el = el.child(div().text_color(c.fg_weak).child(super::wrapped_text::label(trailing, false)));
                }
                if selected {
                    // The underline sits on the list's baseline, 5px below the tab (its 4px margin and the 1px border)
                    el = el.child(
                        div().absolute().left_0().right_0().bottom(px(-5.)).h(px(2.)).rounded_full().bg(c.primary),
                    );
                }
                if show_ring {
                    el = el.child(halo(Radius::Lg.px(), 0., 2., c.ring_strong));
                }
                el.into_any_element()
            })
            .collect();

        // base::Tabs owns a second focus registry for manual activation. Use its standalone
        // Tab primitive with the same automatic activation as pill tabs.
        let list = div()
            .id(self.id.clone())
            .role(gpui_kit::Role::TabList)
            .aria_orientation(gpui_kit::Orientation::Horizontal)
            .flex()
            .items_center()
            .gap(px(4.))
            .border_b_1()
            .border_color(c.border_subtle)
            .on_key_down(roving::on_key(handles, enabled, on_change))
            .children(tabs);
        self.layout.apply(list).into_any_element()
    }
}
