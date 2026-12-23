//! Like `Select`, with a search field at the top of the menu for long lists. Typing filters the
//! options by label; Up and Down move the highlight, Enter picks, Escape closes. `multiple` keeps
//! the menu open and toggles options instead; the trigger lists the picked labels, or what `value_text`
//! makes of the values.
//!
//! `trigger` replaces the field-looking trigger with your own (a ghost `Button`, say); the menu then centers
//! under it. `action`s sit in a footer below the list: the arrow keys reach them like options, the search
//! never hides them, they never change the value, and they close the menu after they run.
//!
//! ```ignore
//! Combobox::new("country")
//!     .options(countries.iter().map(|(value, label)| SelectOption::new(*value, *label)))
//!     .value(Some(self.country.clone()))
//!     .on_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
//!         this.country = values[0].clone();
//!         cx.notify();
//!     }))
//! ```

use std::rc::Rc;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    Anchor, App, Context, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window,
    base::{
        self, TestSupportExt as _,
        input::{Enter, Input as BaseInput, InputEditorStyle, InputState, MoveDown, MoveUp},
    },
    div,
    prelude::*,
    px,
};

use crate::components::field_frame::field_size;
use crate::components::icon::{Icon, icon_svg};
use crate::components::listbox::{
    Entry, KeyHandler, ListState, Pick, SelectOption, Trigger, action_row, options, panel, rows, step,
};
use crate::theme::colors;
use crate::tokens::Size;

type ChangeHandler = Rc<dyn Fn(&Vec<SharedString>, &mut Window, &mut App)>;
type ValueText = Rc<dyn Fn(&[SharedString]) -> SharedString>;
type SelectHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type PopoverTrigger = Box<dyn FnOnce(base::Popover) -> base::Popover>;

/// A command in a `Combobox`'s footer, like "Invite people". It never changes the value and closes the
/// menu after it runs.
pub struct ComboboxAction {
    label: SharedString,
    leading: Option<Icon>,
    disabled: bool,
    on_select: Option<SelectHandler>,
}

impl ComboboxAction {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), leading: None, disabled: false, on_select: None }
    }
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Runs when the action is clicked or picked with Enter.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

type TriggerBuilder = Box<dyn FnOnce(CustomTrigger) -> gpui_kit::AnyElement>;

/// What a custom trigger (a breadcrumb switcher's crumb) needs: the focus handle to track, whether the
/// list is open, the cell to report its width to (the list is at least as wide), and the key handler
/// that opens the list on Up and Down.
pub(crate) struct CustomTrigger {
    pub focus: gpui_kit::FocusHandle,
    pub open: bool,
    pub width: std::rc::Rc<std::cell::Cell<gpui_kit::Pixels>>,
    pub on_key: KeyHandler,
}

/// The search field's state and the query the highlight was last reset for.
struct Search {
    input: Entity<InputState>,
    query: SharedString,
}

impl Search {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self { input: cx.new(|cx| InputState::new(window, cx)), query: SharedString::default() }
    }
}

#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    entries: Vec<Entry>,
    values: Vec<SharedString>,
    multiple: bool,
    placeholder: SharedString,
    search_placeholder: SharedString,
    empty_text: SharedString,
    leading: Option<Icon>,
    size: Size,
    invalid: bool,
    disabled: bool,
    default_open: bool,
    value_text: Option<ValueText>,
    popover_trigger: Option<PopoverTrigger>,
    actions: Vec<ComboboxAction>,
    on_change: Option<ChangeHandler>,
    custom_trigger: Option<TriggerBuilder>,
    layout: LayoutStyle,
}

