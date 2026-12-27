//! Where the page sits in the hierarchy. Every item is drawn in the box of a ghost button: a link when it
//! has `on_select`, plain text without, and strong text for the current page.
//!
//! Items that don't fit fold into a "…" menu, left to right, until the trail fits the breadcrumb's width
//! (it fills its container). The root stays unless `keep_root(false)`; the last and current item always
//! stay, and they truncate once nothing is left to fold. `max_visible` folds by count first, even with room
//! to spare.
//!
//! ```ignore
//! Breadcrumb::new("trail")
//!     .item(BreadcrumbItem::new("org", "Organization").leading(Avatar::new("Acme").square()).on_select(...))
//!     .item(BreadcrumbItem::new("workspace", "Workspace").leading(Icon::Globe).on_select(|w, cx| ...))
//!     .item(BreadcrumbItem::new("members", "Members").current())
//!
//! // A crumb that switches between siblings: the label links, the narrow chevron opens a searchable list
//! Breadcrumb::new("project").item(...).switcher(
//!     BreadcrumbSwitcher::new("project", "Website").on_select(...).options(...).value(Some("website")))
//!
//! // The current item as a menu trigger
//! Breadcrumb::new("project").item(...).menu(Dropdown::new("projects", Button::new("project-trigger", "Website")
//!     .trailing(ChevronDirection::UpDown)).item(...))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Pixels,
    RenderOnce, SharedString, Styled, Window,
    base::{ElementExt as _, TestSupportExt as _},
    canvas, div,
    prelude::*,
    px, svg,
};

use crate::components::button::{Button, Slot, Variant, end_padding};
use crate::components::combobox::{Combobox, ComboboxAction};
use crate::components::dropdown::{Dropdown, MenuItem};
use crate::components::icon::{Chevron, ChevronDirection, Icon, icon_svg};
use crate::components::listbox::SelectOption;
use crate::theme::{Colors, colors};
use crate::tokens::Size;

type SelectHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// The key context of a switcher's linked label, inside its list trigger.
const LABEL_CONTEXT: &str = "BreadcrumbSwitcherLabel";

/// Lets Enter and Space reach a switcher's label: the list trigger around it binds them to open the list.
pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([
        gpui_kit::KeyBinding::new("enter", gpui_kit::NoAction, Some(LABEL_CONTEXT)),
        gpui_kit::KeyBinding::new("space", gpui_kit::NoAction, Some(LABEL_CONTEXT)),
    ]);
}

/// The gap between the trail's children.
const GAP: f32 = 2.;

/// What goes between breadcrumb items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BreadcrumbSeparator {
    #[default]
    Slash,
    Chevron,
}

impl BreadcrumbSeparator {
    fn width(self) -> Pixels {
        match self {
            BreadcrumbSeparator::Slash => px(14.),
            BreadcrumbSeparator::Chevron => px(16.),
        }
    }
}

/// One step in a `Breadcrumb`.
pub struct BreadcrumbItem {
    id: ElementId,
    label: SharedString,
    leading: Option<Slot>,
    trailing: Option<Slot>,
    current: bool,
    on_select: Option<SelectHandler>,
}

impl BreadcrumbItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), leading: None, trailing: None, current: false, on_select: None }
    }
    /// An icon or an avatar before the label.
    pub fn leading(mut self, slot: impl Into<Slot>) -> Self {
        self.leading = Some(slot.into());
        self
    }
    pub fn trailing(mut self, slot: impl Into<Slot>) -> Self {
        self.trailing = Some(slot.into());
        self
    }
    /// The page you're on: strong text, not a link.
    pub fn current(mut self) -> Self {
        self.current = true;
        self
    }
    /// Makes the item a link. Without it the item is plain text.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

/// A crumb that switches between siblings (workspaces, projects, environments). With `on_select` the label
/// is a link and a narrow chevron next to it opens a searchable list; without it the label itself opens the
/// list. A folded switcher shows in the "…" menu as its link.
pub struct BreadcrumbSwitcher {
    item: BreadcrumbItem,
    options: Vec<SelectOption>,
    actions: Vec<ComboboxAction>,
    value: Option<SharedString>,
    trigger_label: SharedString,
    search_placeholder: Option<SharedString>,
    default_open: bool,
    on_change: Option<ChangeHandler>,
}

