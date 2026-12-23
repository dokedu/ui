//! A toggle: a button that stays pressed until it's clicked again (bold, pin, mute). Icon-only toggles are
//! square and need a label for screen readers.
//!
//! ```ignore
//! Toggle::new("pinned", "Pinned")
//!     .pressed(self.pinned)
//!     .on_change(cx.listener(|this, pressed: &bool, _, cx| { this.pinned = *pressed; cx.notify() }))
//! Toggle::icon("star", Icon::Star, "Star").pressed(self.starred)
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle, halo};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, base, div, prelude::*, px,
};

use crate::components::control::focus_handle;
use crate::components::icon::{Icon, icon_svg};
use crate::theme::colors;
use crate::tokens::{Radius, Size};

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    label: Option<SharedString>,
    icon_only: Option<(Icon, SharedString)>,
    leading: Option<Icon>,
    pressed: bool,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler>,
    layout: LayoutStyle,
}

impl Toggle {
    /// A toggle with a text label.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::build(id.into(), Some(label.into()), None)
    }
    /// An icon-only, square toggle. The label is read to screen readers instead of being shown.
    pub fn icon(id: impl Into<ElementId>, icon: Icon, label: impl Into<SharedString>) -> Self {
        Self::build(id.into(), None, Some((icon, label.into())))
    }
    fn build(id: ElementId, label: Option<SharedString>, icon_only: Option<(Icon, SharedString)>) -> Self {
        Self {
            id,
            label,
            icon_only,
            leading: None,
            pressed: false,
            size: Size::Md,
            disabled: false,
            on_change: None,
            layout: LayoutStyle::default(),
        }
    }
    /// An icon before the label.
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }
    /// `Md` (32px) or `Sm` (28px).
    pub fn size(mut self, size: Size) -> Self {
        self.size = match size {
            Size::Lg => Size::Md,
            Size::Inline => Size::Sm,
            other => other,
        };
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Called with the next pressed state.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Layout for Toggle {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let focus = focus_handle(&self.id, window, cx);
        let show_ring = focus.is_focused(window) && window.last_input_was_keyboard();
        let group = SharedString::from(format!("toggle-{}", self.id));
        let radius = Radius::Lg.px();
        let height = self.size.height();
        let text = if self.pressed { c.fg_strong } else { c.fg_subtle };
        let hover_text = c.fg_strong;
        let (hover_fill, active_fill) = (if self.pressed { c.tint_strong } else { c.tint }, c.tint_strong);
        let interactive = !self.disabled;

        let mut toggle = base::Toggle::new(self.id.clone())
            .pressed(self.pressed)
            .disabled(self.disabled)
            .track_focus(&focus)
            .group(group.clone())
            .relative()
            .h(height)
            .gap(if self.size == Size::Sm { px(2.) } else { px(0.) })
            .rounded(radius)
            .body_text(crate::typography(cx))
            .line_height(px(20.))
            .whitespace_nowrap()
            .text_color(text)
            .when(self.pressed, |t| t.bg(c.tint_strong))
            .when(interactive, |t| {
                t.hover(move |s| s.bg(hover_fill).text_color(hover_text)).active(move |s| s.bg(active_fill))
            })
            .when(self.disabled, |t| t.opacity(0.4));
        toggle = match self.size {
            Size::Sm if self.icon_only.is_none() => toggle.px(px(6.)),
            _ if self.icon_only.is_none() => toggle.px(px(8.)),
            _ => toggle.w(height),
        };

        let icon = |icon: Icon| {
            let el = icon_svg(icon.path(), text);
            if interactive { el.group_hover(group.clone(), move |s| s.text_color(hover_text)) } else { el }
        };
        if let Some((glyph, label)) = self.icon_only {
            toggle = toggle.accessibility_label(label).child(icon(glyph));
        } else {
            if let Some(leading) = self.leading {
                toggle = toggle
                    .pl(px(4.))
                    .child(div().size(height - px(8.)).flex().items_center().justify_center().child(icon(leading)));
            }
            if let Some(label) = self.label {
                toggle = toggle.child(div().px(px(2.)).child(super::wrapped_text::label(label, false)));
            }
        }
        if let Some(handler) = self.on_change {
            toggle = toggle.on_change(move |next, _, window, cx| handler(&next, window, cx));
        }
        if show_ring {
            toggle = toggle.child(halo(radius, 2., 2., c.ring_strong));
        }
        self.layout.apply(toggle)
    }
}
