//! Menu items and the menu panel, shared by `Dropdown` and `ContextMenu` so both look and behave the same.
//!
//! The panel takes focus when it opens (the caller focuses the handle it tracks). Up and Down move between
//! items, Home and End jump to the ends, typing jumps to an item by its label, Enter or Space selects,
//! Escape asks the caller to close it.
//!
//! ```ignore
//! MenuItem::new("rename", "Rename").leading(Icon::Settings).shortcut("⌘R").on_select(|_, _| ...)
//! MenuItem::new("delete", "Delete").tone(Tone::Danger)
//! ```

use crate::typography::BodyText as _;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, SharedString, Stateful, StatefulInteractiveElement as _, Styled, Window, base, div, prelude::*,
    px,
};

use crate::components::icon::{Icon, icon_svg};
use crate::components::wrapped_text::label;
use crate::theme::Colors;
use crate::tokens::{Material, Radius, Tone};

type SelectHandler = Rc<dyn Fn(&mut Window, &mut App)>;
pub(crate) type Dismiss = Rc<dyn Fn(&mut Window, &mut App)>;

/// One action in a menu (a `Dropdown` or a `ContextMenu`).
pub struct MenuItem {
    id: ElementId,
    label: SharedString,
    leading: Option<Icon>,
    trailing: Option<AnyElement>,
    checked: Option<bool>,
    keep_open: bool,
    tone: Tone,
    disabled: bool,
    on_select: Option<SelectHandler>,
}

impl MenuItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            leading: None,
            trailing: None,
            checked: None,
            keep_open: false,
            tone: Tone::Neutral,
            disabled: false,
            on_select: None,
        }
    }
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    /// A keyboard shortcut hint at the end of the row, like `⌘L`. Only a hint: bind the key yourself.
    pub fn shortcut(self, shortcut: impl Into<SharedString>) -> Self {
        self.trailing(div().font_family("Menlo").text_size(px(12.)).child(shortcut.into()))
    }
    /// A trailing hint such as a small Kbd.
    pub fn trailing(mut self, hint: impl IntoElement) -> Self {
        self.trailing = Some(hint.into_any_element());
        self
    }
    /// Show a checkbox item. Update its value in on_select.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }
    /// Leave the menu open after selection, e.g. for toggling several columns.
    pub fn keep_open(mut self) -> Self {
        self.keep_open = true;
        self
    }
    /// `Danger` for destructive actions; other tones are rarely right in a menu.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

pub(crate) enum Entry {
    Item(MenuItem),
    Separator,
    Label(SharedString),
}

impl Entry {
    /// The same entry with nothing to run: for the copy of a menu that fades out after it closed.
    pub(crate) fn inert(self) -> Self {
        match self {
            Entry::Item(item) => Entry::Item(MenuItem { on_select: None, ..item }),
            other => other,
        }
    }
}

/// How long typed letters keep adding to a typeahead search (reka-ui's one second).
const TYPEAHEAD_RESET: Duration = Duration::from_secs(1);

/// What has been typed to jump to an item, and when.
#[derive(Default)]
struct Typeahead {
    search: String,
    at: Option<Instant>,
}

/// One navigable item: its focus, whether it can take it, and the label typeahead matches.
#[derive(Clone)]
struct Stop {
    focus: FocusHandle,
    enabled: bool,
    label: SharedString,
}

/// The item a key moves to from `from` (the focused item, if any): Down and Up step to the next enabled
/// item without wrapping, Home and End jump to the ends. From the menu itself, Down goes to the first item
/// and Up to the last, like reka-ui.
pub(crate) fn step(enabled: &[bool], from: Option<usize>, key: &str) -> Option<usize> {
    let first = || enabled.iter().position(|e| *e);
    let last = || enabled.iter().rposition(|e| *e);
    match (key, from) {
        ("home", _) | ("down", None) => first(),
        ("end", _) | ("up", None) => last(),
        ("down", Some(i)) => (i + 1..enabled.len()).find(|&j| enabled[j]),
        ("up", Some(i)) => (0..i).rev().find(|&j| enabled[j]),
        _ => None,
    }
}