impl BreadcrumbSwitcher {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            item: BreadcrumbItem::new(id, label),
            options: Vec::new(),
            actions: Vec::new(),
            value: None,
            trigger_label: "Switch".into(),
            search_placeholder: None,
            default_open: false,
            on_change: None,
        }
    }
    pub fn leading(mut self, slot: impl Into<Slot>) -> Self {
        self.item = self.item.leading(slot);
        self
    }
    pub fn current(mut self) -> Self {
        self.item = self.item.current();
        self
    }
    /// Makes the label a link; the list then opens from a chevron button next to it.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.item = self.item.on_select(handler);
        self
    }
    pub fn action(mut self, action: ComboboxAction) -> Self {
        self.actions.push(action);
        self
    }
    pub fn option(mut self, option: SelectOption) -> Self {
        self.options.push(option);
        self
    }
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.options.extend(options);
        self
    }
    /// The option that's selected now; it gets the check.
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.value = value.map(Into::into);
        self
    }
    /// Names the chevron button for screen readers, like "Switch project". "Switch" by default.
    pub fn trigger_label(mut self, label: impl Into<SharedString>) -> Self {
        self.trigger_label = label.into();
        self
    }
    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search_placeholder = Some(placeholder.into());
        self
    }
    /// Starts with the list open.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
    /// Called with the picked option's value.
    pub fn on_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

enum Entry {
    Item(BreadcrumbItem),
    Switcher(Box<BreadcrumbSwitcher>),
    Menu(Box<Dropdown>),
}

impl Entry {
    /// Whether the entry can fold into the "…" menu, which shows it as a link. A menu, a switcher without a
    /// link and the current page can't.
    fn foldable(&self) -> bool {
        match self {
            Entry::Item(item) => !item.current,
            Entry::Switcher(s) => !s.item.current && s.item.on_select.is_some(),
            Entry::Menu(_) => false,
        }
    }
}

#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    entries: Vec<Entry>,
    size: Size,
    separator: BreadcrumbSeparator,
    max_visible: Option<usize>,
    keep_root: bool,
    layout: LayoutStyle,
}

impl Breadcrumb {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            size: Size::Md,
            separator: BreadcrumbSeparator::Slash,
            max_visible: None,
            keep_root: true,
            layout: LayoutStyle::default(),
        }
    }
    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }
    /// A crumb that switches between siblings.
    pub fn switcher(mut self, switcher: BreadcrumbSwitcher) -> Self {
        self.entries.push(Entry::Switcher(Box::new(switcher)));
        self
    }
    /// An item that opens a menu, like a project switcher. Its trigger takes the breadcrumb's size and,
    /// as the last item, the current page's strong text.
    pub fn menu(mut self, dropdown: Dropdown) -> Self {
        self.entries.push(Entry::Menu(Box::new(dropdown)));
        self
    }
    /// `Md` or `Sm`.
    pub fn size(mut self, size: Size) -> Self {
        self.size = match size {
            Size::Lg => Size::Md,
            Size::Inline => Size::Sm,
            other => other,
        };
        self
    }
    pub fn separator(mut self, separator: BreadcrumbSeparator) -> Self {
        self.separator = separator;
        self
    }
    /// Shows at most this many items (the "…" not counted); the rest fold into a menu, even with room to
    /// spare. More fold when even these don't fit.
    pub fn max_visible(mut self, count: usize) -> Self {
        self.max_visible = Some(count);
        self
    }
    /// Whether the first item stays visible when items fold. On by default.
    pub fn keep_root(mut self, keep: bool) -> Self {
        self.keep_root = keep;
        self
    }
}

