//! A pill: a sunken track of options where the selected one sits raised on it. It's the shared look of
//! `Segmented` and the pill variant of `Tabs`; apps usually reach for those two, which add their meaning.
//!
//! Arrow keys move focus between the items (Home and End jump to the ends); Enter or Space selects.
//!
//! ```ignore
//! Pill::new("view")
//!     .item(PillItem::new("Inbox").leading(Icon::Inbox))
//!     .item(PillItem::new("Invites").trailing("3"))
//!     .item(PillItem::icon(Icon::Users, "People"))
//!     .selected(self.view)
//!     .on_change(cx.listener(|this, ix: &usize, _, cx| { this.view = *ix; cx.notify() }))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle, drop_shadow, halo};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled, Window,
    base, div, prelude::*, px,
};

use crate::components::icon::{Icon, icon_svg};
use crate::components::roving;
use crate::theme::colors;
use crate::tokens::{Radius, Size};

/// One option in a `Pill`, `Segmented` or pill `Tabs`.
pub struct PillItem {
    pub(crate) label: SharedString,
    pub(crate) leading: Option<Icon>,
    pub(crate) trailing: Option<SharedString>,
    pub(crate) icon_only: bool,
    pub(crate) disabled: bool,
}

impl PillItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), leading: None, trailing: None, icon_only: false, disabled: false }
    }
    /// Same as `new`; reads better for text-only options next to `icon(..)`.
    pub fn label(label: impl Into<SharedString>) -> Self {
        Self::new(label)
    }
    /// An icon-only, square option. The label is read to screen readers.
    pub fn icon(icon: Icon, label: impl Into<SharedString>) -> Self {
        Self { leading: Some(icon), icon_only: true, ..Self::new(label) }
    }
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    /// Quiet text after the label, like a count.
    pub fn trailing(mut self, text: impl Into<SharedString>) -> Self {
        self.trailing = Some(text.into());
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

pub(super) type MeasureItem = Rc<dyn Fn(usize, gpui_kit::Bounds<gpui_kit::Pixels>)>;
pub(crate) type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Pill {
    id: ElementId,
    items: Vec<PillItem>,
    selected: usize,
    animated: bool,
    motion: Option<std::rc::Rc<dyn Fn()>>,
    measure: Option<super::pill::MeasureItem>,
    size: Size,
    disabled: bool,
    select_on_focus: bool,
    on_change: Option<ChangeHandler>,
    layout: LayoutStyle,
}

impl Pill {
    pub(super) fn host_callbacks(mut self, motion: Option<Rc<dyn Fn()>>, measure: Option<MeasureItem>) -> Self {
        self.motion = motion;
        self.measure = measure;
        self
    }
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selected: 0,
            animated: true,
            motion: None,
            measure: None,
            size: Size::Md,
            disabled: false,
            select_on_focus: false,
            on_change: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn item(mut self, item: PillItem) -> Self {
        self.items.push(item);
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = PillItem>) -> Self {
        self.items.extend(items);
        self
    }
    /// Slide the selection between items. Reduced motion always switches immediately.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }
    /// `Md` (32px items) or `Sm` (28px items).
    pub fn size(mut self, size: Size) -> Self {
        self.size = match size {
            Size::Lg => Size::Md,
            Size::Inline => Size::Sm,
            other => other,
        };
        self
    }
    /// Disables every item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Selects the item the arrow keys move to, like tabs. Off by default: Enter or Space selects.
    pub(crate) fn select_on_focus(mut self) -> Self {
        self.select_on_focus = true;
        self
    }
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
    pub(crate) fn on_change_rc(mut self, handler: Option<ChangeHandler>) -> Self {
        self.on_change = handler;
        self
    }
}

impl Layout for Pill {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Pill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let item_height = self.size.height();
        let pad = if self.size == Size::Sm { px(8.) } else { px(10.) };
        let enabled: Vec<bool> = self.items.iter().map(|i| !i.disabled && !self.disabled).collect();
        let handles = roving::handles(&self.id, &enabled, self.selected, window, cx);
        // Only report real changes: clicking the selected item again does nothing
        let selected_now = self.selected;
        let on_change: Option<ChangeHandler> = self.on_change.map(|h| {
            Rc::new(move |ix: &usize, w: &mut Window, cx: &mut App| {
                if *ix != selected_now {
                    h(ix, w, cx)
                }
            }) as ChangeHandler
        });

        let indicator = Indicator::new(&self.id, self.animated, self.selected, self.items.len(), 0., window, cx);
        if indicator.running
            && let Some(request) = &self.motion
        {
            request();
        }
        let selected_colors = crate::theme::colors_at(window, cx, 3);
        let raised = || {
            let c = &selected_colors;
            div().absolute().rounded(Radius::Lg.px()).bg(c.layer[3]).shadow(vec![
                foundation::edge(c.rim_width, c.shadow_ring),
                drop_shadow(1., 1., c.shadow_layer),
                drop_shadow(0.5, 1., c.shadow_layer),
            ])
        };
        let mut track = div()
            .id(self.id.clone())
            .flex()
            .flex_none()
            .items_center()
            .relative()
            .when_some(indicator.bounds, |d, (left, width)| {
                d.child(raised().top_0().left(left).w(width).h(item_height))
            })
            .rounded(Radius::Lg.px())
            .bg(c.tint_subtle_solid)
            .on_key_down(roving::on_key(
                handles.clone(),
                enabled.clone(),
                if self.select_on_focus { on_change.clone() } else { None },
            ));

        for (ix, item) in self.items.into_iter().enumerate() {
            let selected = ix == self.selected;
            let disabled = !enabled[ix];
            let group = SharedString::from(format!("pill-{}-{ix}", self.id));
            let text = if selected { selected_colors.fg_strong } else { c.fg_subtle };
            let hover_text = c.fg_strong;
            let handler = on_change.clone();
            let focus = &handles[ix];
            let show_ring = focus.is_focused(window) && window.last_input_was_keyboard();

            let mut button =
                base::Button::new(ElementId::NamedChild(self.id.clone().into(), format!("item-{ix}").into()))
                    .track_focus(focus)
                    .tab_stop(focus.tab_stop)
                    .selected(selected)
                    .disabled(disabled)
                    .group(group.clone())
                    .relative()
                    .h(item_height)
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(4.))
                    .rounded(Radius::Lg.px())
                    .body_text(crate::typography(cx))
                    .line_height(px(20.))
                    .whitespace_nowrap()
                    .text_color(text)
                    .when(disabled, |b| b.opacity(0.4))
                    .when(!disabled, |b| b.hover(move |s| s.text_color(hover_text)))
                    .on_click(move |_, window, cx| {
                        if let Some(handler) = &handler {
                            handler(&ix, window, cx);
                        }
                    });
            if item.icon_only {
                button = button.w(item_height).accessibility_label(item.label.clone());
            } else {
                button = button.px(pad);
            }
            if selected && indicator.bounds.is_none() {
                button = button.child(raised().inset_0());
            }
            if let Some(icon) = item.leading {
                let svg = icon_svg(icon.path(), text);
                button = button.child(if disabled {
                    svg
                } else {
                    svg.group_hover(group, move |s| s.text_color(hover_text))
                });
            }
            if !item.icon_only {
                button = button.child(div().px(px(2.)).child(super::wrapped_text::label(item.label, false)));
            }
            if let Some(trailing) = item.trailing {
                button = button.child(div().text_color(c.fg_weak).child(super::wrapped_text::label(trailing, false)));
            }
            if show_ring {
                button = button.child(halo(Radius::Lg.px(), 0., 2., c.ring_strong));
            }
            if let Some(measure) = self.measure.clone() {
                use gpui_kit::base::ElementExt as _;
                button = button.on_prepaint(move |bounds, _, _| measure(ix, bounds));
            }
            track = track.child(indicator.measure(ix, button));
        }
        self.layout.apply(track)
    }
}

