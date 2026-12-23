//! Free-form values (keywords, domains, labels) typed as removable chips. Enter, a comma or leaving the
//! field adds the typed text as a tag, pasting adds one tag per comma-separated part; Backspace in the
//! empty field selects the last tag, a second Backspace removes it. The tags are controlled: render them from your state and update it in `on_change`. The text
//! being typed lives in the component.
//!
//! ```ignore
//! TagsInput::new("keywords")
//!     .tags(self.keywords.clone())
//!     .placeholder("Add a keyword")
//!     .on_change(cx.listener(|this, tags: &Vec<SharedString>, _, cx| {
//!         this.keywords = tags.clone();
//!         cx.notify();
//!     }))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle, halo};
use gpui_kit::{
    App, Context, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton,
    ParentElement as _, RenderOnce, SharedString, Styled, Window,
    base::{
        self, TestSupportExt as _,
        input::{Backspace, Enter, Input as BaseInput, InputEvent, InputState, Paste},
    },
    div,
    prelude::*,
    px,
};

use crate::components::field_frame::{FieldState, blur_on_outside, editor_style, field_frame, field_size, small_icon};
use crate::theme::colors;
use crate::tokens::{Radius, Size};

type Action = Rc<dyn Fn(&mut Window, &mut App)>;
type AddTags = Rc<dyn Fn(Vec<String>, &mut Window, &mut App)>;
type ChangeHandler = Rc<dyn Fn(&Vec<SharedString>, &mut Window, &mut App)>;

/// The text entry and which chip Backspace has selected.
struct Entry {
    input: Entity<InputState>,
    /// The chip a first Backspace selected; the next one removes it.
    armed: Option<usize>,
    /// Whether the entry had focus last frame, to notice it leaving.
    was_focused: bool,
    _typing: gpui_kit::Subscription,
}

impl Entry {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        // Typing again releases a chip that Backspace selected
        let typing = cx.subscribe(&input, |entry: &mut Entry, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) && entry.armed.take().is_some() {
                cx.notify();
            }
        });
        Self { input, armed: None, was_focused: false, _typing: typing }
    }
}

/// Splits pasted text into tags at commas and line breaks.
fn split_tags(text: &str) -> Vec<String> {
    text.split([',', '\n', '\r']).map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned).collect()
}

#[derive(IntoElement)]
pub struct TagsInput {
    id: ElementId,
    tags: Vec<SharedString>,
    placeholder: Option<SharedString>,
    max: Option<usize>,
    duplicates: bool,
    size: Size,
    invalid: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
    layout: LayoutStyle,
}

