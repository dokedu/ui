//! Pieces `Select` and `Combobox` share: options, the field-looking trigger, the menu panel and its
//! rows, and the keyboard highlight. Positioning, dismissal and focus restore come from `gpui-base`'s
//! Popover; it leaves moving through a list to the caller, which this does with a highlighted row
//! rather than per-row focus, so the highlight can start on the selected option.

use crate::typography::BodyText as _;
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui_kit::{
    AnyElement, App, Context, ElementId, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    RenderOnce, ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled, Window,
    base::{self, TestSupportExt as _, TestTextExt as _},
    canvas, div,
    prelude::*,
    px,
};

use crate::components::avatar::Avatar;
use crate::components::field_frame::{FieldState, disabled_shield, outline_surface};
use crate::components::icon::{Chevron, ChevronDirection, Icon, icon_svg};
use crate::theme::Colors;
use crate::tokens::{Material, Radius, Size};

/// What an option shows before its label.
#[derive(Clone)]
pub(crate) enum Leading {
    Icon(Icon),
    Avatar(Box<Avatar>),
}

/// One choice in a `Select` or `Combobox`.
#[derive(Clone)]
pub struct SelectOption {
    pub(crate) value: SharedString,
    pub(crate) label: SharedString,
    pub(crate) leading: Option<Leading>,
    pub(crate) disabled: bool,
}

impl SelectOption {
    /// `value` is what `on_change` reports; `label` is what the list and trigger show.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { value: value.into(), label: label.into(), leading: None, disabled: false }
    }
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(Leading::Icon(icon));
        self
    }
    /// An avatar before the label, like a person in an assignee list. Shown at `Size::Sm`.
    pub fn leading_avatar(mut self, avatar: Avatar) -> Self {
        self.leading = Some(Leading::Avatar(Box::new(avatar)));
        self
    }
    /// Shown dimmed; can't be picked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Clone)]
pub(crate) enum Entry {
    Option(SelectOption),
    Label(SharedString),
    Separator,
}

/// Open state, highlighted option (an index into the options, skipping labels and separators), the
/// list's scroll position, and the trigger's width so the menu can match it.
pub(crate) struct ListState {
    pub open: bool,
    pub highlight: Option<usize>,
    pub scroll: ScrollHandle,
    pub trigger_width: Rc<Cell<Pixels>>,
    pub focus: FocusHandle,
    pub list_focus: FocusHandle,
    /// What typeahead has collected so far, and when the last key came.
    typed: String,
    typed_at: Option<Instant>,
}

impl ListState {
    pub fn new(open: bool, cx: &mut Context<Self>) -> Self {
        Self {
            open,
            highlight: None,
            scroll: ScrollHandle::new(),
            trigger_width: Rc::new(Cell::new(px(0.))),
            focus: cx.focus_handle().tab_stop(true),
            list_focus: cx.focus_handle(),
            typed: String::new(),
            typed_at: None,
        }
    }

    /// Whether a typeahead search is in progress, so Space adds to it instead of picking or opening.
    pub fn typing(&self) -> bool {
        self.typed_at.is_some_and(|at| at.elapsed() < TYPEAHEAD_RESET) && !self.typed.is_empty()
    }

    /// Typeahead, like reka-ui's: `key` extends the search (it starts over after a second without typing) and
    /// the result is the next enabled option, after `current`, whose label starts with it. Typing one letter
    /// over and over cycles through the options starting with that letter.
    pub fn typeahead(&mut self, key: &str, labels: &[(usize, SharedString)], current: Option<usize>) -> Option<usize> {
        if !self.typing() {
            self.typed.clear();
        }
        self.typed.push_str(&key.to_lowercase());
        self.typed_at = Some(Instant::now());
        let mut chars = self.typed.chars();
        let first = chars.next()?;
        let search: String = if chars.all(|c| c == first) { first.to_string() } else { self.typed.clone() };
        let start = current.and_then(|c| labels.iter().position(|(ix, _)| *ix == c)).unwrap_or(0);
        let mut wrapped: Vec<&(usize, SharedString)> = labels[start..].iter().chain(&labels[..start]).collect();
        // A one-letter search moves on from the current option
        if search.chars().count() == 1 {
            wrapped.retain(|(ix, _)| Some(*ix) != current);
        }
        wrapped.iter().find(|(_, label)| label.to_lowercase().starts_with(&search)).map(|(ix, _)| *ix)
    }
}

const TYPEAHEAD_RESET: Duration = Duration::from_secs(1);

