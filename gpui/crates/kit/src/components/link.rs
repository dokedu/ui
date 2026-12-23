//! A text link: accent colored, underlined on hover, for running text and "Learn more" style actions.
//! `quiet()` links are secondary text that brightens on hover, for lists of links like a table of
//! contents.
//!
//! ```ignore
//! Link::new("docs", "Read the docs").trailing(Icon::FileText).on_click(|_, _, cx| ...)
//! Link::new("toc-sizes", "Sizes").quiet().size(TextSize::Xs)
//! ```

use std::rc::Rc;

use foundation::{Layout, LayoutStyle, halo};
use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled, Window, base, div, prelude::*, px, rems,
};

use crate::components::icon::{Icon, icon_svg};

use crate::theme::colors;
use crate::tokens::{Fg, Radius, TextSize};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Link {
    id: ElementId,
    label: SharedString,
    size: TextSize,
    quiet: bool,
    plain: Option<Fg>,
    mono: bool,
    truncate: bool,
    unlinked: bool,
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
            plain: None,
            mono: false,
            truncate: false,
            unlinked: false,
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
    /// Underline on hover while keeping the supplied foreground.
    pub fn plain(mut self, fg: Fg) -> Self {
        self.plain = Some(fg);
        self
    }
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }
    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }
    /// Static text with the same slots, outside the focus order.
    pub fn unlinked(mut self) -> Self {
        self.unlinked = true;
        self
    }
    /// Open an external URL using the system browser.
    pub fn href(self, url: impl Into<SharedString>) -> Self {
        let url = url.into();
        self.on_click(move |_, _, cx| cx.open_url(&url))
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
        let (text, hover) = if let Some(fg) = self.plain {
            let text = super::layout::fg_color(&c, fg);
            (text, text)
        } else if self.quiet {
            (if self.current { c.fg_strong } else { c.fg_subtle }, c.fg_strong)
        } else {
            (c.accent.text, c.accent.text_strong)
        };
        let group = SharedString::from(format!("link-{}", self.id));
        let icon_size = rems(self.size.metrics(cx).0);
        let label = div()
            .min_w_0()
            .when(self.mono, |d| d.font_family(super::layout::MONO))
            .when(self.truncate, |d| d.truncate())
            .child(super::wrapped_text::label(self.label, self.truncate));
        if self.unlinked {
            let icon = |i: Icon| icon_svg(i.path(), text).size(icon_size);
            let row = self
                .size
                .apply(div(), cx)
                .flex()
                .items_center()
                .gap(px(4.))
                .text_color(text)
                .children(self.leading.map(icon))
                .child(label)
                .children(self.trailing.map(icon));
            return self.layout.apply(row).into_any_element();
        }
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
            .apply(base::Button::new(self.id.clone()), cx)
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
        let icon =
            |i: Icon| icon_svg(i.path(), text).size(icon_size).group_hover(group.clone(), move |s| s.text_color(hover));
        if let Some(i) = self.leading {
            link = link.child(icon(i));
        }
        // The label can wrap when the link is given a width (a table of contents entry)
        link = link.child(label);
        if let Some(i) = self.trailing {
            link = link.child(icon(i));
        }
        if show_ring {
            link = link.child(halo(Radius::Sm.px(), 1., 2., c.accent.ring));
        }
        self.layout.apply(link).into_any_element()
    }
}
