//! A hover surface for custom rows and tiles that aren't a `Button`: a tint appears on hover and keyboard
//! focus, pressing insets it by 1px, and `active` keeps it showing (the selected row). The hover element is
//! the clickable, focusable element; lay out its content with a `Stack` inside.
//!
//! ```ignore
//! Hover::new("team-design")
//!     .full_width()
//!     .active(self.team == "design")
//!     .on_click(cx.listener(|this, _, _, cx| { this.team = "design"; cx.notify() }))
//!     .child(Stack::row().px(Space::S2_5).py(Space::S1_5).child(Text::new("Design").flex_1()))
//! ```

use std::rc::Rc;

use foundation::{Layout, LayoutStyle, halo};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, base, div, prelude::*, px,
};
use smallvec::SmallVec;

use crate::theme::colors;
use crate::tokens::{Radius, Tone};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Hover {
    id: ElementId,
    active: bool,
    hoverable: bool,
    pressable: bool,
    full_width: bool,
    tone: Tone,
    primary: bool,
    radius: Radius,
    on_click: Option<ClickHandler>,
    children: SmallVec<[AnyElement; 2]>,
    layout: LayoutStyle,
}

impl Hover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            active: false,
            hoverable: true,
            pressable: true,
            full_width: false,
            tone: Tone::Neutral,
            primary: false,
            radius: Radius::Lg,
            on_click: None,
            children: SmallVec::new(),
            layout: LayoutStyle::default(),
        }
    }
    /// Shows the surface without hover, like the current item.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
    /// Shows the surface on hover. On by default.
    pub fn hoverable(mut self, hoverable: bool) -> Self {
        self.hoverable = hoverable;
        self
    }
    /// Insets the surface by 1px while pressed. On by default.
    pub fn pressable(mut self, pressable: bool) -> Self {
        self.pressable = pressable;
        self
    }
    /// Fills the width instead of fitting the content.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }
    /// The surface color: a neutral tint, or a tone's subtle fill.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Put the hover target on a primary surface with inverse foreground and tint.
    pub fn on_primary(mut self) -> Self {
        self.primary = true;
        self
    }
    /// A compact text target that inherits the foreground of its surface.
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.children.push(
            div().px(px(12.)).py(px(6.)).child(super::wrapped_text::label(text.into(), false)).into_any_element(),
        );
        self
    }
    pub fn radius(mut self, radius: Radius) -> Self {
        self.radius = radius;
        self
    }
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Layout for Hover {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for Hover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Hover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let fill = match self.tone {
            _ if self.primary => c.on_primary.opacity(c.tint.a),
            Tone::Neutral => c.tint,
            tone => c.tone(tone).subtle,
        };
        let radius = self.radius.px();
        let group = SharedString::from(format!("hover-{}", self.id));
        let focus = window
            .use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "focus".into()), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let show_ring = focus.is_focused(window) && window.last_input_was_keyboard();
        let visible = self.active || show_ring;

        let mut surface = div()
            .id(ElementId::NamedChild(self.id.clone().into(), "surface".into()))
            .absolute()
            .inset_0()
            .rounded(radius)
            .bg(fill)
            .when(!visible, |s| s.opacity(0.));
        if self.hoverable {
            surface = surface.group_hover(group.clone(), |s| s.opacity(1.));
        }
        if self.pressable && !cx.reduce_motion() {
            surface = surface.group_active(group.clone(), |s| s.top(px(1.)).left(px(1.)).right(px(1.)).bottom(px(1.)));
        }

        let mut root = base::Button::new(self.id.clone())
            .track_focus(&focus)
            .selected(self.active)
            .text_color(if self.primary { c.on_primary } else { c.tone(self.tone).text })
            .group(group)
            .relative()
            .flex()
            .items_center()
            .rounded(radius)
            .when(self.full_width, |d| d.w_full())
            .child(surface)
            .child(div().relative().flex().items_center().w_full().min_w_0().children(self.children));
        if let Some(handler) = self.on_click {
            root = root.on_click(move |e, w, cx| handler(e, w, cx));
        }
        if show_ring {
            root = root.child(halo(radius, 2., 2., c.ring_strong));
        }
        if self.primary {
            self.layout
                .apply(div().flex().bg(c.primary).rounded(Radius::Lg.px()).p(px(4.)).child(root))
                .into_any_element()
        } else {
            self.layout.apply(root).into_any_element()
        }
    }
}