/// The character a key press types, for typeahead: one printable character without Cmd, Ctrl or Alt.
pub(crate) fn typed_char(event: &gpui_kit::KeyDownEvent) -> Option<String> {
    let k = &event.keystroke;
    if k.modifiers.control || k.modifiers.platform || k.modifiers.alt || k.modifiers.function {
        return None;
    }
    let ch = k.key_char.clone().or_else(|| (k.key.chars().count() == 1).then(|| k.key.clone()))?;
    let mut chars = ch.chars();
    let c = chars.next()?;
    (chars.next().is_none() && !c.is_control()).then_some(ch)
}

pub(crate) fn options(entries: &[Entry]) -> Vec<&SelectOption> {
    entries
        .iter()
        .filter_map(|e| match e {
            Entry::Option(o) => Some(o),
            _ => None,
        })
        .collect()
}

/// The next pickable option from `current`, `delta` steps through `candidates` (option indices in
/// list order). Starts at the first or last when nothing is highlighted; stops at the ends.
pub(crate) fn step(candidates: &[usize], current: Option<usize>, delta: isize) -> Option<usize> {
    if candidates.is_empty() {
        return None;
    }
    let Some(pos) = current.and_then(|c| candidates.iter().position(|&i| i == c)) else {
        return Some(if delta >= 0 { candidates[0] } else { candidates[candidates.len() - 1] });
    };
    let next = (pos as isize + delta).clamp(0, candidates.len() as isize - 1) as usize;
    Some(candidates[next])
}

/// The field-looking button that opens the menu.
#[derive(IntoElement)]
pub(crate) struct Trigger {
    pub id: ElementId,
    pub focus: FocusHandle,
    pub text: Option<SharedString>,
    pub placeholder: SharedString,
    pub leading: Option<Icon>,
    pub size: Size,
    pub invalid: bool,
    pub disabled: bool,
    pub open: bool,
    pub width: Rc<Cell<Pixels>>,
    pub on_key: Option<KeyHandler>,
    /// Runs before Space or Enter opens the menu; returning true keeps it closed (Space during typeahead).
    pub on_confirm: Option<ConfirmHandler>,
}

impl base::Selectable for Trigger {
    fn selected(mut self, selected: bool) -> Self {
        self.open = selected;
        self
    }
    fn is_selected(&self) -> bool {
        self.open
    }
}

impl RenderOnce for Trigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = crate::theme::colors_at(window, cx, 2);
        let (height, gap, pad) = match self.size {
            Size::Sm => (px(28.), px(6.), px(8.)),
            _ => (px(32.), px(8.), px(10.)),
        };
        let keyboard_focus = self.focus.is_focused(window) && window.last_input_was_keyboard();
        let width = self.width;
        let (text, color) = match self.text {
            Some(text) => (text, c.fg_strong),
            None => (self.placeholder, c.fg_weak),
        };
        let group = SharedString::from(format!("trigger-{}", self.id));
        let surface = outline_surface(
            &c,
            group.clone(),
            FieldState { active: keyboard_focus || self.invalid, invalid: self.invalid, disabled: self.disabled },
            false,
        );
        div()
            .id(self.id.clone())
            .relative()
            .group(group)
            .when(self.disabled, |d| d.opacity(0.4))
            .child(surface)
            .test_support()
            .h(height)
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .gap(gap)
            .px(pad)
            .body_text(crate::typography(cx))
            .line_height(px(20.))
            .when(!self.disabled, |el| el.track_focus(&self.focus))
            .when_some(self.on_key.filter(|_| !self.disabled), |el, on_key| {
                el.on_key_down(move |event, window, cx| on_key(event, window, cx))
            })
            .when_some(self.on_confirm.filter(|_| !self.disabled), |el, on_confirm| {
                el.capture_action(move |_: &base::actions::Confirm, window, cx| {
                    if on_confirm(window, cx) {
                        cx.stop_propagation();
                    }
                })
            })
            .child(
                canvas(move |bounds, _, _| width.set(bounds.size.width), |_, _, _, _| {})
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            )
            .when_some(self.leading, |el, icon| el.child(icon_svg(icon.path(), c.fg_weak)))
            .child(div().flex_1().min_w_0().truncate().text_color(color).child(text.clone()).test_text(text))
            .child(Chevron::new(ChevronDirection::UpDown).color(crate::tokens::Fg::Weak))
            .when(self.disabled, |d| d.child(disabled_shield()))
    }
}

/// The menu surface: `Material::Menu`, 12px corners. It doesn't clip (the lists scroll and clip themselves):
/// clipping would hide the material edge, which is drawn just outside the panel.
pub(crate) fn panel(c: &Colors, typography: crate::Typography) -> gpui_kit::Div {
    div()
        .flex()
        .flex_col()
        .rounded(Radius::Xl.px())
        .bg(c.layer[2])
        .relative()
        .shadow(c.material_shadows(Material::Menu))
        .child(c.material_edge(Radius::Xl.px(), None))
        .body_text(typography)
        .line_height(px(20.))
        .text_color(c.fg_strong)
}

