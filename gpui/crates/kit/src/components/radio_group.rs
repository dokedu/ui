//! A radio group: pick one option from a short list. Arrow keys move the selection between enabled items,
//! and Tab enters the group at the selected item.
//!
//! ```ignore
//! RadioGroup::new("role")
//!     .item(RadioItem::new("member", "Member"))
//!     .item(RadioItem::new("admin", "Admin"))
//!     .value(self.role.clone())
//!     .on_change(cx.listener(|this, value: &SharedString, _, cx| { this.role = value.clone(); cx.notify() }))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use super::field_frame::{FieldState, outline_surface};
use super::wrapped_text::WrappedText;
use crate::tokens::{Material, Radius};
use foundation::{Layout, LayoutStyle, edge};
use gpui_kit::{
    AnyElement, App, Axis, ElementId, FocusHandle, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, RenderOnce, SharedString, Styled, Window, base, div, prelude::*, px,
};

use crate::components::control::{DISABLED_OPACITY, IndicatorState, choice_indicator, dimmed, inline_label};
use crate::components::field::FieldControl;
use crate::theme::colors;

/// One option in a `RadioGroup`.
pub struct RadioItem {
    value: SharedString,
    label: SharedString,
    leading: Option<AnyElement>,
    description: Option<SharedString>,
    suffix: Option<SharedString>,
    disabled: bool,
}

impl RadioItem {
    /// An option with its value and the text shown next to it.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            suffix: None,
            leading: None,
            description: None,
            disabled: false,
        }
    }
    /// Supporting copy below the title in a card group.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
    /// An icon or other adornment ahead of a card title.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }
    /// Secondary text after the label, like "(beta)".
    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    items: Vec<RadioItem>,
    value: Option<SharedString>,
    horizontal: bool,
    cards: bool,
    joined: bool,
    disabled: bool,
    invalid: bool,
    accessible_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    layout: LayoutStyle,
}

