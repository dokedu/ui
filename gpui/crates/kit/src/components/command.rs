//! A searchable modal list of actions. Focus stays on the search field during keyboard navigation.
use super::{
    Button, Icon, InputEvent, InputState, Kbd,
    dialog::{modal_focus, modal_motion, modal_stack},
    field_frame::editor_style,
    icon::icon_svg,
    menu::step,
    overlay::{POP_IN, POP_OUT},
    wrapped_text::label,
};
use crate::typography::BodyText as _;
use crate::{Material, Radius, Tone};
use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, Context, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled, Subscription, Window,
    base::{
        self, A11yDisabledExt as _, TestSupportExt as _,
        input::{Enter, Input, MoveDown, MoveUp},
    },
    div,
    prelude::*,
    px,
};
use std::rc::Rc;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

pub struct CommandItem {
    id: ElementId,
    label: SharedString,
    value: Option<SharedString>,
    keywords: Vec<SharedString>,
    leading: Option<Icon>,
    trailing: Option<Kbd>,
    tone: Tone,
    disabled: bool,
    select: Option<Handler>,
}

impl CommandItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: None,
            keywords: vec![],
            leading: None,
            trailing: None,
            tone: Tone::Neutral,
            disabled: false,
            select: None,
        }
    }
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }
    pub fn keywords(mut self, words: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords = words.into_iter().map(Into::into).collect();
        self
    }
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    pub fn trailing(mut self, kbd: Kbd) -> Self {
        self.trailing = Some(kbd);
        self
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Rc::new(handler));
        self
    }

    fn matches(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        let text = self.value.as_ref().unwrap_or(&self.label).to_lowercase();
        let words = format!("{} {}", text, self.keywords.join(" ").to_lowercase());
        if query.split_whitespace().all(|word| words.contains(word)) {
            return true;
        }
        let mut chars = text.chars();
        query.chars().all(|needle| chars.any(|c| c == needle))
    }
}

struct State {
    open: bool,
    input: Entity<InputState>,
    highlight: Option<usize>,
    scroll: ScrollHandle,
    _shortcut: Option<Subscription>,
}
impl State {
    fn new(window: &mut Window, cx: &mut Context<Self>, shortcut: Option<&'static str>, open: bool) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        cx.subscribe(&input, |s, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                s.highlight = None;
                s.scroll.scroll_to_top_of_item(0);
                cx.notify();
            }
        })
        .detach();
        let owner = window.window_handle();
        let hotkey = shortcut.map(|shortcut| {
            let parts: Vec<_> = shortcut.split('+').collect();
            cx.observe_keystrokes(move |s, event, window, cx| {
                let key = &event.keystroke;
                let mods = &key.modifiers;
                let apple = cfg!(target_os = "macos");
                if owner == window.window_handle()
                    && key.key.eq_ignore_ascii_case(parts.last().unwrap())
                    && mods.platform == (parts.contains(&"meta") || apple && parts.contains(&"mod"))
                    && mods.control == (parts.contains(&"ctrl") || !apple && parts.contains(&"mod"))
                    && mods.alt == parts.contains(&"alt")
                    && mods.shift == parts.contains(&"shift")
                {
                    s.set_open(!s.open, window, cx);
                }
            })
        });
        Self { open, input, highlight: None, scroll: ScrollHandle::new(), _shortcut: hotkey }
    }
    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open = open;
        if open {
            self.highlight = None;
            self.scroll = ScrollHandle::new();
            self.input.update(cx, |s, cx| s.set_value("", window, cx));
        }
        cx.notify();
    }
}

