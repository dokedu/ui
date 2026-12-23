//! The app's main navigation column: a header, groups of links that scroll between header and footer, and
//! a footer. The sidebar knows which link is current (`selected`) and reports clicks (`on_select`) with the
//! link's key. 256px wide by default; set another width through `Layout`.
//!
//! ```ignore
//! Sidebar::new("main")
//!     .bordered()
//!     .header(Button::new("workspace", "Workspace").variant(Variant::Ghost).spread())
//!     .group(SidebarGroup::new("pages")
//!         .link(SidebarLink::new("home", "Home").leading(Icon::Inbox).count(12))
//!         .link(SidebarLink::new("members", "Members").leading(Icon::Users).indicator()))
//!     .group(SidebarGroup::new("teams").label("Teams").collapsible()
//!         .link(SidebarLink::new("design", "Design").leading(Icon::Users)))
//!     .footer_link(SidebarLink::new("settings", "Settings").leading(Icon::Settings))
//!     .selected(self.page.clone())
//!     .on_select(cx.listener(|this, key: &SharedString, _, cx| { this.page = key.clone(); cx.notify() }))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle, halo};
use gpui_kit::{
    AnyElement, App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled, Window, base, div, prelude::*, px,
};

use crate::components::icon::{Chevron, ChevronDirection, Icon, icon_svg};
use crate::theme::{Colors, colors};
use crate::tokens::Radius;

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A navigation row in a `Sidebar`.
pub struct SidebarLink {
    key: SharedString,
    label: SharedString,
    leading: Option<Icon>,
    decoration: Option<AnyElement>,
    trailing: Option<Icon>,
    count: Option<usize>,
    indicator: bool,
    active: bool,
}

impl SidebarLink {
    /// `key` identifies the link: it's the element id, what `Sidebar::selected` matches and what
    /// `on_select` reports.
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            leading: None,
            decoration: None,
            trailing: None,
            count: None,
            indicator: false,
            active: false,
        }
    }
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    pub fn decoration(mut self, element: impl IntoElement) -> Self {
        self.decoration = Some(element.into_any_element());
        self
    }
    /// A quiet icon at the end, instead of a count.
    pub fn trailing(mut self, icon: Icon) -> Self {
        self.trailing = Some(icon);
        self
    }
    /// A number at the end, like unread items. Hidden at 0.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }
    /// A dot on the icon, for something new.
    pub fn indicator(mut self) -> Self {
        self.indicator = true;
        self
    }
    /// Shows the link as current even when it isn't the sidebar's `selected` key.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

/// A set of links under an optional label. `collapsible` turns the label into a toggle; it starts open.
pub struct SidebarGroup {
    id: SharedString,
    label: Option<SharedString>,
    collapsible: bool,
    default_open: bool,
    links: Vec<SidebarLink>,
}

impl SidebarGroup {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: None, collapsible: false, default_open: true, links: Vec::new() }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn collapsible(mut self) -> Self {
        self.collapsible = true;
        self
    }
    /// Starts a collapsible group closed.
    pub fn closed(mut self) -> Self {
        self.default_open = false;
        self
    }
    pub fn link(mut self, link: SidebarLink) -> Self {
        self.links.push(link);
        self
    }
    pub fn links(mut self, links: impl IntoIterator<Item = SidebarLink>) -> Self {
        self.links.extend(links);
        self
    }
}

#[derive(IntoElement)]
pub struct Sidebar {
    id: ElementId,
    pub(super) reserve_toggle: bool,
    pub(super) inset: bool,
    standalone: bool,
    bordered: bool,
    radius: Radius,
    pub(super) selected: Option<SharedString>,
    on_select: Option<SelectHandler>,
    header: Vec<AnyElement>,
    groups: Vec<SidebarGroup>,
    footer: Vec<AnyElement>,
    footer_links: Vec<SidebarLink>,
    layout: LayoutStyle,
}

