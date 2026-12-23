//! Picks one value from a short, known list. The trigger looks like an `Input`; the list opens in a
//! menu below it with a check on the selected option. Click, Enter, Space, Up or Down open it; Up and
//! Down move the highlight, Home and End jump, Enter or Space picks, Escape closes. Typing jumps to the
//! option starting with the typed text, like reka-ui's typeahead: in the open menu it moves the highlight;
//! on the closed trigger it picks the option right away. Use `Combobox` when the list needs a search.
//!
//! ```ignore
//! Select::new("role")
//!     .option(SelectOption::new("owner", "Owner"))
//!     .option(SelectOption::new("member", "Member"))
//!     .option(SelectOption::new("guest", "Guest").disabled(true))
//!     .value(Some(self.role.clone()))
//!     .placeholder("Choose a role")
//!     .on_change(cx.listener(|this, value: &SharedString, _, cx| {
//!         this.role = value.clone();
//!         cx.notify();
//!     }))
//! ```

use std::rc::Rc;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    Anchor, App, ElementId, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window,
    base::{self, TestSupportExt as _},
    div, px,
};

pub use crate::components::listbox::SelectOption;

use crate::components::field_frame::field_size;
use crate::components::icon::Icon;
use crate::components::listbox::{
    ConfirmHandler, Entry, KeyHandler, ListState, Pick, Trigger, options, panel, rows, step, typed_char,
};
use crate::theme::colors;
use crate::tokens::Size;

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    entries: Vec<Entry>,
    value: Option<SharedString>,
    placeholder: SharedString,
    leading: Option<Icon>,
    size: Size,
    invalid: bool,
    disabled: bool,
    default_open: bool,
    on_change: Option<ChangeHandler>,
    layout: LayoutStyle,
}

impl Select {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            value: None,
            placeholder: "Select…".into(),
            leading: None,
            size: Size::Md,
            invalid: false,
            disabled: false,
            default_open: false,
            on_change: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn option(mut self, option: SelectOption) -> Self {
        self.entries.push(Entry::Option(option));
        self
    }
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.entries.extend(options.into_iter().map(Entry::Option));
        self
    }
    /// A small heading for the options below it, up to the next label or separator.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Label(label.into()));
        self
    }
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }
    /// The selected option's value; `None` shows the placeholder.
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.value = value.map(Into::into);
        self
    }
    /// Shown while nothing is selected. "Select…" by default.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    /// An icon before the value.
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    /// `Md` or `Sm`.
    pub fn size(mut self, size: Size) -> Self {
        self.size = field_size(size);
        self
    }
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Starts with the menu open, highlighting the selected option.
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

