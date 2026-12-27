//! Settings pages, section headings and cards. Responsive rows use the card's measured width.
use super::{Stack, Surface, Text};
use crate::{Fg, Material, Radius, Space, TextSize, Tone, Weight, theme::colors};
use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    base::ElementExt as _, div, px,
};

macro_rules! container {
    ($name:ident) => {
        impl Layout for $name {
            fn layout_style(&mut self) -> &mut LayoutStyle {
                &mut self.layout
            }
        }
        impl ParentElement for $name {
            fn extend(&mut self, items: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(items)
            }
        }
    };
}
fn heading(title: SharedString, description: Option<SharedString>, size: TextSize) -> Stack {
    Stack::column()
        .min_w_0()
        .gap(Space::S1)
        .px(Space::S4)
        .child(Text::new(title).weight(Weight::Medium).size(size).color(Fg::Strong))
        .children(description.map(|d| Text::new(d).size(TextSize::Standard).pretty().color(Fg::Subtle)))
}
#[derive(IntoElement, Default)]
pub struct Settings {
    header: Option<Stack>,
    readable: bool,
    children: Vec<AnyElement>,
    layout: LayoutStyle,
}
container!(Settings);
impl Settings {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn header(mut self, title: impl Into<SharedString>, description: impl Into<SharedString>) -> Self {
        self.header = Some(heading(title.into(), Some(description.into()), TextSize::Lg));
        self
    }
    pub fn readable(mut self) -> Self {
        self.readable = true;
        self
    }
}
impl RenderOnce for Settings {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut content = Stack::column().w_full().gap(Space::S4);
        if self.readable {
            content = content.max_w(px(672.));
        }
        if let Some(header) = self.header {
            content = content.child(header.mb(Space::S4));
        }
        self.layout.apply(div().flex().justify_center().w_full().child(content.children(self.children)))
    }
}
#[derive(IntoElement)]
pub struct SettingsSection {
    title: SharedString,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
    layout: LayoutStyle,
}
container!(SettingsSection);
impl SettingsSection {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), description: None, children: vec![], layout: LayoutStyle::default() }
    }
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }
}
impl RenderOnce for SettingsSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.layout.apply(
            div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(heading(self.title, self.description, TextSize::Base))
                .children(self.children),
        )
    }
}

#[derive(IntoElement, Default)]
pub struct SettingsGroup {
    header: Option<SettingsRow>,
    full: bool,
    children: Vec<AnyElement>,
    layout: LayoutStyle,
}
container!(SettingsGroup);
impl SettingsGroup {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn full_separator(mut self) -> Self {
        self.full = true;
        self
    }
    pub fn header(mut self, mut row: SettingsRow) -> Self {
        row.header = true;
        self.header = Some(row);
        self
    }
}
impl RenderOnce for SettingsGroup {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = crate::theme::colors_at(w, cx, 2);
        let has_header = self.header.is_some();
        let mut card = Surface::material(Material::Small).radius(Radius::Xl).w_full().children(self.header);

        for (i, item) in self.children.into_iter().enumerate() {
            let mut row = div().relative().flex().flex_col().child(item);
            if i != 0 || has_header {
                let inset = px(if self.full || i == 0 { 0. } else { 16. });
                row = row.child(div().absolute().top_0().left(inset).right(inset).h(px(1.)).bg(c.border_subtle));
            }
            card = card.child(row);
        }
        self.layout.apply(div().flex().w_full().min_w_0().child(card))
    }
}
type Control = Box<dyn FnOnce(bool, SharedString) -> AnyElement>;