impl Layout for Breadcrumb {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

/// What the last frame measured: each entry's natural width and the room the trail has.
#[derive(Default)]
struct Fit {
    widths: Vec<Option<Pixels>>,
    available: Option<Pixels>,
}

/// The fold plan: which entries fold, and whether the edges still have to truncate.
#[derive(Debug, PartialEq)]
struct Plan {
    folded: Vec<usize>,
    shrink: bool,
    measured: bool,
}

/// Fold order is left to right, never the last item nor the root while it's kept. `max_visible` folds the
/// first ones by count; then, once every shown entry has been measured, more fold until the trail fits.
fn plan(
    foldable: &[bool],
    max_visible: Option<usize>,
    keep_root: bool,
    fit: &Fit,
    separator: Pixels,
    ellipsis: Pixels,
) -> Plan {
    let n = foldable.len();
    let order: Vec<usize> = (0..n).filter(|&i| i + 1 != n && !(keep_root && i == 0) && foldable[i]).collect();
    let counted = max_visible.map_or(0, |max| order.len().min(n.saturating_sub(max)));
    let gap = px(GAP);
    let shown_width = |i: usize| fit.widths.get(i).copied().flatten();
    let measured = fit.available.is_some() && (0..n).all(|i| order[..counted].contains(&i) || shown_width(i).is_some());
    let Some(available) = fit.available.filter(|_| measured) else {
        return Plan { folded: order[..counted].to_vec(), shrink: false, measured: false };
    };
    // Each entry goes with the separator after it, the last with none
    let group = |i: usize| shown_width(i).unwrap_or_default() + separator + gap * 2.;
    let ellipsis_group = ellipsis + separator + gap * 2.;
    let mut total = (0..n).map(group).fold(px(0.), |a, b| a + b) - separator - gap * 2.;
    for &i in &order[..counted] {
        total -= group(i);
    }
    if counted > 0 {
        total += ellipsis_group;
    }
    let mut folded = counted;
    let available = available + px(0.5);
    while folded < order.len() && total > available {
        total -= group(order[folded]);
        if folded == 0 {
            total += ellipsis_group;
        }
        folded += 1;
    }
    Plan { folded: order[..folded].to_vec(), shrink: total > available, measured: true }
}

impl RenderOnce for Breadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let size = self.size;
        let height = size.height();
        let n = self.entries.len();
        let fit = window
            .use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "fit".into()), cx, |_, _| Fit::default());
        if fit.read(cx).widths.len() != n {
            fit.update(cx, |f, _| f.widths = vec![None; n]);
        }
        let foldable: Vec<bool> = self.entries.iter().map(Entry::foldable).collect();
        let Plan { folded, shrink, measured } =
            plan(&foldable, self.max_visible, self.keep_root, fit.read(cx), self.separator.width(), height);

        let separator_kind = self.separator;
        let separator = || -> AnyElement {
            let el = match separator_kind {
                BreadcrumbSeparator::Slash => {
                    svg().path("icons/slash.svg").size(px(14.)).text_color(c.fg_weak).opacity(0.6).into_any_element()
                }
                BreadcrumbSeparator::Chevron => {
                    Chevron::new(ChevronDirection::Right).color(crate::Fg::Weak).into_any_element()
                }
            };
            div().flex().flex_none().items_center().child(el).into_any_element()
        };

        // Folded entries, for the "…" menu
        let mut hidden: Vec<MenuItem> = Vec::new();
        let mut shown: Vec<(usize, Entry)> = Vec::new();
        for (ix, entry) in self.entries.into_iter().enumerate() {
            if !folded.contains(&ix) {
                shown.push((ix, entry));
                continue;
            }
            let item = match entry {
                Entry::Item(item) => item,
                Entry::Switcher(s) => s.item,
                Entry::Menu(_) => continue,
            };
            let mut menu_item = MenuItem::new(item.id, item.label);
            if let Some(Slot::Icon(icon)) = item.leading {
                menu_item = menu_item.leading(icon);
            }
            if let Some(handler) = item.on_select {
                menu_item = menu_item.on_select(move |w, cx| handler(w, cx));
            }
            hidden.push(menu_item);
        }
        let ellipsis_after = if self.keep_root { Some(0) } else { None };
        let mut ellipsis = (!hidden.is_empty()).then(|| {
            let mut menu = Dropdown::new(
                ElementId::NamedChild(self.id.clone().into(), "more".into()),
                Button::icon(
                    ElementId::NamedChild(self.id.clone().into(), "more-trigger".into()),
                    Icon::MoreHorizontal,
                    "Show hidden breadcrumbs",
                )
                .variant(Variant::Ghost)
                .size(size),
            );
            for item in hidden {
                menu = menu.item(item);
            }
            div().flex().flex_none().items_center().child(menu).into_any_element()
        });

        let available = fit.clone();
        let mut row = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .items_center()
            .gap(px(GAP))
            .w_full()
            .min_w_0()
            .body_text(crate::typography(cx))
            // Until the first measurement the trail clips instead of spilling out
            .when(!measured, |d| d.overflow_hidden())
            .test_support()
            .on_prepaint(move |bounds, _, cx| {
                let width = bounds.size.width;
                available.update(cx, |f, cx| {
                    if f.available.is_none_or(|a| (a - width).abs() > px(0.5)) {
                        f.available = Some(width);
                        cx.notify();
                    }
                });
            });
        if ellipsis_after.is_none()
            && let Some(e) = ellipsis.take()
        {
            row = row.child(e).child(separator());
        }
        let count = shown.len();
        for (pos, (ix, entry)) in shown.into_iter().enumerate() {
            // The first and last item shrink and truncate once nothing is left to fold; the others fold
            let edge = ix == 0 || ix + 1 == n;
            let squeeze = edge && shrink;
            let last = ix + 1 == n;
            let el = match entry {
                Entry::Item(item) => crumb(item, size, height, squeeze, &c),
                Entry::Switcher(s) => switcher(*s, size, height, squeeze, &c),
                Entry::Menu(dropdown) => (*dropdown)
                    .map_trigger(|b| {
                        let b = b.variant(Variant::Ghost).size(size).shrink();
                        if last { b.strong() } else { b }
                    })
                    .when(squeeze, |d| d.min_w_0())
                    .into_any_element(),
            };
            // Natural widths are measured while the entry doesn't shrink
            let fit = fit.clone();
            row = row.child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .when(squeeze, |d| d.min_w_0())
                    .when(!squeeze, |d| d.flex_none())
                    .child(el)
                    .when(!squeeze, |d| {
                        d.child(
                            canvas(
                                move |bounds, _, cx| {
                                    let width = bounds.size.width;
                                    fit.update(cx, |f, cx| {
                                        let Some(slot) = f.widths.get_mut(ix) else { return };
                                        if slot.is_none_or(|w| (w - width).abs() > px(0.5)) {
                                            *slot = Some(width);
                                            cx.notify();
                                        }
                                    });
                                },
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full(),
                        )
                    }),
            );
            if pos + 1 < count {
                row = row.child(separator());
            }
            if Some(ix) == ellipsis_after
                && let Some(e) = ellipsis.take()
            {
                row = row.child(e).child(separator());
            }
        }
        self.layout.apply(row)
    }
}

