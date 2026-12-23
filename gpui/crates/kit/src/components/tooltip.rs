//! A short label next to its trigger, shown after the pointer rests on it or right away on keyboard focus.
//!
//! Anchoring and window-edge snapping come from `gpui-base`'s Popup and the role from its Tooltip; the kit
//! adds the delay, the hover and focus tracking and the tooltip material. The tooltip only shows the
//! label: an icon-only trigger still names itself (`Button::icon` takes a label).
//!
//! ```ignore
//! Tooltip::new("settings-tip", "Settings").trigger(Button::icon("settings", Icon::Settings, "Settings"))
//! Tooltip::new("search-tip", "Search").shortcut("⌘K").side(Side::Bottom).trigger(...)
//! ```

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window, base, deferred, div, prelude::*, px,
};

use gpui_kit::base::{ElementExt as _, TestSupportExt as _};

use crate::components::hover_timing::HoverIntent;
use crate::components::layout::Text;
use crate::components::overlay::{COLLISION_PADDING, Flip, POP_IN, POP_OUT, presence};
use crate::components::popover::{Side, SideAlign, anchor};
use crate::theme::colors;
use crate::tokens::{Fg, Material, Radius, TextSize};

/// How long the pointer rests on a trigger before its tooltip shows, unless `delay` says otherwise.
pub const TOOLTIP_DELAY: Duration = Duration::from_millis(300);

#[derive(IntoElement)]
pub struct Tooltip {
    id: ElementId,
    label: SharedString,
    shortcut: Option<SharedString>,
    trigger: Option<AnyElement>,
    side: Side,
    align: SideAlign,
    delay: Duration,
    disabled: bool,
    open: Option<bool>,
    layout: LayoutStyle,
}

impl Tooltip {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: None,
            trigger: None,
            side: Side::Top,
            align: SideAlign::Center,
            delay: TOOLTIP_DELAY,
            disabled: false,
            open: None,
            layout: LayoutStyle::default(),
        }
    }
    /// The element the tooltip describes, usually a button.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }
    /// A keyboard shortcut after the label, in a quieter color.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }
    /// Which side of the trigger it shows on. Top by default.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }
    pub fn align(mut self, align: SideAlign) -> Self {
        self.align = align;
        self
    }
    /// How long the pointer rests on the trigger before the tooltip shows. 300ms by default.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }
    /// Shows only the trigger.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Shows or hides it regardless of hover and focus.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }
}

impl Layout for Tooltip {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

/// The tooltip surface: the label, then the shortcut in a quieter color.
fn panel(
    id: ElementId,
    label: SharedString,
    shortcut: Option<SharedString>,
    opacity: f32,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let c = colors(window, cx);
    div().id(ElementId::NamedChild(id.clone().into(), "tooltip".into())).test_support().max_w(px(320.)).flex().child(
        base::Tooltip::new(ElementId::NamedChild(id.into(), "popup".into()))
            .opacity(opacity)
            .max_w(px(320.))
            .px(px(8.))
            .py(px(4.))
            .flex()
            // Dokedu: a space, then the keycap's 4px margin
            .gap(px(7.))
            .rounded(Radius::Lg.px())
            .bg(c.layer[2])
            .relative()
            .shadow(c.material_shadows(Material::Tooltip))
            .child(c.material_edge(Radius::Lg.px(), None))
            .text_size(px(12.))
            .line_height(px(16.))
            .text_color(c.fg_strong)
            .child(Text::new(label).size(TextSize::Xs).color(Fg::Strong).pretty().min_w_0())
            .when_some(shortcut, |t, s| {
                t.child(div().flex_none().font_family("Menlo").text_color(c.fg_subtle).child(s))
            }),
    )
}

/// Gap between a trigger and its tooltip (Dokedu's `side-offset`).
const OFFSET: f32 = 4.;

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let part = |name: &'static str| ElementId::NamedChild(self.id.clone().into(), name.into());
        let state = window.use_keyed_state(part("hover"), cx, |_, cx| HoverIntent::new(cx));
        state.update(cx, |s, _| s.sync(self.delay, Duration::ZERO, None));
        let (shown, focus) = {
            let s = state.read(cx);
            (s.open, s.focus.clone())
        };
        // Keyboard focus anywhere inside the trigger shows the tooltip right away
        let focused = focus.contains_focused(window, cx) && window.last_input_was_keyboard();
        let visible = !self.disabled && self.open.unwrap_or(shown || focused);
        // Pops in and out (a fade; GPUI can't scale)
        let opacity = presence(part("motion"), visible, POP_IN, POP_OUT, window, cx);