impl RadioGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            value: None,
            horizontal: false,
            cards: false,
            joined: false,
            disabled: false,
            invalid: false,
            accessible_label: None,
            on_change: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn item(mut self, item: RadioItem) -> Self {
        self.items.push(item);
        self
    }
    /// The selected item's value. `None` selects nothing.
    pub fn value(mut self, value: impl Into<Option<SharedString>>) -> Self {
        self.value = value.into();
        self
    }
    /// Lays the items out in a wrapping row instead of a column.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }
    /// Display the options as full-width cards, with equal widths in a row.
    pub fn cards(mut self) -> Self {
        self.cards = true;
        self
    }
    /// Join cards into a single framed row or column with dividers.
    pub fn joined(mut self) -> Self {
        self.cards = true;
        self.joined = true;
        self
    }
    /// Disables every item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// A danger edge and halo on every item. A `Field` with an error sets this.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    /// The group's name for screen readers.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible_label = Some(label.into());
        self
    }
    /// Called with the value of the item being selected.
    pub fn on_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Layout for RadioGroup {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl FieldControl for RadioGroup {
    fn invalid(self, invalid: bool) -> Self {
        RadioGroup::invalid(self, invalid)
    }
    fn field_label(mut self, label: SharedString) -> Self {
        self.accessible_label.get_or_insert(label);
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let count = self.items.len();
        let enabled: Vec<bool> = self.items.iter().map(|item| !(self.disabled || item.disabled)).collect();
        let handles: Vec<FocusHandle> = self
            .items
            .iter()
            .map(|item| {
                window
                    .use_keyed_state(
                        ElementId::NamedChild(self.id.clone().into(), format!("focus-{}", item.value).into()),
                        cx,
                        |_, cx| cx.focus_handle(),
                    )
                    .read(cx)
                    .clone()
            })
            .collect();
        // Roving tab stop, like a native radio group: Tab lands on the selected item (or the first enabled
        // one) and leaves the group on the next press
        let selected = self.items.iter().position(|item| Some(&item.value) == self.value.as_ref());
        let tab_stop = selected.filter(|&ix| enabled[ix]).or_else(|| enabled.iter().position(|&e| e));

        let mut group = base::RadioGroup::new(self.id.clone())
            .axis(if self.horizontal { Axis::Horizontal } else { Axis::Vertical })
            .flex();
        // Separate cards collapse to a single column on small screens; a joined row stays together.
        let card_row = self.horizontal && (self.joined || window.viewport_size().width >= px(640.));
        group = if self.cards {
            group = group.w_full();
            if !card_row {
                group = group.flex_col();
            }
            if self.joined {
                let radius = Radius::Lg.px();
                group
                    .relative()
                    .rounded(radius)
                    .bg(c.layer[2])
                    .shadow(c.material_shadows(Material::Small))
                    .child(c.material_edge(radius, None))
            } else {
                group.gap(if self.horizontal { px(12.) } else { px(8.) })
            }
        } else if self.horizontal {
            group.flex_row().flex_wrap().gap_x(px(16.)).gap_y(px(8.))
        } else {
            group.flex_col().gap(px(8.))
        };
        if let Some(label) = self.accessible_label {
            group = group.aria_label(label);
        }

        // Arrow keys move focus to the next enabled item, wrapping, and select it
        {
            let handles = handles.clone();
            let values: Vec<SharedString> = self.items.iter().map(|item| item.value.clone()).collect();
            let enabled = enabled.clone();
            let handler = self.on_change.clone();
            group = group.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let step: isize = match event.keystroke.key.as_str() {
                    "down" | "right" => 1,
                    "up" | "left" => -1,
                    _ => return,
                };
                let Some(current) = handles.iter().position(|h| h.is_focused(window)) else { return };
                cx.stop_propagation();
                let next = (1..=count as isize)
                    .map(|offset| (current as isize + step * offset).rem_euclid(count as isize) as usize)
                    .find(|&ix| enabled[ix]);
                if let Some(next) = next {
                    window.focus(&handles[next], cx);
                    if let Some(handler) = &handler {
                        handler(&values[next], window, cx);
                    }
                }
            });
        }

        for (ix, item) in self.items.into_iter().enumerate() {
            let checked = selected == Some(ix);
            let disabled = !enabled[ix];
            let focus = &handles[ix];
            let show_ring = focus.is_focused(window) && window.last_input_was_keyboard();
            let hover_group = SharedString::from(format!("radio-{}-{ix}", self.id));
            let dot = choice_indicator(
                crate::Interaction::Idle,
                &c,
                px(8.),
                IndicatorState {
                    filled: checked,
                    focused: show_ring && !self.cards,
                    invalid: self.invalid,
                    hover_group: (!disabled).then(|| hover_group.clone()),
                    disabled: disabled && !self.cards,
                },
            )
            .when(checked, |d| {
                d.child(div().size(px(6.)).rounded_full().bg(if disabled && !self.cards {
                    dimmed(&c, c.layer[2])
                } else {
                    c.layer[2]
                }))
            });

            let mut radio = base::Radio::new(ElementId::NamedChild(self.id.clone().into(), item.value.clone()))
                .checked(checked)
                .disabled(disabled)
                .track_focus(focus)
                .tab_stop(tab_stop == Some(ix))
                .set_position(ix + 1, count)
                .accessibility_label(item.label.clone())
                .group(hover_group.clone())
                .flex()
                .items_start()
                .body_text(crate::typography(cx))
                .line_height(px(20.))
                .text_color(if self.invalid && !self.cards { c.danger.text } else { c.fg_strong });
            if self.cards {
                let radius = Radius::Lg.px();
                let surface = if self.joined {
                    let hover = c.tint_subtle;
                    let segment = div()
                        .id("surface")
                        .absolute()
                        .inset_0()
                        .when(ix == 0 && self.horizontal, |s| s.rounded_l(radius))
                        .when(ix == 0 && !self.horizontal, |s| s.rounded_t(radius))
                        .when(ix + 1 == count && self.horizontal, |s| s.rounded_r(radius))
                        .when(ix + 1 == count && !self.horizontal, |s| s.rounded_b(radius))
                        .when(checked, |s| s.bg(c.tint))
                        .when(!checked && !disabled, |s| s.group_hover(hover_group.clone(), move |s| s.bg(hover)))
                        .when(show_ring, |s| {
                            s.shadow(vec![edge(2., if self.invalid { c.danger.ring } else { c.accent.solid })])
                        });
                    if ix > 0 {
                        radio = radio.border_color(c.border_subtle);
                        radio = if self.horizontal { radio.border_l_1() } else { radio.border_t_1() };
                    }
                    segment
                } else {
                    outline_surface(
                        &c,
                        hover_group,
                        FieldState { active: show_ring, invalid: self.invalid, disabled },
                        checked,
                    )
                };
                let text = div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(div().font_weight(FontWeight::MEDIUM).child(WrappedText::new(item.label)))
                    .when_some(item.description, |d, description| {
                        d.child(div().text_color(c.fg_subtle).child(WrappedText::new(description)))
                    });
                radio = radio
                    .relative()
                    .min_w_0()
                    .p(px(12.))
                    .gap(px(12.))
                    .when(card_row, |r| r.flex_1())
                    .when(disabled, |r| r.opacity(DISABLED_OPACITY))
                    .child(surface)
                    .when_some(item.leading, |r, leading| {
                        r.child(div().flex().flex_none().h(px(20.)).items_center().child(leading))
                    })
                    .child(text)
                    .child(dot);
            } else {
                radio = radio
                    .gap(px(8.))
                    .child(dot)
                    .child(inline_label(item.label, item.suffix, &c).when(disabled, |l| l.opacity(DISABLED_OPACITY)));
            }
            if let Some(handler) = self.on_change.clone() {
                let value = item.value.clone();
                radio = radio.on_change(move |_, _, window, cx| handler(&value, window, cx));
            }
            group = group.child(radio);
        }
        self.layout.apply(group)
    }
}