/// A slot's content: a 16px icon or an avatar filling the slot box.
fn slot_content(slot: Slot, size: Size, color: gpui_kit::Hsla) -> AnyElement {
    match slot {
        Slot::Icon(icon) => icon_svg(icon.path(), color).into_any_element(),
        Slot::Chevron(direction) => icon_svg(Chevron::path(direction), color).into_any_element(),
        Slot::Avatar(avatar) => {
            let (side, font) = if size == Size::Sm { (px(16.), px(9.)) } else { (px(20.), px(10.)) };
            avatar.in_slot(side, font).into_any_element()
        }
        Slot::Keys(_) | Slot::Loader | Slot::Disclosure(_) => div().into_any_element(),
    }
}

fn crumb(item: BreadcrumbItem, size: Size, height: Pixels, squeeze: bool, c: &Colors) -> AnyElement {
    if let (Some(handler), false) = (item.on_select.clone(), item.current) {
        let mut button = Button::new(item.id, item.label)
            .variant(Variant::Ghost)
            .size(size)
            .shrink()
            .on_click(move |_, w, cx| handler(w, cx));
        if let Some(slot) = item.leading {
            button = button.leading(slot);
        }
        if let Some(slot) = item.trailing {
            button = button.trailing(slot);
        }
        return button.when(squeeze, |b| b.min_w_0()).into_any_element();
    }
    // Plain text and the current page sit in the same box as a ghost button, without its surface
    let text = if item.current { c.fg_strong } else { c.fg_subtle };
    let pad = end_padding(size, false);
    let side = height - px(8.);
    let slot_box = |slot: Slot| {
        div()
            .h(side)
            .min_w(side)
            .px(px(2.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(slot_content(slot, size, text))
    };
    div()
        .id(item.id)
        .h(height)
        .flex()
        .items_center()
        .min_w_0()
        .max_w_full()
        .whitespace_nowrap()
        .line_height(px(20.))
        .text_color(text)
        .pl(if item.leading.is_some() { px(4.) } else { pad })
        .pr(if item.trailing.is_some() { px(4.) } else { pad })
        .gap(if size == Size::Sm { px(2.) } else { px(0.) })
        .when_some(item.leading, |d, slot| d.child(slot_box(slot)))
        .child(div().px(px(2.)).min_w_0().truncate().child(super::wrapped_text::label(item.label, true)))
        .when_some(item.trailing, |d, slot| d.child(slot_box(slot)))
        .test_support()
        .into_any_element()
}

fn switcher(s: BreadcrumbSwitcher, size: Size, height: Pixels, squeeze: bool, c: &Colors) -> AnyElement {
    let BreadcrumbSwitcher {
        item,
        options,
        actions,
        value,
        trigger_label,
        search_placeholder,
        default_open,
        on_change,
    } = s;
    let id = item.id.clone();
    let mut combobox = Combobox::new(ElementId::NamedChild(id.clone().into(), "list".into()))
        .options(options)
        .value(value)
        .default_open(default_open)
        .on_change(move |values, window, cx| {
            if let (Some(handler), Some(value)) = (&on_change, values.first()) {
                handler(value, window, cx);
            }
        });
    for action in actions {
        combobox = combobox.action(action);
    }
    if let Some(placeholder) = search_placeholder {
        combobox = combobox.search_placeholder(placeholder);
    }
    if item.on_select.is_some() {
        // The label links; a narrow chevron next to it opens the list
        let chevron_id = ElementId::NamedChild(id.clone().into(), "trigger".into());
        let label = crumb(item, size, height, squeeze, c);
        // The whole segment is the list's anchor, so the list lines up with the label; pressing the label
        // follows the link instead of opening the list
        return combobox
            .custom_trigger(move |t| {
                let on_key = t.on_key.clone();
                let width = t.width.clone();
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .min_w_0()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            // Enter and Space on the label follow the link (its own keyboard click); the
                            // list's trigger would otherwise take them
                            .key_context(LABEL_CONTEXT)
                            .child(label),
                    )
                    .child(
                        div().flex().on_key_down(move |event, window, cx| on_key(event, window, cx)).child(
                            Button::icon(chevron_id, ChevronDirection::UpDown, trigger_label)
                                .variant(Variant::Ghost)
                                .size(size)
                                .narrow()
                                .selected(t.open)
                                .focus_handle(&t.focus),
                        ),
                    )
                    .on_prepaint(move |bounds, _, _| width.set(bounds.size.width))
                    .into_any_element()
            })
            .when(squeeze, |d| d.min_w_0())
            .into_any_element();
    }
    // Without a link the label itself opens the list
    let BreadcrumbItem { label, leading, current, .. } = item;
    let trigger_id = ElementId::NamedChild(id.into(), "trigger".into());
    combobox
        .custom_trigger(move |t| {
            let on_key = t.on_key.clone();
            let width = t.width.clone();
            let mut button = Button::new(trigger_id, label)
                .variant(Variant::Ghost)
                .size(size)
                .shrink()
                .trailing(ChevronDirection::UpDown)
                .selected(t.open)
                .focus_handle(&t.focus);
            if current {
                button = button.strong();
            }
            if let Some(slot) = leading {
                button = button.leading(slot);
            }
            div()
                .relative()
                .flex()
                .min_w_0()
                .on_key_down(move |event, window, cx| on_key(event, window, cx))
                .child(button)
                .on_prepaint(move |bounds, _, _| width.set(bounds.size.width))
                .into_any_element()
        })
        .when(squeeze, |d| d.min_w_0())
        .into_any_element()
}