/// Use `control` for a single field (the row provides its label and invalid state).
/// Other children are placed in the same trailing area, e.g. an avatar and upload button.
#[derive(IntoElement)]
pub struct SettingsRow {
    control: Option<Control>,
    title: SharedString,
    description: Option<SharedString>,
    error: Option<SharedString>,
    leading: Option<AnyElement>,
    responsive: Option<ElementId>,
    navigation: Option<crate::Interaction>,
    danger: bool,
    header: bool,
    children: Vec<AnyElement>,
    layout: LayoutStyle,
}
container!(SettingsRow);
impl SettingsRow {
    /// Only for rows that perform an action as a whole. Fields and switches
    /// provide their own interaction feedback.
    pub fn navigation(mut self, state: crate::Interaction) -> Self {
        self.navigation = Some(state);
        self
    }
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            error: None,
            control: None,
            leading: None,
            responsive: None,
            navigation: None,
            danger: false,
            header: false,
            children: vec![],
            layout: LayoutStyle::default(),
        }
    }
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }
    pub fn error(mut self, d: impl Into<SharedString>) -> Self {
        self.error = Some(d.into());
        self
    }
    pub fn leading(mut self, el: impl IntoElement) -> Self {
        self.leading = Some(el.into_any_element());
        self
    }
    pub fn control(mut self, field: impl super::FieldControl + 'static) -> Self {
        self.control =
            Some(Box::new(move |invalid, title| field.invalid(invalid).field_label(title).into_any_element()));
        self
    }
    /// At widths below 384px the control occupies a second line. Use a unique id per row.
    pub fn responsive(mut self, id: impl Into<ElementId>) -> Self {
        self.responsive = Some(id.into());
        self
    }
}
impl RenderOnce for SettingsRow {
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(control) = self.control.take() {
            self.children.push(control(self.error.is_some(), self.title.clone()));
        }
        let mut root = div().flex().min_w_0().gap(px(12.)).px(px(16.)).py(px(12.));
        if let Some(state) = self.navigation {
            let c = colors(w, cx);
            let fill = match state {
                crate::Interaction::Hover => Some(c.surface_hover),
                crate::Interaction::Pressed | crate::Interaction::Focus => Some(c.surface_pressed),
                _ => None,
            };
            // Keep the full hit target. Inset the fill from the card edge and
            // separators, with concentric corners inside the 12px card.
            if let Some(fill) = fill {
                root = root.relative().child(div().absolute().inset(px(4.)).rounded(Radius::Lg.px()).bg(fill));
            }
        }
        let mut controls = div().flex().flex_none().items_center().justify_end().gap(px(8.));
        let mut narrow = false;
        if let Some(id) = self.responsive {
            let state = w.use_keyed_state(ElementId::NamedChild(id.into(), "narrow".into()), cx, |_, _| false);
            narrow = *state.read(cx);
            root = root.on_prepaint(move |bounds, _, cx| {
                let next = bounds.size.width < px(384.);
                if *state.read(cx) != next {
                    state.update(cx, |v, cx| {
                        *v = next;
                        cx.notify()
                    });
                }
            });
            controls = if narrow { controls.w_full() } else { controls.w(px(256.)) };
        }
        root = if narrow { root.flex_col() } else { root.items_center() };
        let label = Stack::column()
            .flex_1()
            .min_w_0()
            .gap(Space::S0_5)
            .child(
                Text::new(self.title)
                    .size(TextSize::Standard)
                    .weight(if self.header { Weight::Medium } else { Weight::Regular })
                    .color(if self.danger { Fg::Tone(Tone::Danger) } else { Fg::Strong }),
            )
            .children(self.description.map(|d| Text::new(d).size(TextSize::Standard).pretty().color(Fg::Subtle)))
            .children(self.error.map(|e| Text::new(e).pretty().color(Fg::Tone(Tone::Danger))));
        let mut left = div().flex().min_w_0().items_center().gap(px(12.));
        if !narrow {
            left = left.flex_1();
        }
        if let Some(icon) = self.leading {
            left = left.child(div().flex().size(px(40.)).flex_none().items_center().justify_center().child(icon));
        }
        root = root.child(left.child(label));
        if !self.children.is_empty() {
            root = root.child(controls.children(self.children));
        }
        self.layout.apply(root)
    }
}
