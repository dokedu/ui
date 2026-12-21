//! A text link: accent colored, underlined on hover, for running text and "Learn more" style actions.
//! `quiet()` links are secondary text that brightens on hover, for lists of links like a table of
//! contents.
//!
//! ```ignore
//! Link::new("docs", "Read the docs").trailing(Icon::FileText).on_click(|_, _, cx| ...)
//! Link::new("toc-sizes", "Sizes").quiet().size(TextSize::Xs)
//! ```

use std::rc::Rc;

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled, Window, base, div, px,
};
use strata::{Layout, LayoutStyle, halo};

use crate::components::icon::{Icon, icon_svg};
use crate::components::wrapped_text::WrappedText;
use crate::theme::colors;
use crate::tokens::{Radius, TextSize};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Link {
    id: ElementId,
    label: SharedString,
    size: TextSize,
    quiet: bool,
    current: bool,
    leading: Option<Icon>,
    trailing: Option<Icon>,
    on_click: Option<ClickHandler>,
    layout: LayoutStyle,
}

impl Link {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            size: TextSize::Sm,
            quiet: false,
            current: false,
            leading: None,
            trailing: None,
            on_click: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn size(mut self, size: TextSize) -> Self {
        self.size = size;
        self
    }
    /// Secondary text that brightens on hover, without an underline.
    pub fn quiet(mut self) -> Self {
        self.quiet = true;
        self
    }
    /// Marks the link as the current location (for quiet links in a list).
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    pub fn trailing(mut self, icon: Icon) -> Self {
        self.trailing = Some(icon);
        self
    }
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Layout for Link {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Link {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let (text, hover) = if self.quiet {
            (if self.current { c.fg_strong } else { c.fg_subtle }, c.fg_strong)
        } else {
            (c.accent.text, c.accent.text_strong)
        };
        let group = SharedString::from(format!("link-{}", self.id));
        let focus = window
            .use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "focus".into()), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let show_ring = focus.is_focused(window) && window.last_input_was_keyboard();
        let quiet = self.quiet;
        let mut link = self
            .size
            .apply(base::Button::new(self.id.clone()))
            .track_focus(&focus)
            .group(group.clone())
            .relative()
            .flex()
            .items_center()
            .gap(px(4.))
            .rounded(Radius::Sm.px())
            .text_color(text)
            .hover(move |s| {
                let s = s.text_color(hover);
                if quiet { s } else { s.underline() }
            });
        if let Some(handler) = self.on_click {
            link = link.on_click(move |e, w, cx| handler(e, w, cx));
        }
        let icon = |i: Icon| icon_svg(i.path(), text).group_hover(group.clone(), move |s| s.text_color(hover));
        if let Some(i) = self.leading {
            link = link.child(icon(i));
        }
        // The label can wrap when the link is given a width (a table of contents entry)
        link = link.child(div().min_w_0().child(WrappedText::new(self.label)));
        if let Some(i) = self.trailing {
            link = link.child(icon(i));
        }
        if show_ring {
            link = link.child(halo(Radius::Sm.px(), 1., 2., c.accent.ring));
        }
        self.layout.apply(link)
    }
}