impl Combobox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            values: Vec::new(),
            multiple: false,
            placeholder: "Select…".into(),
            search_placeholder: "Search…".into(),
            empty_text: "No results".into(),
            leading: None,
            size: Size::Md,
            invalid: false,
            disabled: false,
            default_open: false,
            value_text: None,
            popover_trigger: None,
            actions: Vec::new(),
            on_change: None,
            custom_trigger: None,
            layout: LayoutStyle::default(),
        }
    }
    /// What the trigger shows for the selected values, instead of their labels joined by commas.
    pub fn value_text(mut self, text: impl Fn(&[SharedString]) -> SharedString + 'static) -> Self {
        self.value_text = Some(Rc::new(text));
        self
    }
    /// Your own trigger instead of the field, like a ghost `Button`. The menu centers under it.
    pub fn trigger(mut self, trigger: impl base::Selectable + IntoElement + 'static) -> Self {
        self.popover_trigger = Some(Box::new(move |popover: base::Popover| popover.trigger(trigger)));
        self
    }
    /// A command in the footer below the list.
    pub fn action(mut self, action: ComboboxAction) -> Self {
        self.actions.push(action);
        self
    }
    /// Replaces the field trigger with another element, like a breadcrumb switcher's crumb.
    pub(crate) fn custom_trigger(
        mut self,
        build: impl FnOnce(CustomTrigger) -> gpui_kit::AnyElement + 'static,
    ) -> Self {
        self.custom_trigger = Some(Box::new(build));
        self
    }
    pub fn option(mut self, option: SelectOption) -> Self {
        self.entries.push(Entry::Option(option));
        self
    }
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.entries.extend(options.into_iter().map(Entry::Option));
        self
    }
    /// A small heading for the options below it; hidden while the search matches none of them.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Label(label.into()));
        self
    }
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }
    /// The selected value; `None` shows the placeholder.
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.values = value.map(Into::into).into_iter().collect();
        self
    }
    /// The selected values, with `multiple`.
    pub fn values(mut self, values: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.values = values.into_iter().map(Into::into).collect();
        self
    }
    /// Picking toggles an option and keeps the menu open.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }
    /// Shown in the trigger while nothing is selected. "Select…" by default.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    /// Shown in the empty search field. "Search…" by default.
    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search_placeholder = placeholder.into();
        self
    }
    /// Shown when the search matches nothing. "No results" by default.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = text.into();
        self
    }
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
    /// Called with every selected value after a pick: one value, or several with `multiple`.
    pub fn on_change(mut self, handler: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Layout for Combobox {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Combobox {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let typography = crate::typography(cx);
        let default_open = self.default_open;
        let state =
            window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "list".into()), cx, |_, cx| {
                ListState::new(default_open, cx)
            });
        let search =
            window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "search".into()), cx, Search::new);
        let input = search.read(cx).input.clone();
        let s = state.read(cx);
        let (open, focus, width, scroll) =
            (s.open && !self.disabled, s.focus.clone(), s.trigger_width.clone(), s.scroll.clone());

        let search_placeholder = self.search_placeholder.clone();
        input.update(cx, |input, cx| {
            input.set_editor_style(InputEditorStyle {
                foreground: c.fg_strong,
                muted_foreground: c.fg_weak,
                background: gpui_kit::Hsla::transparent_black(),
                border: gpui_kit::Hsla::transparent_black(),
                selection: c.accent.solid.alpha(0.25),
                caret: c.fg_strong,
                ..InputEditorStyle::default()
            });
            if input.presentation().placeholder() != &search_placeholder {
                input.set_placeholder(search_placeholder, window, cx);
            }
        });

        let entries = Rc::new(self.entries);
        let all = options(&entries);
        let query = input.read(cx).value().trim().to_lowercase();
        let matches = |o: &SelectOption| query.is_empty() || o.label.to_lowercase().contains(&query);
        // Highlight indices: the options, then the footer's actions, which the search never hides
        let option_count = all.len();
        let actions: Rc<Vec<ComboboxAction>> = Rc::new(self.actions);
        let candidates: Rc<Vec<usize>> = Rc::new(
            all.iter()
                .enumerate()
                .filter(|(_, o)| !o.disabled && matches(o))
                .map(|(i, _)| i)
                .chain(actions.iter().enumerate().filter(|(_, a)| !a.disabled).map(|(j, _)| option_count + j))
                .collect(),
        );
        let values: Rc<Vec<SharedString>> = Rc::new(all.iter().map(|o| o.value.clone()).collect());
        let first_selected = self.values.first().and_then(|v| values.iter().position(|x| x == v));

        // A new query highlights its first match
        if search.read(cx).query.as_ref() != query {
            let first = candidates.first().copied();
            let q: SharedString = query.clone().into();
            search.update(cx, |s, _| s.query = q);
            state.update(cx, |s, _| s.highlight = first);
        }
        if open && state.read(cx).highlight.is_none() && query.is_empty() {
            let first = first_selected.or_else(|| candidates.first().copied());
            state.update(cx, |s, _| s.highlight = first);
        }
        let highlight = state.read(cx).highlight;

        let labels: Vec<SharedString> = self
            .values
            .iter()
            .map(|v| all.iter().find(|o| &o.value == v).map(|o| o.label.clone()).unwrap_or_else(|| v.clone()))
            .collect();
        let text = match &self.value_text {
            Some(format) if !self.values.is_empty() => Some(format(&self.values)),
            _ => (!labels.is_empty()).then(|| SharedString::from(labels.join(", "))),
        };

        // Opening starts with an empty search, highlighting the selected option
        let open_list = {
            let (state, input) = (state.clone(), input.clone());
            let enabled: Vec<usize> = all.iter().enumerate().filter(|(_, o)| !o.disabled).map(|(i, _)| i).collect();
            move |window: &mut Window, cx: &mut App| {
                input.update(cx, |input, cx| input.set_value("", window, cx));
                state.update(cx, |s, cx| {
                    s.open = true;
                    s.highlight = first_selected.or_else(|| enabled.first().copied());
                    cx.notify();
                });
            }
        };
        let multiple = self.multiple;
        let current = Rc::new(self.values);
        let pick: Pick = {
            let (state, values, current, on_change) =
                (state.clone(), values.clone(), current.clone(), self.on_change.clone());
            let actions = actions.clone();
            Rc::new(move |ix, window, cx| {
                if let Some(action) = ix.checked_sub(option_count).and_then(|j| actions.get(j)) {
                    state.update(cx, |s, cx| {
                        s.open = false;
                        cx.notify();
                    });
                    if let Some(handler) = &action.on_select {
                        handler(window, cx);
                    }
                    return;
                }
                let Some(value) = values.get(ix).cloned() else { return };
                let next = if multiple {
                    let mut next = (*current).clone();
                    match next.iter().position(|v| *v == value) {
                        Some(pos) => {
                            next.remove(pos);
                        }
                        None => next.push(value),
                    }
                    next
                } else {
                    state.update(cx, |s, cx| {
                        s.open = false;
                        cx.notify();
                    });
                    vec![value]
                };
                if let Some(handler) = &on_change {
                    handler(&next, window, cx);
                }
            })
        };

        let on_trigger_key: KeyHandler = {
            let open_list = open_list.clone();
            Rc::new(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "up" | "down") {
                    cx.stop_propagation();
                    open_list(window, cx);
                }
            })
        };
        let custom = self.custom_trigger.take().map(|build| {
            let parts =
                CustomTrigger { focus: focus.clone(), open, width: width.clone(), on_key: on_trigger_key.clone() };
            move |is_open: bool, _: &Window, _: &App| build(CustomTrigger { open: parts.open || is_open, ..parts })
        });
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
            on_confirm: None,
        };
        if self.disabled && self.custom_trigger.is_none() && self.popover_trigger.is_none() {
            return self.layout.apply(div().flex().child(trigger)).into_any_element();
        }

        let id = self.id.clone();
        let empty_text = self.empty_text;
        let filtering = !query.is_empty();
        let visible_query = query.clone();
        let search_focus = input.read(cx).focus_handle(cx);
        let popover_trigger = self.popover_trigger;
        let popover = base::Popover::new(self.id.clone())
            .anchor(if popover_trigger.is_some() { Anchor::TopCenter } else { Anchor::TopLeft })
            .offset(px(6.))
            .open(open)
            .track_focus(&search_focus)
            .on_open_change({
                let state = state.clone();
                move |next, window, cx| {
                    if *next {
                        open_list(window, cx);
                    } else {
                        state.update(cx, |s, cx| {
                            s.open = false;
                            cx.notify();
                        });
                    }
                }
            })
            .map(|popover| match (popover_trigger, custom) {
                (Some(trigger), _) => trigger(popover),
                (None, Some(build)) => popover.trigger_with(build),
                (None, None) => popover.trigger(trigger),
            })
            .content(move |_, _, _| {
                let visible =
                    move |o: &SelectOption| visible_query.is_empty() || o.label.to_lowercase().contains(&visible_query);
                let (rows, map) =
                    rows(&id, &entries, &visible, &current, highlight, filtering, &c, &state, pick.clone());
                let map = Rc::new(map);
                let moves = {
                    let (state, scroll, candidates, map) =
                        (state.clone(), scroll.clone(), candidates.clone(), map.clone());
                    move |delta: isize, cx: &mut App| {
                        let next = step(&candidates, state.read(cx).highlight, delta);
                        if let Some(row) = next.and_then(|n| map.iter().find(|(o, _)| *o == n)).map(|(_, r)| *r) {
                            scroll.scroll_to_item(row);
                        }
                        state.update(cx, |s, cx| {
                            s.highlight = next;
                            cx.notify();
                        });
                    }
                };
                let move_up = moves.clone();
                let enter_state = state.clone();
                let empty = rows.is_empty();
                let footer: Vec<_> = actions
                    .iter()
                    .enumerate()
                    .map(|(j, action)| {
                        let ix = option_count + j;
                        let (pick, hover_state) = (pick.clone(), state.clone());
                        action_row(
                            SharedString::from(format!("{id}-action-{j}")),
                            action.label.clone(),
                            action.leading,
                            action.disabled,
                            highlight == Some(ix),
                            &c,
                        )
                        .when(!action.disabled, |row| {
                            row.on_mouse_move(move |_, _, cx| {
                                if hover_state.read(cx).highlight != Some(ix) {
                                    hover_state.update(cx, |s, cx| {
                                        s.highlight = Some(ix);
                                        cx.notify();
                                    });
                                }
                            })
                            .on_click(move |_, window, cx| pick(ix, window, cx))
                        })
                        .test_support()
                    })
                    .collect();
                panel(&c, typography)
                    .w(width.get().max(px(192.)))
                    .max_h(px(320.))
                    // The search field keeps focus; arrows move the highlight instead of its caret
                    .capture_action(move |_: &MoveDown, _, cx| {
                        cx.stop_propagation();
                        moves(1, cx);
                    })
                    .capture_action(move |_: &MoveUp, _, cx| {
                        cx.stop_propagation();
                        move_up(-1, cx);
                    })
                    .on_action(move |_: &Enter, window, cx| {
                        if let Some(ix) = enter_state.read(cx).highlight.filter(|ix| candidates.contains(ix)) {
                            pick(ix, window, cx);
                        }
                    })
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(px(8.))
                            // 36px with the rule below, like Dokedu's `h-9` with its bottom border
                            .h(px(35.))
                            .px(px(10.))
                            .child(icon_svg(Icon::Search.path(), c.fg_weak))
                            .child(div().flex_1().min_w_0().child(BaseInput::new(&input))),
                    )
                    .child(div().flex_none().h(px(1.)).bg(c.border_subtle))
                    .child(
                        div()
                            .id(SharedString::from(format!("{id}-listbox")))
                            .test_support()
                            .track_scroll(&scroll)
                            .overflow_y_scroll()
                            .min_h_0()
                            .flex_1()
                            .p(px(4.))
                            .flex()
                            .flex_col()
                            .when(empty, |list| {
                                list.child(
                                    div()
                                        .px(px(10.))
                                        .py(px(16.))
                                        .flex()
                                        .justify_center()
                                        .text_color(c.fg_subtle)
                                        .child(empty_text),
                                )
                            })
                            .children(rows),
                    )
                    .when(!footer.is_empty(), |panel| {
                        panel
                            .child(div().flex_none().h(px(1.)).bg(c.border_subtle))
                            .child(div().flex_none().p(px(4.)).flex().flex_col().children(footer))
                    })
            });
        self.layout.apply(popover).into_any_element()
    }
}