/// An option's leading icon or avatar.
pub(crate) fn leading_element(leading: Leading, c: &Colors) -> AnyElement {
    match leading {
        Leading::Icon(icon) => icon_svg(icon.path(), c.fg_subtle).into_any_element(),
        Leading::Avatar(avatar) => avatar.size(Size::Sm).into_any_element(),
    }
}

/// A command row in a combobox's footer: like an option, without the check column. The caller adds
/// `test_support` after its handlers.
pub(crate) fn action_row(
    id: SharedString,
    label: SharedString,
    leading: Option<Icon>,
    disabled: bool,
    highlighted: bool,
    c: &Colors,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .min_h(px(32.))
        .gap(px(8.))
        .py(px(6.))
        .px(px(10.))
        .rounded(Radius::Lg.px())
        .when(highlighted && !disabled, |row| row.bg(c.surface_hover))
        .when(disabled, |row| row.opacity(0.5))
        .when_some(leading, |row, icon| row.child(icon_svg(icon.path(), c.fg_subtle)))
        .child(div().flex_1().min_w_0().truncate().child(label))
}

pub(crate) type Pick = Rc<dyn Fn(usize, &mut Window, &mut App)>;
pub(crate) type KeyHandler = Rc<dyn Fn(&gpui_kit::KeyDownEvent, &mut Window, &mut App)>;
pub(crate) type ConfirmHandler = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// The rows for `entries`, keeping only options `visible` accepts (and the labels of groups that
/// still have options). Returns the rows and, per option index, the row index for scrolling.
#[allow(clippy::too_many_arguments, reason = "an internal builder shared by Select and Combobox")]
pub(crate) fn rows(
    id: &ElementId,
    entries: &[Entry],
    visible: &dyn Fn(&SelectOption) -> bool,
    selected: &[SharedString],
    highlight: Option<usize>,
    filtering: bool,
    c: &Colors,
    state: &gpui_kit::Entity<ListState>,
    pick: Pick,
) -> (Vec<AnyElement>, Vec<(usize, usize)>) {
    let mut out: Vec<AnyElement> = Vec::new();
    let mut map = Vec::new();
    let mut option_ix = 0;
    for (ix, entry) in entries.iter().enumerate() {
        match entry {
            Entry::Separator => {
                if !filtering {
                    out.push(div().h(px(1.)).mx(px(-4.)).my(px(4.)).bg(c.tint_strong).into_any_element());
                }
            }
            Entry::Label(label) => {
                // A group's label shows while any option before the next label or separator does
                let group_visible = entries[ix + 1..]
                    .iter()
                    .take_while(|e| matches!(e, Entry::Option(_)))
                    .any(|e| matches!(e, Entry::Option(o) if visible(o)));
                if group_visible {
                    out.push(
                        div()
                            .px(px(10.))
                            .pt(px(6.))
                            .pb(px(4.))
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_color(c.fg_weak)
                            .child(label.clone())
                            .into_any_element(),
                    );
                }
            }
            Entry::Option(option) => {
                let this = option_ix;
                option_ix += 1;
                if !visible(option) {
                    continue;
                }
                map.push((this, out.len()));
                let is_selected = selected.contains(&option.value);
                let highlighted = highlight == Some(this);
                let disabled = option.disabled;
                let pick = pick.clone();
                let hover_state = state.clone();
                out.push(
                    div()
                        .id(SharedString::from(format!("{id}-option-{}", option.value)))
                        .test_support()
                        .relative()
                        .flex()
                        .flex_none()
                        .items_center()
                        .min_h(px(32.))
                        .gap(px(8.))
                        .py(px(6.))
                        .pl(px(10.))
                        .pr(px(32.))
                        .rounded(Radius::Lg.px())
                        .when(highlighted && !disabled, |row| row.bg(c.surface_hover))
                        .when(disabled, |row| row.opacity(0.5))
                        .when(!disabled, |row| {
                            row.on_mouse_move(move |_, _, cx| {
                                if hover_state.read(cx).highlight != Some(this) {
                                    hover_state.update(cx, |s, cx| {
                                        s.highlight = Some(this);
                                        cx.notify();
                                    });
                                }
                            })
                            .on_click(move |_, window, cx| pick(this, window, cx))
                        })
                        .when_some(option.leading.clone(), |row, leading| row.child(leading_element(leading, c)))
                        .child(div().flex_1().min_w_0().truncate().child(option.label.clone()))
                        .when(is_selected, |row| {
                            row.child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .right(px(10.))
                                    .flex()
                                    .items_center()
                                    .child(icon_svg(Icon::Check.path(), c.fg_strong)),
                            )
                        })
                        .into_any_element(),
                );
            }
        }
    }
    (out, map)
}