        let trigger =
            div()
                .id(part("trigger"))
                .track_focus(&focus)
                .on_hover(window.listener_for(&state, |state, hovered: &bool, window, cx| {
                    state.hover_trigger(*hovered, window, cx)
                }))
                .children(self.trigger);

        // On its own side, or the opposite one when there's no room
        let offset = px(OFFSET);
        let flip = Flip::new(part("flip"), window, cx);
        let preferred = self.side;
        let side = flip.side(preferred, offset, window);
        let record = flip.clone();
        let popup = base::Popup::new(self.id.clone(), trigger)
            .anchor(anchor(side, self.align))
            .offset(offset)
            .on_position(move |resolved, trigger| record.record(trigger, resolved.bounds.size));
        let popup = match opacity {
            Some(opacity) => popup.content(
                div()
                    .child(panel(self.id, self.label, self.shortcut, opacity, window, cx))
                    .on_prepaint(move |_, window, _| flip.settle(preferred, offset, window)),
            ),
            None => popup,
        };
        self.layout.apply(popup)
    }
}

/// One tooltip shared by a row of targets, for many targets (a large grid) where a tooltip each would be
/// wasteful. It follows the pointer from target to target without waiting again, and hides when the pointer
/// leaves the row.
///
/// ```ignore
/// TooltipGroup::new("members-tip")
///     .item(Button::new("workspace", "Workspace"), "Workspace")
///     .item(Button::new("team", "Team"), "Team")
/// ```
#[derive(IntoElement)]
pub struct TooltipGroup {
    id: ElementId,
    items: Vec<(AnyElement, SharedString)>,
    side: Side,
    delay: Duration,
    forced: Option<usize>,
    toolbar: bool,
    arrange: Option<Arrange>,
    layout: LayoutStyle,
}

type Arrange = Box<dyn FnOnce(Vec<AnyElement>) -> AnyElement>;

impl TooltipGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            side: Side::Top,
            delay: TOOLTIP_DELAY,
            forced: None,
            toolbar: false,
            arrange: None,
            layout: LayoutStyle::default(),
        }
    }
    /// For small toolbars: track keyboard focus and skip the delay for 300ms after leaving.
    /// Large grids can retain the cheaper pointer-only behavior.
    pub fn toolbar(mut self) -> Self {
        self.toolbar = true;
        self
    }
    /// Lays the targets out yourself (a grid, a windowed list) instead of in a row. Gets the targets in
    /// order, already wired for the tooltip.
    pub fn arrange(mut self, arrange: impl FnOnce(Vec<AnyElement>) -> AnyElement + 'static) -> Self {
        self.arrange = Some(Box::new(arrange));
        self
    }
    /// Shows the tooltip on the target at `index` regardless of the pointer.
    pub fn open_on(mut self, index: usize) -> Self {
        self.forced = Some(index);
        self
    }
    /// A target and the label its tooltip shows. Targets sit in a row, 8px apart.
    pub fn item(mut self, target: impl IntoElement, label: impl Into<SharedString>) -> Self {
        self.items.push((target.into_any_element(), label.into()));
        self
    }
    /// Which side of the target the tooltip shows on. Top by default.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }
    /// How long the pointer rests on the row before the tooltip first shows. 300ms by default; moving
    /// between targets after that is immediate.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }
}