/// The item a typeahead search lands on: the next enabled item, after the focused one, whose label starts
/// with `search` (case-insensitive). Repeating one letter cycles through the items starting with it.
pub(crate) fn typeahead_match(labels: &[(&str, bool)], from: Option<usize>, search: &str) -> Option<usize> {
    let search = search.to_lowercase();
    let mut chars = search.chars();
    let repeated = chars.next().is_some_and(|c| chars.all(|d| d == c));
    let search: String = if repeated { search.chars().take(1).collect() } else { search };
    let n = labels.len();
    if n == 0 || search.is_empty() {
        return None;
    }
    // One letter moves on from the current item; a longer search may stay on it
    let start = match from {
        Some(i) if search.chars().count() == 1 => i + 1,
        Some(i) => i,
        None => 0,
    };
    (0..n).map(|k| (start + k) % n).find(|&i| labels[i].1 && labels[i].0.to_lowercase().starts_with(&search))
}

/// The menu surface: a focused, keyboard-navigable column of entries. Selecting an item runs its handler,
/// then `dismiss` unless the item requests to stay open.
///
/// Up and Down move between items without wrapping, Home and End jump to the ends, typing jumps to an item
/// by its label, and the pointer moves the highlight with it, like reka-ui's menus.
pub(crate) fn menu_panel(
    id: ElementId,
    entries: Vec<Entry>,
    focus: &FocusHandle,
    dismiss: Dismiss,
    c: &Colors,
    window: &mut Window,
    cx: &mut App,
) -> base::ObservedElement<Stateful<Div>> {
    let part = |name: String| ElementId::NamedChild(id.clone().into(), name.into());
    let typeahead = window
        .use_keyed_state(part("typeahead".into()), cx, |_, _| Rc::new(RefCell::new(Typeahead::default())))
        .read(cx)
        .clone();
    let mut stops = Vec::new();
    for entry in &entries {
        if let Entry::Item(item) = entry {
            let ix = stops.len();
            let handle =
                window.use_keyed_state(part(format!("item-{ix}")), cx, |_, cx| cx.focus_handle()).read(cx).clone();
            stops.push(Stop { focus: handle, enabled: !item.disabled, label: item.label.clone() });
        }
    }

    let escape = dismiss.clone();
    let keys = stops.clone();
    let mut menu = div()
        .id(id)
        .test_support()
        .track_focus(focus)
        .tab_group()
        .min_w(px(192.))
        .p(px(4.))
        .flex()
        .flex_col()
        .rounded(Radius::Xl.px())
        .bg(c.layer[2])
        .relative()
        .shadow(c.material_shadows(Material::Menu))
        .child(c.material_edge(Radius::Xl.px(), None))
        .body_text(crate::typography(cx))
        .line_height(px(20.))
        .text_color(c.fg_strong)
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let key = event.keystroke.key.as_str();
            let from = keys.iter().position(|s| s.focus.is_focused(window));
            match key {
                "down" | "up" | "home" | "end" => {
                    let enabled: Vec<bool> = keys.iter().map(|s| s.enabled).collect();
                    if let Some(to) = step(&enabled, from, key) {
                        window.focus(&keys[to].focus, cx);
                    }
                    cx.stop_propagation();
                }
                "escape" => {
                    escape(window, cx);
                    cx.stop_propagation();
                }
                _ => {
                    let modifiers = &event.keystroke.modifiers;
                    let typed = event.keystroke.key_char.as_deref().unwrap_or(key);
                    let printable = typed.chars().count() == 1 && typed.chars().all(|ch| !ch.is_control());
                    // Space selects, unless a search is under way
                    let now = cx.background_executor().now();
                    let searching =
                        typeahead.borrow().at.is_some_and(|at| now.saturating_duration_since(at) < TYPEAHEAD_RESET);
                    if !printable
                        || modifiers.control
                        || modifiers.platform
                        || modifiers.alt
                        || (typed == " " && !searching)
                    {
                        return;
                    }
                    let search = {
                        let mut t = typeahead.borrow_mut();
                        if !searching {
                            t.search.clear();
                        }
                        t.search.push_str(typed);
                        t.at = Some(now);
                        t.search.clone()
                    };
                    let labels: Vec<(&str, bool)> = keys.iter().map(|s| (s.label.as_ref(), s.enabled)).collect();
                    if let Some(to) = typeahead_match(&labels, from, &search) {
                        window.focus(&keys[to].focus, cx);
                    }
                    cx.stop_propagation();
                }
            }
        });

    let mut stops = stops.into_iter();
    for entry in entries {
        menu = match entry {
            Entry::Separator => menu.child(div().h(px(1.)).mx(px(-4.)).my(px(4.)).bg(c.tint_strong)),
            Entry::Label(title) => menu.child(
                div()
                    .px(px(10.))
                    .pt(px(6.))
                    .pb(px(4.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(c.fg_weak)
                    .child(label(title, false)),
            ),
            Entry::Item(item) => {
                let stop = stops.next().map(|s| s.focus).unwrap_or_else(|| focus.clone());
                menu.child(menu_item(item, stop, focus.clone(), dismiss.clone(), c))
            }
        };
    }
    menu
}

fn menu_item(item: MenuItem, own: FocusHandle, menu: FocusHandle, dismiss: Dismiss, c: &Colors) -> impl IntoElement {
    let t = c.tone(item.tone);
    let text = match item.tone {
        Tone::Neutral => c.fg_strong,
        _ => t.text,
    };
    let highlight = match item.tone {
        Tone::Neutral => c.surface_hover,
        _ => t.subtle_hover,
    };
    let icon_color = if item.tone == Tone::Neutral { c.fg_subtle } else { text };
    let handler = item.on_select;
    let disabled = item.disabled;
    let hovered_focus = own.clone();
    base::Button::new(item.id)
        .track_focus(&own)
        .min_h(px(32.))
        .pl(px(8.))
        .pr(px(10.))
        .py(px(4.))
        .gap(px(8.))
        .flex()
        .items_center()
        .rounded(Radius::Lg.px())
        .text_color(text)
        .disabled(disabled)
        .when(disabled, |b| b.opacity(0.5))
        .when(!disabled, |b| b.active(move |s| s.bg(highlight)).focus(move |s| s.bg(highlight)))
        // The highlight follows the pointer: hovering an item focuses it, leaving it hands focus back to
        // the menu, so the keyboard and the pointer never highlight two items
        .on_hover(move |hovered, window, cx| {
            if *hovered && !disabled {
                window.focus(&hovered_focus, cx);
            } else if hovered_focus.is_focused(window) || (*hovered && disabled) {
                window.focus(&menu, cx);
            }
        })
        .on_click(move |_, window, cx| {
            if let Some(handler) = &handler {
                handler(window, cx);
            }
            if !item.keep_open {
                dismiss(window, cx);
            }
        })
        .when_some(item.leading, |b, i| b.child(icon_svg(i.path(), icon_color)))
        .child(div().flex_1().min_w_0().truncate().child(label(item.label, true)))
        .when_some(item.trailing, |b, hint| b.child(div().flex_none().text_color(c.fg_weak).child(hint)))
        .when_some(item.checked, |b, checked| {
            b.child(div().flex_none().size(px(16.)).when(checked, |d| d.child(icon_svg(Icon::Check.path(), text))))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_keys_stop_at_the_ends_and_skip_disabled_items() {
        let enabled = [true, true, false, true];
        assert_eq!(step(&enabled, None, "down"), Some(0));
        assert_eq!(step(&enabled, None, "up"), Some(3));
        assert_eq!(step(&enabled, Some(1), "down"), Some(3));
        assert_eq!(step(&enabled, Some(3), "down"), None);
        assert_eq!(step(&enabled, Some(0), "up"), None);
        assert_eq!(step(&enabled, Some(3), "home"), Some(0));
        assert_eq!(step(&enabled, Some(0), "end"), Some(3));
    }

    #[test]
    fn typeahead_matches_labels_and_cycles_on_a_repeated_letter() {
        let labels = [("Rename", true), ("Copy link", true), ("Archive", false), ("Remove", true)];
        assert_eq!(typeahead_match(&labels, None, "r"), Some(0));
        assert_eq!(typeahead_match(&labels, Some(0), "r"), Some(3));
        assert_eq!(typeahead_match(&labels, Some(3), "rr"), Some(0));
        assert_eq!(typeahead_match(&labels, None, "rem"), Some(3));
        assert_eq!(typeahead_match(&labels, None, "co"), Some(1));
        // Disabled items are skipped
        assert_eq!(typeahead_match(&labels, None, "a"), None);
    }
}

/// Content of a native menu item. The host owns focus, accessibility and activation.
/// Status rows show neutral progress and never respond to hover.
#[derive(IntoElement)]
pub struct MenuRow {
    id: ElementId,
    title: SharedString,
    detail: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    current: bool,
    selected: bool,
    interaction: crate::Interaction,
    progress: Option<Option<f32>>,
    disabled: bool,
}
impl MenuRow {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            detail: None,
            leading: None,
            trailing: None,
            current: false,
            selected: false,
            interaction: Default::default(),
            progress: None,
            disabled: false,
        }
    }
    pub fn detail(mut self, value: impl Into<SharedString>) -> Self {
        self.detail = Some(value.into());
        self
    }
    pub fn leading(mut self, art: impl IntoElement) -> Self {
        self.leading = Some(art.into_any_element());
        self
    }
    pub fn trailing(mut self, hint: impl IntoElement) -> Self {
        self.trailing = Some(hint.into_any_element());
        self
    }
    pub fn current(mut self, value: bool) -> Self {
        self.current = value;
        self
    }
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
    pub fn interaction(mut self, value: crate::Interaction) -> Self {
        self.interaction = value;
        self
    }
    /// None shows indeterminate progress. A fraction is in 0..=1.
    pub fn progress(mut self, fraction: Option<f32>) -> Self {
        self.progress = Some(fraction);
        self
    }
}
impl RenderOnce for MenuRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        use crate::{Fg, Interaction, Progress, Size, Text, TextSize, Weight};
        let status = self.progress.is_some();
        let state = if status || self.disabled { Interaction::Idle } else { self.interaction };
        let mut labels = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(Text::new(self.title.clone()).size(TextSize::Standard).truncate().weight(if self.current {
                Weight::Medium
            } else {
                Weight::Regular
            }))
            .children(
                self.detail
                    .filter(|d| !d.is_empty())
                    .map(|d| Text::new(d).size(TextSize::Xs).truncate().color(Fg::Subtle)),
            );
        if let Some(value) = self.progress {
            let progress = Progress::new(self.id).size(Size::Sm).tone(Tone::Neutral).max(1.).label(self.title);
            labels = labels.child(match value {
                Some(v) => progress.value(v),
                None => progress.indeterminate(),
            });
        }
        let row = state
            .menu_row(!status && !self.disabled && self.selected)
            .children(
                self.leading
                    .map(|art| div().size(px(24.)).flex_none().flex().items_center().justify_center().child(art)),
            )
            .child(labels)
            .children(self.trailing)
            .when(self.current, |r| r.child(Icon::Check));
        div().size_full().when(self.disabled && !status, |d| d.opacity(0.5)).child(row)
    }
}