impl TagsInput {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tags: Vec::new(),
            placeholder: None,
            max: None,
            duplicates: false,
            size: Size::Md,
            invalid: false,
            disabled: false,
            on_change: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn tags(mut self, tags: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.tags = tags.into_iter().map(Into::into).collect();
        self
    }
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }
    /// The most tags allowed. Zero removes the limit.
    pub fn max(mut self, max: usize) -> Self {
        self.max = (max > 0).then_some(max);
        self
    }
    /// Allows the same tag twice. Off by default.
    pub fn duplicates(mut self, duplicates: bool) -> Self {
        self.duplicates = duplicates;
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
    /// Called with the full new list after a tag is added or removed.
    pub fn on_change(mut self, handler: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Layout for TagsInput {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for TagsInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let disabled = self.disabled;
        let entry =
            window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "entry".into()), cx, Entry::new);
        let input = entry.read(cx).input.clone();
        let armed = entry.read(cx).armed.filter(|ix| *ix < self.tags.len());
        let focused = input.read(cx).focus_handle(cx).is_focused(window);
        let placeholder = self.placeholder.clone().unwrap_or_default();
        // CSS reserves one ch per placeholder character plus the entry's horizontal padding.
        let entry_min = if placeholder.is_empty() {
            px(80.)
        } else {
            let typography = crate::typography(cx);
            let mut run = window.text_style().to_run(1);
            run.font.family = typography.family().into();
            let zero = window.text_system().shape_line("0".into(), typography.body_size(), &[run], None);
            zero.width() * placeholder.encode_utf16().count() as f32 + px(12.)
        };
        input.update(cx, |state, cx| {
            state.set_editor_style(editor_style(&c));
            if state.presentation().placeholder() != &placeholder {
                state.set_placeholder(placeholder, window, cx);
            }
            // Read-only rather than the base's disabled, which would dim the text a second time under the
            // frame's opacity
            if state.presentation().is_readonly() != disabled {
                state.set_readonly(disabled, cx);
            }
        });

        let (min_h, chip_h, chip_pl, delete, glyph, entry_px) = match self.size {
            Size::Sm => (px(28.), px(20.), px(4.), px(16.), 12., px(4.)),
            _ => (px(32.), px(24.), px(6.), px(20.), 14., px(6.)),
        };
        let tags = Rc::new(self.tags);
        let on_change = self.on_change;
        let (max, duplicates) = (self.max, self.duplicates);

        // Adds tags, skipping duplicates and stopping at the limit
        let add: AddTags = {
            let (tags, on_change) = (tags.clone(), on_change.clone());
            Rc::new(move |texts, window, cx| {
                let mut next = (*tags).clone();
                for text in texts {
                    let full = max.is_some_and(|max| next.len() >= max);
                    let duplicate = !duplicates && next.iter().any(|t| t.as_ref() == text);
                    if !full && !duplicate {
                        next.push(text.into());
                    }
                }
                if next.len() != tags.len()
                    && let Some(handler) = &on_change
                {
                    handler(&next, window, cx);
                }
            })
        };
        // Adds the typed text as a tag and clears the entry; a rejected tag (duplicate, over the limit) stays
        let commit: Action = {
            let (tags, input, add) = (tags.clone(), input.clone(), add.clone());
            Rc::new(move |window, cx| {
                let text = input.read(cx).value().trim().to_string();
                if text.is_empty() {
                    return;
                }
                let full = max.is_some_and(|max| tags.len() >= max);
                let duplicate = !duplicates && tags.iter().any(|t| t.as_ref() == text);
                if full || duplicate {
                    return;
                }
                input.update(cx, |state, cx| state.set_value("", window, cx));
                add(vec![text], window, cx);
            })
        };
        // Like Dokedu's add-on-blur: leaving the field keeps what was typed as a tag
        let left = entry.read(cx).was_focused && !focused;
        entry.update(cx, |entry, _| entry.was_focused = focused);
        if left && !disabled {
            let commit = commit.clone();
            window.defer(cx, move |window, cx| commit(window, cx));
        }
        let remove = {
            let (tags, on_change) = (tags.clone(), on_change.clone());
            move |ix: usize, window: &mut Window, cx: &mut App| {
                let mut next = (*tags).clone();
                if ix < next.len() {
                    next.remove(ix);
                    if let Some(handler) = &on_change {
                        handler(&next, window, cx);
                    }
                }
            }
        };

        let (hover, strong, subtle, chip_bg, ring) = (c.tint_strong, c.fg_strong, c.fg_subtle, c.tint, c.ring_strong);
        let remove_last = remove.clone();
        let chips: Vec<_> = tags
            .iter()
            .enumerate()
            .map(|(ix, tag)| {
                let remove = remove.clone();
                let entry = entry.clone();
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .max_w_full()
                    .min_w_0()
                    .gap(px(2.))
                    .h(chip_h)
                    .pl(chip_pl)
                    .pr(px(2.))
                    .rounded(Radius::Md.px())
                    .bg(chip_bg)
                    .child(div().min_w_0().truncate().child(tag.clone()))
                    .child(
                        base::Button::new(SharedString::from(format!("{}-remove-{ix}", self.id)))
                            .accessibility_label(format!("Remove {tag}"))
                            .size(delete)
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .rounded(Radius::Sm.px())
                            .text_color(subtle)
                            .disabled(disabled)
                            .when(!disabled, |b| b.hover(move |s| s.bg(hover).text_color(strong)))
                            .on_click(move |_, window, cx| {
                                entry.update(cx, |entry, _| entry.armed = None);
                                remove(ix, window, cx);
                            })
                            .child(small_icon("icons/close.svg", glyph, subtle)),
                    )
                    .when(armed == Some(ix), |chip| chip.child(halo(Radius::Md.px(), 0., 2., ring)))
            })
            .collect();

        let id = self.id.clone();
        let focus_input = input.clone();
        let field = div()
            .id(self.id.clone())
            .test_support()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(4.))
            .p(px(4.))
            .w_full()
            .min_w_0()
            .min_h(min_h)
            .body_text(crate::typography(cx))
            .line_height(px(20.))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !disabled {
                    focus_input.update(cx, |state, cx| state.focus(window, cx));
                }
            })
            .when(!disabled, |field| {
                let commit_enter = commit.clone();
                let commit_comma = commit.clone();
                let add_pasted = add.clone();
                let entry_back = entry.clone();
                let count = tags.len();
                field
                    .on_action(move |_: &Enter, window, cx| commit_enter(window, cx))
                    // The entry passes Backspace up only when it's empty at the start
                    .on_action(move |_: &Backspace, window, cx| {
                        if count == 0 {
                            return;
                        }
                        let armed = entry_back.read(cx).armed;
                        if armed == Some(count - 1) {
                            entry_back.update(cx, |entry, cx| {
                                entry.armed = None;
                                cx.notify();
                            });
                            remove_last(count - 1, window, cx);
                        } else {
                            entry_back.update(cx, |entry, cx| {
                                entry.armed = Some(count - 1);
                                cx.notify();
                            });
                        }
                    })
                    // Like Dokedu's add-on-paste: pasted text becomes tags, split at commas and lines. A
                    // capture handler, so it runs before the entry's own paste.
                    .capture_action(move |_: &Paste, window, cx| {
                        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
                            return;
                        };
                        let pasted = split_tags(&text);
                        if !pasted.is_empty() {
                            cx.stop_propagation();
                            add_pasted(pasted, window, cx);
                        }
                    })
                    .capture_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key_char.as_deref() == Some(",") {
                            window.prevent_default();
                            cx.stop_propagation();
                            commit_comma(window, cx);
                        }
                    })
            })
            .children(chips)
            .child(
                div()
                    .id(SharedString::from(format!("{id}-entry")))
                    .flex_1()
                    .min_w(entry_min)
                    .h(chip_h)
                    .px(entry_px)
                    .flex()
                    .items_center()
                    .child(div().w_full().child(BaseInput::new(&input))),
            );
        let field = field_frame(
            field,
            &c,
            SharedString::from(format!("tags-{}", self.id)),
            Radius::Lg.px(),
            FieldState { active: focused, invalid: self.invalid, disabled },
        );
        self.layout.apply(blur_on_outside(field, &input.read(cx).focus_handle(cx), window))
    }
}