#[derive(IntoElement)]
pub struct Command {
    id: ElementId,
    trigger: Button,
    placeholder: SharedString,
    empty: SharedString,
    shortcut: Option<&'static str>,
    groups: Vec<(Option<SharedString>, Vec<CommandItem>)>,
    default_open: bool,
    layout: LayoutStyle,
}
impl Command {
    pub fn new(id: impl Into<ElementId>, trigger: Button) -> Self {
        Self {
            id: id.into(),
            trigger,
            placeholder: "Search…".into(),
            empty: "No results found.".into(),
            shortcut: None,
            groups: vec![],
            default_open: false,
            layout: LayoutStyle::default(),
        }
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self
    }
    pub fn shortcut(mut self, keys: &'static str) -> Self {
        self.shortcut = Some(keys);
        self
    }
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
    pub fn group(mut self, heading: impl Into<SharedString>, items: impl IntoIterator<Item = CommandItem>) -> Self {
        self.groups.push((Some(heading.into()), items.into_iter().collect()));
        self
    }
    pub fn separator(mut self) -> Self {
        self.groups.push((None, vec![]));
        self
    }
}
impl Layout for Command {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}
impl RenderOnce for Command {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let part = |name: &'static str| ElementId::NamedChild(self.id.clone().into(), name.into());
        let state =
            window.use_keyed_state(part("state"), cx, |w, cx| State::new(w, cx, self.shortcut, self.default_open));
        let trigger_state = state.clone();
        let trigger = self.trigger.on_click(move |_, w, cx| trigger_state.update(cx, |s, cx| s.set_open(true, w, cx)));
        let root = self.layout.apply(div().flex().child(trigger));
        let s = state.read(cx);
        let (open, input, scroll) = (s.open, s.input.clone(), s.scroll.clone());
        let stack = modal_stack(&self.id, open, window, cx);
        let focus = modal_focus(&self.id, open, stack.nested, Some(input.focus_handle(cx)), window, cx);
        let dialog = base::Dialog::new(cx).focus_handle(focus);
        let Some(motion) = modal_motion(&self.id, open, stack.nested, POP_IN, POP_OUT, window, cx) else {
            return root.child(dialog.open(false));
        };
        let c = crate::theme::colors_at(window, cx, 2);
        input.update(cx, |s, cx| {
            s.set_editor_style(editor_style(&c));
            if s.presentation().placeholder() != &self.placeholder {
                s.set_placeholder(self.placeholder, window, cx);
            }
        });
        let query = input.read(cx).value().trim().to_lowercase();
        let mut rows = vec![];
        let mut actions = vec![];
        let mut enabled = vec![];
        let mut positions = vec![];
        let mut items = vec![];
        for (heading, group) in self.groups {
            let Some(heading) = heading else {
                if query.is_empty() {
                    rows.push(div().h(px(1.)).flex_none().my(px(4.)).mx(px(-4.)).bg(c.tint_strong).into_any_element());
                }
                continue;
            };
            let mut matching = group.into_iter().filter(|i| i.matches(&query)).peekable();
            if matching.peek().is_none() {
                continue;
            }
            rows.push(
                div()
                    .flex_none()
                    .px(px(10.))
                    .pt(px(6.))
                    .pb(px(4.))
                    .when(!rows.is_empty(), |r| r.mt(px(4.)))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(c.fg_weak)
                    .child(label(heading, false))
                    .into_any_element(),
            );
            for mut item in matching {
                positions.push(rows.len());
                enabled.push(!item.disabled);
                actions.push(item.select.take());
                items.push(item);
                rows.push(div().into_any_element());
            }
        }
        let current = state
            .read(cx)
            .highlight
            .filter(|&i| enabled.get(i) == Some(&true))
            .or_else(|| enabled.iter().position(|v| *v));
        state.update(cx, |s, _| s.highlight = current);
        let choose = {
            let state = state.clone();
            let actions = Rc::new(actions);
            move |ix: usize, w: &mut Window, cx: &mut App| {
                if !state.read(cx).open {
                    return;
                }
                state.update(cx, |s, cx| s.set_open(false, w, cx));
                if let Some(handler) = &actions[ix] {
                    handler(w, cx);
                }
            }
        };
        for (i, item) in items.into_iter().enumerate() {
            let pick = choose.clone();
            let hover = state.clone();
            let tone = c.tone(item.tone);
            let neutral = item.tone == Tone::Neutral;
            let row = div()
                .id(item.id)
                .role(gpui_kit::Role::ListBoxOption)
                .aria_label(item.label.clone())
                .aria_selected(current == Some(i))
                .flex()
                .flex_none()
                .items_center()
                .h(px(32.))
                .gap(px(8.))
                .px(px(10.))
                .rounded(Radius::Lg.px())
                .text_color(if neutral { c.fg } else { tone.text })
                .when(current == Some(i), |r| r.bg(if neutral { c.tint } else { tone.subtle_hover }))
                .when_some(item.leading, |r, i| r.child(icon_svg(i.path(), c.fg_subtle)))
                .child(div().flex_1().min_w_0().truncate().child(label(item.label, true)))
                .children(item.trailing)
                .when(item.disabled, |r| r.opacity(0.5))
                .when(!item.disabled, |r| {
                    r.on_mouse_move(move |_, _, cx| {
                        if hover.read(cx).highlight != Some(i) {
                            hover.update(cx, |s, cx| {
                                s.highlight = Some(i);
                                cx.notify()
                            });
                        }
                    })
                    .on_click(move |_, w, cx| pick(i, w, cx))
                });
            rows[positions[i]] = row.test_support().a11y_disabled(item.disabled).into_any_element();
        }
        let empty = enabled.is_empty();
        let moves = {
            let state = state.clone();
            let scroll = scroll.clone();
            move |key: &str, cx: &mut App| {
                cx.stop_propagation();
                if let Some(next) = step(&enabled, state.read(cx).highlight, key) {
                    scroll.scroll_to_item(positions[next]);
                    state.update(cx, |s, cx| {
                        s.highlight = Some(next);
                        cx.notify();
                    });
                }
            }
        };
        let up = moves.clone();
        let enter = state.clone();
        let content = div()
            .flex()
            .flex_col()
            .min_h_0()
            .capture_action(move |_: &MoveDown, _, cx| moves("down", cx))
            .capture_action(move |_: &MoveUp, _, cx| up("up", cx))
            .on_action(move |_: &Enter, w, cx| {
                if let Some(i) = enter.read(cx).highlight {
                    choose(i, w, cx);
                }
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .pl(px(12.))
                    .pr(px(4.))
                    .gap(px(8.))
                    .h(px(49.))
                    .border_b_1()
                    .border_color(c.border_subtle)
                    .child(icon_svg(Icon::Search.path(), c.fg_weak))
                    .child(div().flex_1().min_w_0().child(Input::new(&input))),
            )
            .child(
                div()
                    .id(part("results"))
                    .role(gpui_kit::Role::ListBox)
                    .aria_label("Command palette")
                    .track_scroll(&scroll)
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .max_h(px(320.))
                    .min_h_0()
                    .p(px(4.))
                    .children(rows),
            )
            .when(empty, |d| {
                d.child(
                    div().flex().justify_center().py(px(32.)).text_color(c.fg_subtle).child(label(self.empty, false)),
                )
            });
        let viewport = window.viewport_size();
        let radius = Radius::Xl.px();
        let popup = base::DialogPopup::new()
            .relative()
            .flex()
            .flex_col()
            .w(px(512.))
            .max_w(viewport.width - px(32.))
            .max_h(viewport.height * 0.76)
            .bg(c.layer[2])
            .rounded(radius)
            .shadow(c.material_shadows(Material::Modal))
            .child(c.material_edge(radius, None))
            .opacity(motion.panel * (1. - 0.2 * motion.back))
            .top(px(-8.) * motion.back)
            .body_text(crate::typography(cx))
            .line_height(px(20.))
            .text_color(c.fg)
            .child(content);
        root.child(
            dialog
                .layer(stack.level, !stack.nested)
                .open(true)
                .items_start()
                .pt(viewport.height * 0.12)
                .backdrop(base::DialogBackdrop::new().absolute().inset_0().bg(c.overlay).opacity(motion.backdrop))
                .popup(popup)
                .on_open_change(move |open, _, w, cx| state.update(cx, |s, cx| s.set_open(open, w, cx))),
        )
    }
}

#[test]
fn matches_words_synonyms_and_ordered_initials() {
    let item = CommandItem::new("invite", "Invite people").keywords(["Add", "member"]);
    assert!(item.matches("mem inv"));
    assert!(item.matches("ivp"));
    assert!(!item.matches("vpi"));
    assert!(!item.matches("mbr"));
}
