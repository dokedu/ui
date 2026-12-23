//! A menu of actions anchored to a trigger button.
//!
//! Positioning, outside-click and Escape dismissal come from `gpui-base`'s Popover. The kit adds the
//! menu surface, items and keyboard movement: the menu takes focus when it opens, Up and Down move
//! between items, Enter or Space selects.
//!
//! ```ignore
//! Dropdown::new("project-menu", Button::new("project-trigger", "Project").trailing(ChevronDirection::Down))
//!     .item(MenuItem::new("rename", "Rename").leading(Icon::Settings).on_select(|_, _| ...))
//!     .separator()
//!     .item(MenuItem::new("delete", "Delete").tone(Tone::Danger).on_select(|_, _| ...))
//! ```

use foundation::{Layout, LayoutStyle};
use gpui_kit::base::ElementExt as _;
use gpui_kit::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window, base, div, px,
};

use crate::components::button::Button;
pub use crate::components::menu::MenuItem;
use crate::components::menu::{Entry, menu_panel};
use crate::components::overlay::{EntryFade, ExitFade, Flip};
use crate::components::popover::{Side, SideAlign, anchor};
use crate::theme::colors;

#[derive(IntoElement)]
pub struct Dropdown {
    id: ElementId,
    trigger: Button,
    entries: Vec<Entry>,
    align_end: bool,
    default_open: bool,
    layout: LayoutStyle,
}

impl Dropdown {
    pub fn new(id: impl Into<ElementId>, trigger: Button) -> Self {
        Self {
            id: id.into(),
            trigger,
            entries: Vec::new(),
            align_end: false,
            default_open: false,
            layout: LayoutStyle::default(),
        }
    }
    pub fn item(mut self, item: MenuItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }
    /// A small heading for the items below it.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Label(label.into()));
        self
    }
    /// Lines the menu up with the trigger's right edge instead of its left.
    pub fn align_end(mut self) -> Self {
        self.align_end = true;
        self
    }
    /// Starts open, e.g. for a screenshot. It still closes on Escape, an outside click or a selection.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
    /// Changes the trigger after the fact, e.g. so a `ButtonGroup` can square its inner corners.
    pub(crate) fn map_trigger(mut self, f: impl FnOnce(Button) -> Button) -> Self {
        self.trigger = f(self.trigger);
        self
    }
}

impl Layout for Dropdown {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Dropdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let entries = self.entries;
        let part = |name: &'static str| ElementId::NamedChild(self.id.clone().into(), name.into());
        let menu_id = part("menu");
        // The popover focuses this handle when it opens and restores the previous focus when it closes.
        // The menu tracks it, so arrow keys reach the menu's key handler right away.
        let focus = window.use_keyed_state(part("focus"), cx, |_, cx| cx.focus_handle()).read(cx).clone();
        let menu_focus = focus.clone();
        // Below the trigger, or above it when there's no room below; 6px away (Dokedu's `side-offset`)
        let offset = px(6.);
        let flip = Flip::new(part("flip"), window, cx);
        let side = flip.side(Side::Bottom, offset, window);
        let align = if self.align_end { SideAlign::End } else { SideAlign::Start };
        let fade = EntryFade::new(part("fade"), window, cx);
        // Base drops the menu as soon as it closes; a copy stays to fade out
        let exit = ExitFade::new(self.id.clone(), None, self.default_open, window, cx);
        let record = flip.clone();
        // At least as wide as the trigger
        let trigger_width = flip.trigger_width();
        if exit.leaving() {
            let entries = entries.into_iter().map(Entry::inert).collect();
            let menu = menu_panel(menu_id, entries, &menu_focus, std::rc::Rc::new(|_, _| {}), &c, window, cx);
            let menu = match trigger_width {
                Some(width) => menu.min_w(width.max(px(192.))),
                None => menu,
            };
            let popover = base::Popover::new(self.id)
                .anchor(anchor(side, align))
                .offset(offset)
                .default_open(self.default_open)
                .track_focus(&focus)
                .trigger(self.trigger);
            return self.layout.apply(div().child(popover).children(exit.ghost(menu))).into_any_element();
        }
        let popover = base::Popover::new(self.id)
            .anchor(anchor(side, align))
            .offset(offset)
            .default_open(self.default_open)
            .on_position(move |resolved, trigger| record.record(trigger, resolved.bounds.size))
            .track_focus(&focus)
            .trigger(self.trigger)
            .content(move |_, window, cx| {
                let popover = cx.entity().downgrade();
                let opacity = fade.opacity(window, cx);
                let menu = menu_panel(
                    menu_id,
                    entries,
                    &menu_focus,
                    std::rc::Rc::new(move |window, cx| {
                        _ = popover.update(cx, |popover, cx| popover.dismiss(window, cx));
                    }),
                    &c,
                    window,
                    cx,
                );
                let menu = match trigger_width {
                    Some(width) => menu.min_w(width.max(px(192.))),
                    None => menu,
                };
                div().opacity(opacity).child(menu).on_prepaint(move |bounds, window, _| {
                    exit.record(bounds);
                    flip.settle(Side::Bottom, offset, window)
                })
            });
        self.layout.apply(div().child(popover)).into_any_element()
    }
}