/// Measure actual laid-out widths, including custom labels and icons. Keep the indicator
/// behind the entire row so it never covers a label while moving to the left.
pub(super) struct Indicator {
    running: bool,
    widths: Option<Rc<std::cell::RefCell<Vec<f32>>>>,
    pub bounds: Option<(gpui_kit::Pixels, gpui_kit::Pixels)>,
}

impl Indicator {
    pub fn new(
        id: &ElementId,
        animated: bool,
        selected: usize,
        count: usize,
        gap: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        if !animated || cx.reduce_motion() || selected >= count {
            return Self { widths: None, bounds: None, running: false };
        }
        let key = |key: &'static str| ElementId::NamedChild(id.clone().into(), key.into());
        let widths = window
            .use_keyed_state(key("widths"), cx, |_, _| Rc::new(std::cell::RefCell::new(Vec::new())))
            .read(cx)
            .clone();
        widths.borrow_mut().resize(count, 0.);
        let mut running = false;
        let bounds = indicator_bounds(&widths.borrow(), selected, gap).map(|(left, width)| {
            let mut slide = |name, value| {
                let sample =
                    base::transition_with_status(
                        key(name),
                        value,
                        base::Transition::new(std::time::Duration::from_millis(200))
                            .easing(base::Easing::CubicBezier { x1: 0.23, y1: 1., x2: 0.32, y2: 1. }),
                        window,
                        cx,
                    );
                running |= matches!(sample.status, base::MotionStatus::Running | base::MotionStatus::Delayed);
                px(sample.value)
            };
            (slide("indicator-left", left), slide("indicator-width", width))
        });
        Self { widths: Some(widths), bounds, running }
    }

    pub fn measure(&self, index: usize, item: impl IntoElement + ParentElement + 'static) -> gpui_kit::AnyElement {
        use gpui_kit::base::ElementExt as _;
        let Some(widths) = self.widths.clone() else { return item.into_any_element() };
        item.on_prepaint(move |bounds, window, _| {
            let width = f32::from(bounds.size.width);
            if widths.borrow().get(index).is_some_and(|&old| old != width) {
                widths.borrow_mut()[index] = width;
                window.refresh();
            }
        })
        .into_any_element()
    }
}

fn indicator_bounds(widths: &[f32], selected: usize, gap: f32) -> Option<(f32, f32)> {
    let width = *widths.get(selected)?;
    if widths[..=selected].contains(&0.) {
        return None;
    }
    Some((widths[..selected].iter().sum::<f32>() + gap * selected as f32, width))
}

#[cfg(test)]
mod tests {
    use super::indicator_bounds;
    #[test]
    fn indicator_tracks_unequal_widths_and_gaps() {
        let widths = [68., 32., 104.];
        assert_eq!(indicator_bounds(&widths, 2, 4.), Some((108., 104.)));
        assert_eq!(indicator_bounds(&widths, 1, 0.), Some((68., 32.)));
        assert_eq!(indicator_bounds(&[0., 32.], 1, 4.), None);
        assert_eq!(indicator_bounds(&widths, 3, 4.), None);
    }
}
