//! A checkbox: turns one option on or off, often inside a form. With a label, clicking the text toggles it
//! too. `indeterminate` shows a dash for a partly checked parent; activating it checks it.
//!
//! ```ignore
//! Checkbox::new("notify")
//!     .label("Email me about new members")
//!     .checked(self.notify)
//!     .on_change(cx.listener(|this, checked: &bool, _, cx| { this.notify = *checked; cx.notify() }))
//! // A label with formatting: any element, e.g. a `Stack` row of `Text`s
//! Checkbox::new("formatted")
//!     .label_content(Stack::row().gap(Space::S1).child(Text::new("Slot label with")).child(Text::new("formatting")))
//!     .accessibility_label("Slot label with formatting")
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled, Window,
    base::{self, CheckboxState},
    prelude::*,
    px, svg,
};

use crate::components::control::{
    DISABLED_OPACITY, IndicatorState, choice_indicator, dimmed, focus_handle, inline_label,
};
use crate::components::field::FieldControl;
use crate::components::icon::Icon;
use crate::theme::colors;

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    label: Option<SharedString>,
    label_content: Option<AnyElement>,
    accessible_label: Option<SharedString>,
    interaction: crate::Interaction,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    invalid: bool,
    on_change: Option<ChangeHandler>,
    layout: LayoutStyle,
}

impl Checkbox {
    pub fn interaction(mut self, value: crate::Interaction) -> Self {
        self.interaction = value;
        self
    }
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            label_content: None,
            accessible_label: None,
            interaction: Default::default(),
            checked: false,
            indeterminate: false,
            disabled: false,
            invalid: false,
            on_change: None,
            layout: LayoutStyle::default(),
        }
    }
    /// Text shown next to the box. Clicking it toggles the checkbox.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Any element as the label, for text with formatting. It's clickable like `label`; give the checkbox an
    /// `accessibility_label` too, since screen readers can't read an element's text.
    pub fn label_content(mut self, content: impl IntoElement) -> Self {
        self.label_content = Some(content.into_any_element());
        self
    }
    /// The name read to screen readers when there's no visible label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
    /// Shows a dash instead of a check, for a parent whose children are partly checked. Wins over `checked`.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// A danger edge and halo. A `Field` with an error sets this.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    /// Called with the next checked value. An indeterminate checkbox becomes checked.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Layout for Checkbox {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl FieldControl for Checkbox {
    fn invalid(self, invalid: bool) -> Self {
        Checkbox::invalid(self, invalid)
    }
    fn field_label(mut self, label: SharedString) -> Self {
        if self.accessible_label.is_none() && self.label.is_none() {
            self.accessible_label = Some(label);
        }
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let focus = focus_handle(&self.id, window, cx);
        let show_ring = self.interaction == crate::Interaction::Focus
            || (focus.is_focused(window) && window.last_input_was_keyboard());
        let state = if self.indeterminate {
            CheckboxState::Indeterminate
        } else if self.checked {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        };
        let filled = state != CheckboxState::Unchecked;
        let group = SharedString::from(format!("checkbox-{}", self.id));

        let mark = match state {
            CheckboxState::Unchecked => None,
            CheckboxState::Checked => Some(Icon::Check),
            CheckboxState::Indeterminate => Some(Icon::Minus),
        };
        let radius = px(4.);
        let box_ = choice_indicator(
            self.interaction,
            &c,
            radius,
            IndicatorState {
                filled,
                focused: show_ring,
                invalid: self.invalid,
                hover_group: (!self.disabled).then(|| group.clone()),
                disabled: self.disabled,
            },
        )
        .when_some(mark, |b, icon| {
            let color = if self.disabled { dimmed(&c, c.on_primary) } else { c.on_primary };
            b.child(svg().path(icon.path()).size(px(12.)).text_color(color))
        });

        let mut root = base::Checkbox::new(self.id.clone())
            .state(state)
            .disabled(self.disabled)
            .track_focus(&focus)
            .group(group)
            .flex()
            .items_start()
            .min_h(px(20.))
            .gap(px(8.))
            .body_text(crate::typography(cx))
            .line_height(px(20.))
            .text_color(if self.invalid { c.danger.text } else { c.fg_strong })
            .child(box_);
        if let Some(label) = self.accessible_label.clone().or_else(|| self.label.clone()) {
            root = root.accessibility_label(label);
        }
        let disabled = self.disabled;
        if let Some(content) = self.label_content {
            root = root.child(gpui_kit::div().min_w_0().when(disabled, |l| l.opacity(DISABLED_OPACITY)).child(content));
        } else if let Some(label) = self.label {
            root = root.child(inline_label(label, None, &c).when(disabled, |l| l.opacity(DISABLED_OPACITY)));
        }
        if let Some(handler) = self.on_change {
            root = root.on_change(move |next, _, window, cx| handler(&(next == CheckboxState::Checked), window, cx));
        }
        self.layout.apply(root)
    }
}