impl Layout for TooltipGroup {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

/// Which target of a `TooltipGroup` the pointer is on, and where each one is.
#[derive(Default)]
struct GroupTargets {
    current: Option<usize>,
    closed_at: Option<Instant>,
    bounds: Vec<Option<Bounds<Pixels>>>,
}

impl RenderOnce for TooltipGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let part = |name: &'static str| ElementId::NamedChild(self.id.clone().into(), name.into());
        let hover = window.use_keyed_state(part("hover"), cx, |_, cx| HoverIntent::new(cx));
        hover.update(cx, |s, _| s.sync(self.delay, Duration::ZERO, None));
        let targets = window
            .use_keyed_state(part("targets"), cx, |_, _| Rc::new(RefCell::new(GroupTargets::default())))
            .read(cx)
            .clone();
        targets.borrow_mut().bounds.resize(self.items.len(), None);
        let mut focused = None;
        let mut handles = Vec::new();
        if self.toolbar {
            for ix in 0..self.items.len() {
                let key = ElementId::NamedChild(self.id.clone().into(), format!("focus-{ix}").into());
                let handle = window.use_keyed_state(key, cx, |_, cx| cx.focus_handle()).read(cx).clone();
                if window.last_input_was_keyboard() && handle.contains_focused(window, cx) {
                    focused = Some(ix);
                }
                handles.push(handle);
            }
        }
        let open = self.forced.is_some() || focused.is_some() || hover.read(cx).open;
        let (current, bounds) = {
            let mut t = targets.borrow_mut();
            if let Some(ix) = self.forced.or(focused) {
                t.current = Some(ix);
            }
            (t.current, t.current.and_then(|i| t.bounds.get(i).copied().flatten()))
        };
        let label = current.and_then(|i| self.items.get(i)).map(|(_, label)| label.clone());
        let shown = open && bounds.is_some() && label.is_some();
        let opacity = presence(part("motion"), shown, POP_IN, POP_OUT, window, cx);
        // The label stays while the tooltip fades out
        let last_label = window.use_keyed_state(part("label"), cx, |_, _| SharedString::default());
        if let Some(label) = &label {
            last_label.update(cx, |l, _| *l = label.clone());
        }
        let last_label = last_label.read(cx).clone();

        let timing = targets.clone();
        let mut row = div().id(self.id.clone()).on_hover(window.listener_for(
            &hover,
            move |state, hovered: &bool, window, cx| {
                if self.toolbar {
                    let now = cx.background_executor().now();
                    let mut group = timing.borrow_mut();
                    if !*hovered && state.open {
                        group.closed_at = Some(now);
                    }
                    let skip = group.closed_at.is_some_and(|at| now.duration_since(at) < TOOLTIP_DELAY);
                    state.sync(if skip { Duration::ZERO } else { self.delay }, Duration::ZERO, None);
                }
                state.hover_trigger(*hovered, window, cx)
            },
        ));
        let wired: Vec<AnyElement> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(ix, (target, _))| {
                let enter = targets.clone();
                let measure = targets.clone();
                div()
                    .id(ElementId::NamedChild(self.id.clone().into(), format!("target-{ix}").into()))
                    .when_some(handles.get(ix), |d, handle| d.track_focus(handle))
                    .on_hover(move |hovered, window, _| {
                        if *hovered && enter.borrow().current != Some(ix) {
                            enter.borrow_mut().current = Some(ix);
                            window.refresh();
                        }
                    })
                    .child(target)
                    .on_prepaint(move |bounds, _, _| {
                        if let Some(slot) = measure.borrow_mut().bounds.get_mut(ix) {
                            *slot = Some(bounds);
                        }
                    })
                    .into_any_element()
            })
            .collect();
        row = match self.arrange {
            Some(arrange) => row.child(arrange(wired)),
            None => row.flex().gap(px(if self.toolbar { 12. } else { 8. })).children(wired),
        };
        if let (Some(opacity), Some(bounds)) =
            (opacity, bounds.or_else(|| targets.borrow().bounds.iter().flatten().next().copied()))
        {
            let placement = match self.side {
                Side::Top => base::Placement::Top,
                Side::Bottom => base::Placement::Bottom,
                Side::Left => base::Placement::Left,
                Side::Right => base::Placement::Right,
            };
            let tooltip = panel(part("panel"), last_label, None, opacity, window, cx);
            row = row.child(
                deferred(
                    base::Positioner::side(bounds)
                        .placement(placement)
                        .align(base::Align::Center)
                        .offset(px(OFFSET))
                        .margin(px(COLLISION_PADDING))
                        .child(tooltip),
                )
                .with_priority(base::POPUP_PRIORITY),
            );
        }
        self.layout.apply(row)
    }
}