impl Layout for Select {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let typography = crate::typography(cx);
        let default_open = self.default_open;
        let state =
            window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "list".into()), cx, |_, cx| {
                ListState::new(default_open, cx)
            });
        let s = state.read(cx);
        let (open, highlight, focus, list_focus, width, scroll) = (
            s.open && !self.disabled,
            s.highlight,
            s.focus.clone(),
            s.list_focus.clone(),
            s.trigger_width.clone(),
            s.scroll.clone(),
        );

        let entries = Rc::new(self.entries);
        let all = options(&entries);
        let values: Rc<Vec<SharedString>> = Rc::new(all.iter().map(|o| o.value.clone()).collect());
        let enabled: Rc<Vec<usize>> =
            Rc::new(all.iter().enumerate().filter(|(_, o)| !o.disabled).map(|(i, _)| i).collect());
        let selected_ix = self.value.as_ref().and_then(|v| values.iter().position(|x| x == v));
        // Typeahead searches the enabled options' labels
        let labels: Rc<Vec<(usize, SharedString)>> =
            Rc::new(enabled.iter().map(|&ix| (ix, all[ix].label.clone())).collect());
        let text = selected_ix.map(|i| all[i].label.clone());
        // A menu that starts open highlights like one opened by hand
        let highlight = match highlight {
            None if open => {
                let first = selected_ix.or_else(|| enabled.first().copied());
                state.update(cx, |s, _| s.highlight = first);
                first
            }
            h => h,
        };

        // Opening highlights the selected option, or the first one
        let open_list = {
            let (state, enabled) = (state.clone(), enabled.clone());
            move |cx: &mut App| {
                state.update(cx, |s, cx| {
                    s.open = true;
                    s.highlight = selected_ix.or_else(|| enabled.first().copied());
                    cx.notify();
                });
            }
        };
        let pick: Pick = {
            let (state, values, on_change) = (state.clone(), values.clone(), self.on_change.clone());
            Rc::new(move |ix, window, cx| {
                state.update(cx, |s, cx| {
                    s.open = false;
                    cx.notify();
                });
                if let (Some(handler), Some(value)) = (&on_change, values.get(ix)) {
                    handler(value, window, cx);
                }
            })
        };

        // On the closed trigger, typing picks the matching option without opening the menu
        let on_trigger_key: KeyHandler = {
            let (open_list, state, labels, values, on_change) =
                (open_list.clone(), state.clone(), labels.clone(), values.clone(), self.on_change.clone());
            Rc::new(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "up" | "down") {
                    cx.stop_propagation();
                    open_list(cx);
                    return;
                }
                let Some(ch) = typed_char(event) else { return };
                if ch == " " && !state.read(cx).typing() {
                    return;
                }
                cx.stop_propagation();
                let next = state.update(cx, |s, _| s.typeahead(&ch, &labels, selected_ix));
                if let (Some(ix), Some(handler)) = (next.filter(|&ix| Some(ix) != selected_ix), &on_change) {
                    handler(&values[ix], window, cx);
                }
            })
        };
        // Space while typing ahead is part of the search, so it mustn't open the menu
        let on_confirm: ConfirmHandler = {
            let state = state.clone();
            Rc::new(move |_, cx| state.read(cx).typing())
        };
        let trigger = Trigger {
            id: SharedString::from(format!("{}-trigger", self.id)).into(),
            focus,
            text,
            placeholder: self.placeholder,
            leading: self.leading,
            size: self.size,
            invalid: self.invalid,
            disabled: self.disabled,
            open,
            width: width.clone(),
            on_key: Some(on_trigger_key),
            on_confirm: Some(on_confirm),
        };
        if self.disabled {
            return self.layout.apply(div().flex().child(trigger)).into_any_element();
        }

        let id = self.id.clone();
        let selected: Vec<SharedString> = self.value.into_iter().collect();
        let popover = base::Popover::new(self.id.clone())
            .anchor(Anchor::TopLeft)
            .offset(px(6.))
            .open(open)
            .track_focus(&list_focus)
            .on_open_change({
                let state = state.clone();
                move |next, _, cx| {
                    if *next {
                        open_list(cx);
                    } else {
                        state.update(cx, |s, cx| {
                            s.open = false;
                            cx.notify();
                        });
                    }
                }
            })
            .trigger(trigger)
            .content(move |_, _, _| {
                let (rows, map) = rows(&id, &entries, &|_| true, &selected, highlight, false, &c, &state, pick.clone());
                let map = Rc::new(map);
                let key_state = state.clone();
                let key_scroll = scroll.clone();
                panel(&c, typography).min_w(width.get().max(px(192.))).child(
                    div()
                        .id(SharedString::from(format!("{id}-listbox")))
                        .test_support()
                        .track_focus(&list_focus)
                        .track_scroll(&scroll)
                        .overflow_y_scroll()
                        .max_h(px(320.))
                        .p(px(4.))
                        .flex()
                        .flex_col()
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            let current = key_state.read(cx).highlight;
                            let typing = key_state.read(cx).typing();
                            let key = event.keystroke.key.as_str();
                            let next = match key {
                                "space" if typing => key_state.update(cx, |s, _| s.typeahead(" ", &labels, current)),
                                "down" => step(&enabled, current, 1),
                                "up" => step(&enabled, current, -1),
                                "home" | "pageup" => enabled.first().copied(),
                                "end" | "pagedown" => enabled.last().copied(),
                                "enter" | "space" => {
                                    cx.stop_propagation();
                                    if let Some(ix) = current.filter(|ix| enabled.contains(ix)) {
                                        pick(ix, window, cx);
                                    }
                                    return;
                                }
                                _ => match typed_char(event) {
                                    Some(ch) => match key_state.update(cx, |s, _| s.typeahead(&ch, &labels, current)) {
                                        Some(ix) => Some(ix),
                                        None => return,
                                    },
                                    None => return,
                                },
                            };
                            cx.stop_propagation();
                            if let Some(row) = next.and_then(|n| map.iter().find(|(o, _)| *o == n)).map(|(_, r)| *r) {
                                key_scroll.scroll_to_item(row);
                            }
                            key_state.update(cx, |s, cx| {
                                s.highlight = next;
                                cx.notify();
                            });
                        })
                        .children(rows),
                )
            });
        self.layout.apply(popover).into_any_element()
    }
}