impl Sidebar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            reserve_toggle: false,
            inset: true,
            standalone: false,
            bordered: false,
            radius: Radius::None,
            selected: None,
            on_select: None,
            header: Vec::new(),
            groups: Vec::new(),
            footer: Vec::new(),
            footer_links: Vec::new(),
            layout: LayoutStyle::default(),
        }
    }
    /// A compact workspace trigger with a searchable menu. Supply options and callbacks on the combobox.
    pub fn workspace(
        id: impl Into<ElementId>,
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> super::Combobox {
        let id = id.into();
        let label = label.into();
        super::Combobox::new(id.clone()).value(Some(value)).search_placeholder("Search workspaces…").trigger(
            super::Button::new(ElementId::NamedChild(id.into(), "trigger".into()), label.clone())
                .leading(super::Avatar::new(label).square().size(crate::Size::Sm))
                .trailing(ChevronDirection::UpDown)
                .variant(super::Variant::Ghost)
                .narrow()
                .min_w_0(),
        )
    }
    /// Renders the groups at their natural height on the enclosing surface.
    pub fn standalone_group(mut self) -> Self {
        self.inset = false;
        self.standalone = true;
        self
    }
    /// A 1px line on the right, against the page next to it.
    pub fn bordered(mut self) -> Self {
        self.bordered = true;
        self
    }
    /// Rounds the corners, for a sidebar inside a framed preview: it follows the frame's corners instead of
    /// covering them. Square by default, against the window edge.
    pub fn radius(mut self, radius: Radius) -> Self {
        self.radius = radius;
        self
    }
    /// The key of the current link.
    pub fn selected(mut self, key: impl Into<SharedString>) -> Self {
        self.selected = Some(key.into());
        self
    }
    pub fn on_select(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
    /// Content above the links, like a workspace switcher. Call again to add more.
    pub fn header(mut self, element: impl IntoElement) -> Self {
        self.header.push(element.into_any_element());
        self
    }
    pub fn group(mut self, group: SidebarGroup) -> Self {
        self.groups.push(group);
        self
    }
    /// Content below the links. Call again to add more.
    pub fn footer(mut self, element: impl IntoElement) -> Self {
        self.footer.push(element.into_any_element());
        self
    }
    /// A link pinned below the scrolling groups, like Settings.
    pub fn footer_link(mut self, link: SidebarLink) -> Self {
        self.footer_links.push(link);
        self
    }
}

impl Layout for Sidebar {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

fn link_row(
    link: SidebarLink,
    selected: &Option<SharedString>,
    on_select: &Option<SelectHandler>,
    c: &Colors,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let active = link.active || selected.as_ref() == Some(&link.key);
    let group = SharedString::from(format!("sidebar-link-{}", link.key));
    let focus = window
        .use_keyed_state(SharedString::from(format!("sidebar-link-focus-{}", link.key)), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let show_ring = focus.is_focused(window) && window.last_input_was_keyboard();
    let text = if active || show_ring { c.fg_strong } else { c.fg_subtle };
    let hover_text = c.fg_strong;
    let (tint, tint_subtle, tint_strong) = (c.tint, c.tint_subtle, c.tint_strong);
    let radius = Radius::Lg.px();

    // Hover grows a tint in from 4px inside the edges; the current link keeps a stronger one
    let surface = div()
        .id(SharedString::from(format!("sidebar-link-surface-{}", link.key)))
        .absolute()
        .rounded(radius)
        .when(active, |s| s.inset_0().bg(tint_strong))
        .when(!active, |s| {
            s.top(px(4.))
                .left(px(4.))
                .right(px(4.))
                .bottom(px(4.))
                .bg(tint_subtle)
                .opacity(0.)
                .group_hover(group.clone(), move |s| s.top_0().left_0().right_0().bottom_0().bg(tint).opacity(1.))
                .group_active(group.clone(), move |s| s.bg(tint_strong))
        });

    let key = link.key.clone();
    let handler = on_select.clone();
    let mut row = base::Button::new(ElementId::Name(link.key.clone()))
        .track_focus(&focus)
        .selected(active)
        .group(group.clone())
        .relative()
        .flex()
        .items_center()
        .h(px(32.))
        .w_full()
        .min_w_0()
        .p(px(4.))
        .gap(px(4.))
        .rounded(radius)
        .body_text(crate::typography(cx))
        .line_height(px(20.))
        .whitespace_nowrap()
        .text_color(text)
        .hover(move |s| s.text_color(hover_text))
        .on_click(move |_, w, cx| {
            if let Some(h) = &handler {
                h(&key, w, cx)
            }
        })
        .child(surface);

    let icon_color = |el: gpui_kit::Svg| el.group_hover(group.clone(), move |s| s.text_color(hover_text));
    if let Some(icon) = link.leading {
        let mut slot = div()
            .relative()
            .size(px(24.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(icon_color(icon_svg(icon.path(), text)));
        if link.indicator {
            slot = slot.child(
                div().absolute().top(px(2.)).right(px(2.)).size(px(6.)).rounded_full().bg(c.accent.solid).child(halo(
                    px(3.),
                    0.,
                    1.,
                    c.layer[0],
                )),
            );
        }
        row = row.child(slot);
    }
    row = row.child(
        div().relative().flex_1().min_w_0().px(px(4.)).truncate().child(super::wrapped_text::label(link.label, true)),
    );
    if let Some(el) = link.decoration {
        row = row.child(div().relative().flex_none().px(px(4.)).child(el));
    } else if let Some(icon) = link.trailing {
        row = row.child(
            div().relative().flex().flex_none().items_center().px(px(4.)).child(icon_svg(icon.path(), c.fg_weak)),
        );
    } else if let Some(count) = link.count.filter(|n| *n > 0) {
        row = row.child(
            div()
                .relative()
                .flex_none()
                .px(px(6.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(c.fg_subtle)
                .child(count.to_string()),
        );
    }
    if show_ring {
        row = row.child(halo(radius, 0., 2., c.ring_strong));
    }
    row.into_any_element()
}

fn label_row(label: SharedString, c: &Colors, cx: &App) -> gpui_kit::Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .h(px(30.))
        .px(px(10.))
        .body_text(crate::typography(cx))
        .text_color(c.fg_subtle)
        .child(super::wrapped_text::label(label, true))
}

impl RenderOnce for Sidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let mut nav = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .when(!self.standalone, |d| d.h_full())
            .w(px(256.))
            .flex_none()
            .rounded(self.radius.px())
            .when(!self.standalone, |d| d.bg(c.layer[0]))
            .text_color(c.fg_strong);
        if self.bordered {
            nav = nav.border_r_1().border_color(c.border_subtle);
        }
        if !self.header.is_empty() {
            nav = nav.child(
                div()
                    .flex()
                    .items_center()
                    .flex_none()
                    .h(px(48.))
                    .mt(px(if self.inset { 6. } else { 0. }))
                    .gap(px(4.))
                    .pl(px(8.))
                    .pr(px(if self.reserve_toggle { 44. } else { 8. }))
                    .children(self.header),
            );
        }

        let mut content = div().flex().flex_none().flex_col();
        for group in self.groups {
            let mut g = div().flex_none().flex().flex_col().min_w_0().gap(px(1.)).p(px(8.));
            let open = if group.collapsible {
                let state = window.use_keyed_state(
                    SharedString::from(format!("sidebar-group-open-{}", group.id)),
                    cx,
                    |_, _| group.default_open,
                );
                let open = *state.read(cx);
                let label = group.label.clone().unwrap_or_default();
                let hover_text: Hsla = c.fg_strong;
                let focus = window
                    .use_keyed_state(SharedString::from(format!("sidebar-group-focus-{}", group.id)), cx, |_, cx| {
                        cx.focus_handle()
                    })
                    .read(cx)
                    .clone();
                let show_ring = focus.is_focused(window) && window.last_input_was_keyboard();
                g = g.child(
                    base::Button::new(ElementId::Name(SharedString::from(format!("{}-toggle", group.id))))
                        .track_focus(&focus)
                        .relative()
                        .flex()
                        .items_center()
                        .justify_start()
                        .gap(px(4.))
                        .h(px(30.))
                        .w_full()
                        .px(px(10.))
                        .rounded(Radius::Lg.px())
                        .body_text(crate::typography(cx))
                        .text_color(c.fg_subtle)
                        .hover(move |s| s.text_color(hover_text))
                        .on_click(move |_, _, cx| {
                            state.update(cx, |open, cx| {
                                *open = !*open;
                                cx.notify();
                            })
                        })
                        .child(div().min_w_0().truncate().child(super::wrapped_text::label(label, true)))
                        .child(Chevron::new(if open { ChevronDirection::Down } else { ChevronDirection::Right }))
                        .when(show_ring, |b| b.child(halo(Radius::Lg.px(), 0., 2., c.ring_strong))),
                );
                open
            } else {
                if let Some(label) = group.label.clone() {
                    g = g.child(label_row(label, &c, cx));
                }
                true
            };
            if open {
                for link in group.links {
                    g = g.child(link_row(link, &self.selected, &self.on_select, &c, window, cx));
                }
            }
            content = content.child(g);
        }
        nav = if self.standalone {
            nav.child(content)
        } else {
            let id = ElementId::NamedChild(self.id.into(), "content".into());
            nav.child(super::ScrollArea::new(id).flex_1().child(content))
        };

        if !self.footer.is_empty() || !self.footer_links.is_empty() {
            let mut footer = div().flex().flex_col().flex_none().gap(px(1.)).p(px(8.)).children(self.footer);
            for link in self.footer_links {
                footer = footer.child(link_row(link, &self.selected, &self.on_select, &c, window, cx));
            }
            nav = nav.child(footer);
        }
        base::TestSupportExt::test_support(self.layout.apply(nav))
    }
}
