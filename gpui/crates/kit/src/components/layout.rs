//! Layout primitives: the building blocks apps compose screens from instead of styling `div`s.

use foundation::{Layout, LayoutStyle, Space};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::{
    AnyElement, App, ElementId, Font, FontFeatures, FontStyle, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, StyledText, TextRun, Window, div, prelude::*,
};
use smallvec::SmallVec;

use super::wrapped_text::WrappedText;
use crate::theme::colors;
use crate::tokens::{Fg, Layer, Leading, Material, Radius, Shadow, TextSize, Weight};

/// Cross-axis alignment of a stack's children.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
    #[default]
    Stretch,
    Baseline,
}

/// Main-axis distribution of a stack's children.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    Between,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Axis {
    Row,
    #[default]
    Column,
}

#[derive(Default)]
struct Flow {
    axis: Axis,
    gap: Option<Space>,
    padding: [Option<Space>; 4],
    align: Option<Align>,
    justify: Justify,
    wrap: bool,
    clip: bool,
    scroll: bool,
    scroll_handle: Option<gpui_kit::ScrollHandle>,
}

impl Flow {
    fn apply<E: Styled>(&self, element: E) -> E {
        let mut e = element.flex();
        e = match self.axis {
            Axis::Row => e.flex_row(),
            Axis::Column => e.flex_col(),
        };
        if let Some(gap) = self.gap {
            e = e.gap(gap.px());
        }
        let [top, right, bottom, left] = self.padding;
        if let Some(s) = top {
            e = e.pt(s.px());
        }
        if let Some(s) = right {
            e = e.pr(s.px());
        }
        if let Some(s) = bottom {
            e = e.pb(s.px());
        }
        if let Some(s) = left {
            e = e.pl(s.px());
        }
        // Rows center their children by default, columns stretch them, like most UI rows and forms
        let align = self.align.unwrap_or(match self.axis {
            Axis::Row => Align::Center,
            Axis::Column => Align::Stretch,
        });
        e = match align {
            Align::Start => e.items_start(),
            Align::Center => e.items_center(),
            Align::End => e.items_end(),
            Align::Stretch => e,
            Align::Baseline => e.items_baseline(),
        };
        e = match self.justify {
            Justify::Start => e.justify_start(),
            Justify::Center => e.justify_center(),
            Justify::End => e.justify_end(),
            Justify::Between => e.justify_between(),
        };
        if self.clip {
            e = e.overflow_hidden();
        }
        if self.wrap {
            e = e.flex_wrap();
        }
        e
    }
}

macro_rules! flow_methods {
    () => {
        /// Space between children.
        pub fn gap(mut self, gap: Space) -> Self {
            self.flow.gap = Some(gap);
            self
        }
        /// Inner spacing on all sides.
        pub fn p(mut self, space: Space) -> Self {
            self.flow.padding = [Some(space); 4];
            self
        }
        pub fn px(mut self, space: Space) -> Self {
            self.flow.padding[1] = Some(space);
            self.flow.padding[3] = Some(space);
            self
        }
        pub fn py(mut self, space: Space) -> Self {
            self.flow.padding[0] = Some(space);
            self.flow.padding[2] = Some(space);
            self
        }
        pub fn pt(mut self, space: Space) -> Self {
            self.flow.padding[0] = Some(space);
            self
        }
        pub fn pb(mut self, space: Space) -> Self {
            self.flow.padding[2] = Some(space);
            self
        }
        pub fn pl(mut self, space: Space) -> Self {
            self.flow.padding[3] = Some(space);
            self
        }
        pub fn pr(mut self, space: Space) -> Self {
            self.flow.padding[1] = Some(space);
            self
        }
        pub fn align(mut self, align: Align) -> Self {
            self.flow.align = Some(align);
            self
        }
        pub fn justify(mut self, justify: Justify) -> Self {
            self.flow.justify = justify;
            self
        }
        pub fn clip(mut self) -> Self {
            self.flow.clip = true;
            self
        }

        pub fn wrap(mut self) -> Self {
            self.flow.wrap = true;
            self
        }
        /// Scrolls vertically when the content is taller than the stack. Needs an id.
        pub fn scroll(mut self, id: impl Into<ElementId>) -> Self {
            self.flow.scroll = true;
            self.id = Some(id.into());
            self
        }
        /// Lets a `ScrollHandle` read and set the scroll position, and scroll to a child by index.
        pub fn track_scroll(mut self, handle: &gpui_kit::ScrollHandle) -> Self {
            self.flow.scroll_handle = Some(handle.clone());
            self
        }
    };
}

/// Lays children out in a row or column, with spacing from the scale.
///
/// ```ignore
/// Stack::row().gap(Space::S2).child(Button::new("save", "Save")).child(Button::new("cancel", "Cancel"))
/// ```
#[derive(IntoElement)]
pub struct Stack {
    id: Option<ElementId>,
    on_hover: Option<HoverHandler>,
    flow: Flow,
    layout: LayoutStyle,
    children: SmallVec<[AnyElement; 4]>,
}

impl Stack {
    pub fn row() -> Self {
        Self {
            id: None,
            on_hover: None,
            flow: Flow { axis: Axis::Row, ..Flow::default() },
            layout: LayoutStyle::default(),
            children: SmallVec::new(),
        }
    }
    pub fn column() -> Self {
        Self {
            id: None,
            on_hover: None,
            flow: Flow::default(),
            layout: LayoutStyle::default(),
            children: SmallVec::new(),
        }
    }
    /// An id for tests and the layout dump.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
    /// Calls `handler` when the pointer enters (`true`) or leaves (`false`), for a row that plays a preview
    /// while hovered. Needs an id.
    pub fn on_hover(
        mut self,
        id: impl Into<ElementId>,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.id = Some(id.into());
        self.on_hover = Some(Box::new(handler));
        self
    }
    flow_methods!();
}

impl Layout for Stack {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for Stack {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

type HoverHandler = Box<dyn Fn(&bool, &mut Window, &mut App)>;

impl RenderOnce for Stack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let base = self.layout.apply(self.flow.apply(div())).children(self.children);
        match self.id {
            Some(id) => {
                let el = base.id(id).test_support();
                let el = match self.on_hover {
                    Some(handler) => el.on_hover(handler),
                    None => el,
                };
                if self.flow.scroll {
                    let el = el.overflow_y_scroll();
                    match &self.flow.scroll_handle {
                        Some(handle) => el.track_scroll(handle).into_any_element(),
                        None => el.into_any_element(),
                    }
                } else {
                    el.into_any_element()
                }
            }
            None => base.into_any_element(),
        }
    }
}

/// A filled surface: a page layer or a raised material, with a radius and inner spacing.
///
/// ```ignore
/// Surface::material(Material::Large).radius(Radius::Xl).p(Space::S4).gap(Space::S3).child(...)
/// ```
#[derive(IntoElement)]
pub struct Surface {
    id: Option<ElementId>,
    fill: SurfaceFill,
    elevation: Option<Shadow>,
    radius: Radius,
    outlined: bool,
    dashed: bool,
    flow: Flow,
    layout: LayoutStyle,
    children: SmallVec<[AnyElement; 4]>,
}

#[derive(Clone, Copy)]
enum SurfaceFill {
    Tone(crate::tokens::Tone),
    Layer(Layer),
    Material(Material),
    Tint,
    TintStrong,
    Clear,
}

impl Surface {
    pub fn tone(tone: crate::tokens::Tone) -> Self {
        Self::new(SurfaceFill::Tone(tone), Radius::Lg)
    }
    pub fn layer(layer: Layer) -> Self {
        Self::new(SurfaceFill::Layer(layer), Radius::None)
    }
    pub fn material(material: Material) -> Self {
        Self::new(SurfaceFill::Material(material), Radius::Lg)
    }
    /// The neutral tint overlay (`bg-tint`), for quiet chips and highlighted areas on any layer.
    pub fn tint() -> Self {
        Self::new(SurfaceFill::Tint, Radius::Md)
    }
    /// Higher contrast tint for pressed or selected items.
    pub fn tint_strong() -> Self {
        Self::new(SurfaceFill::TintStrong, Radius::Md)
    }
    /// No fill: the layer behind shows through, and a hover tint behind it stays visible. Pair with
    /// `outlined` for a bordered tile.
    pub fn clear() -> Self {
        Self::new(SurfaceFill::Clear, Radius::None)
    }
    fn new(fill: SurfaceFill, radius: Radius) -> Self {
        Self {
            id: None,
            fill,
            elevation: None,
            radius,
            outlined: false,
            dashed: false,
            flow: Flow::default(),
            layout: LayoutStyle::default(),
            children: SmallVec::new(),
        }
    }
    pub fn radius(mut self, radius: Radius) -> Self {
        self.radius = radius;
        self
    }
    /// A 1px subtle border inside the edge, for flat panels on a layer. Like a CSS border, it takes up
    /// space: content sits 1px further in.
    pub fn outlined(mut self) -> Self {
        self.outlined = true;
        self
    }
    /// A raw step of the shadow scale under a layer surface. Raised surfaces take a `Material`, which brings
    /// its own; this is for documenting the scale.
    pub fn elevation(mut self, shadow: Shadow) -> Self {
        self.elevation = Some(shadow);
        self
    }
    /// A 1px dashed border, for drop zones and areas that stand in for content.
    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self
    }
    /// Lays children out in a row instead of a column.
    pub fn row(mut self) -> Self {
        self.flow.axis = Axis::Row;
        self
    }
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
    flow_methods!();
}

impl Layout for Surface {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for Surface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Surface {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = match self.fill {
            SurfaceFill::Layer(l) => Some(l as usize),
            SurfaceFill::Material(_) => Some(2),
            _ => None,
        };
        let c = crate::theme::colors_at(window, cx, scope.unwrap_or_else(|| crate::scope::current(window)));
        let el = self.flow.apply(div()).rounded(self.radius.px());
        let el = match self.fill {
            SurfaceFill::Tone(crate::tokens::Tone::Neutral) => el.bg(c.neutral_fill[1]),
            SurfaceFill::Tone(tone) => el.bg(c.tone(tone).solid),
            SurfaceFill::Layer(layer) => el.bg(c.layer[layer as usize]),
            SurfaceFill::Tint => el.bg(c.tint),
            SurfaceFill::TintStrong => el.bg(c.tint_strong),
            SurfaceFill::Clear => el,
            SurfaceFill::Material(material) => el
                .relative()
                .bg(c.layer[2])
                .shadow(c.material_shadows(material))
                .child(c.material_edge(self.radius.px(), None)),
        };
        let el = match self.elevation {
            Some(shadow) => el.shadow(c.shadows(shadow)),
            None => el,
        };
        let el = if self.outlined { el.border_1().border_color(c.border_subtle) } else { el };
        let el = if self.dashed { el.border_1().border_dashed().border_color(c.border) } else { el };
        let el = self.layout.apply(el).children(self.children);
        let root = match self.id {
            Some(id) => {
                let el = el.id(id).test_support();
                if self.flow.scroll {
                    let el = el.overflow_y_scroll();
                    match &self.flow.scroll_handle {
                        Some(handle) => el.track_scroll(handle).into_any_element(),
                        None => el.into_any_element(),
                    }
                } else {
                    el.into_any_element()
                }
            }
            None => el.into_any_element(),
        };
        if let Some(i) = scope { crate::scope::wrap(i, root) } else { root }
    }
}

/// Text in the kit's type scale. Defaults to `TextSize::Sm`, regular weight, default color.
///
/// A paragraph can mix in inline code, set in the mono font and the strong text color:
///
/// ```ignore
/// Text::new("Body text is 14px ").code("text-sm").append(" at ").code("font-normal").append(".")
///     .leading(Leading::Relaxed)
///     .color(Fg::Subtle)
/// ```
#[derive(IntoElement)]
pub struct Text {
    content: SharedString,
    /// Runs after `content`: the text and whether it's inline code.
    spans: SmallVec<[(SharedString, bool); 2]>,
    size: TextSize,
    weight: Weight,
    color: Fg,
    leading: Leading,
    truncate: bool,
    mono: bool,
    tabular: bool,
    pretty: bool,
    tight: bool,
    layout: LayoutStyle,
}

/// The kit's bundled monospace family.
pub(crate) const MONO: &str = "JetBrains Mono";

impl Text {
    pub fn new(content: impl Into<SharedString>) -> Self {
        Self {
            content: content.into(),
            spans: SmallVec::new(),
            size: TextSize::Sm,
            weight: Weight::Regular,
            color: Fg::Default,
            leading: Leading::Auto,
            truncate: false,
            mono: false,
            tabular: false,
            pretty: false,
            tight: false,
            layout: LayoutStyle::default(),
        }
    }
    /// Keeps a short last word off a line of its own, like CSS `text-wrap: pretty`: the last two words wrap
    /// together. For descriptions and paragraphs.
    pub fn pretty(mut self) -> Self {
        self.pretty = true;
        self
    }
    /// Appends inline code: the mono font in the strong text color, like Dokedu's `<code>`.
    pub fn code(mut self, code: impl Into<SharedString>) -> Self {
        self.spans.push((code.into(), true));
        self
    }
    /// Appends more text in the paragraph's own style, after inline code.
    pub fn append(mut self, text: impl Into<SharedString>) -> Self {
        self.spans.push((text.into(), false));
        self
    }
    /// Line height: the type scale's, or `Relaxed` for paragraphs.
    pub fn leading(mut self, leading: Leading) -> Self {
        self.leading = leading;
        self
    }
    /// Equal-width digits, for numbers that change in place or line up in columns.
    pub fn tabular(mut self) -> Self {
        self.tabular = true;
        self
    }
    pub fn size(mut self, size: TextSize) -> Self {
        self.size = size;
        self
    }
    pub fn weight(mut self, weight: Weight) -> Self {
        self.weight = weight;
        self
    }
    pub fn color(mut self, color: Fg) -> Self {
        self.color = color;
        self
    }
    /// One line, cut off with an ellipsis.
    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }
    /// Tailwind tracking-tight (-0.025em) for wrapping headings. Truncated labels
    /// retain GPUI's built-in ellipsis and normal tracking.
    pub fn tight(mut self) -> Self {
        self.tight = true;
        self
    }
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }
}

impl Layout for Text {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

pub(crate) fn fg_color(c: &crate::theme::Colors, fg: Fg) -> gpui_kit::Hsla {
    match fg {
        Fg::Strong => c.fg_strong,
        Fg::Default => c.fg,
        Fg::Subtle => c.fg_subtle,
        Fg::Weak => c.fg_weak,
        Fg::Tone(tone) => c.tone(tone).text,
    }
}

impl RenderOnce for Text {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let color = fg_color(&c, self.color);
        let family = if self.mono { MONO } else { crate::typography(cx).family() };
        let features = if self.tabular {
            FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)]))
        } else {
            FontFeatures::default()
        };
        let el = self
            .size
            .apply_leading(div(), self.leading, cx)
            .font_family(family)
            .font_weight(self.weight.font_weight())
            .text_color(color);
        let el = if self.tabular { el.font_features(features.clone()) } else { el };
        let el = if self.truncate { el.truncate() } else { el };
        let mut content = self.content;
        let mut spans = self.spans;
        if self.pretty {
            // The last piece of text gets the no-break space, so run lengths stay in step
            match spans.last_mut() {
                Some((span, _)) => *span = glue_last_words(span),
                None => content = glue_last_words(&content),
            }
        }
        // Wrapping text breaks lines on kerned widths, like a browser; truncated text is one line anyway
        if spans.is_empty() {
            if self.truncate {
                return self.layout.apply(el).child(content);
            }
            return self.layout.apply(el).child(WrappedText::new(content).tight(self.tight));
        }
        let mut text = content.to_string();
        let font = |family: &str| Font {
            family: SharedString::from(family.to_owned()),
            features: features.clone(),
            fallbacks: None,
            weight: self.weight.font_weight(),
            style: FontStyle::Normal,
        };
        let run = |len: usize, code: bool| TextRun {
            len,
            font: font(if code { MONO } else { family }),
            color: if code { c.fg_strong } else { color },
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let mut runs = vec![run(content.len(), false)];
        for (span, code) in &spans {
            text.push_str(span);
            runs.push(run(span.len(), *code));
        }
        runs.retain(|r| r.len > 0);
        if self.truncate {
            return self.layout.apply(el).child(StyledText::new(text).with_runs(runs));
        }
        self.layout.apply(el).child(WrappedText::new(text.into()).tight(self.tight).with_runs(runs))
    }
}

/// Joins the last two words with a no-break space, so a wrapped paragraph doesn't end on a short lone word.
/// Chrome's `text-wrap: pretty` weighs the whole paragraph and leaves a long last word alone (moving the word
/// before it would leave a ragged line above); the length limit approximates that.
fn glue_last_words(text: &SharedString) -> SharedString {
    const SHORT_WORD: usize = 10;
    let trimmed = text.trim_end();
    match trimmed.rfind(' ') {
        Some(ix)
            if trimmed[ix + 1..].chars().count() <= SHORT_WORD
                && trimmed[..ix].contains(|c: char| !c.is_whitespace()) =>
        {
            SharedString::from(format!("{}\u{a0}{}", &text[..ix], &text[ix + 1..]))
        }
        _ => text.clone(),
    }
}

/// The root of a window: fills it with the page layer and sets the kit's font and text color.
///
/// Every app view returns its content inside a `Screen`.
#[derive(IntoElement)]
pub struct Screen {
    children: SmallVec<[AnyElement; 2]>,
}

impl Screen {
    pub fn new() -> Self {
        Self { children: SmallVec::new() }
    }
}

impl Default for Screen {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Screen {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Screen {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        TextSize::Sm
            .apply(div(), cx)
            .size_full()
            .flex()
            .flex_col()
            .bg(c.layer[0])
            .text_color(c.fg)
            .children(self.children)
    }
}

/// A 1px divider line. A horizontal one can carry a short label in the middle, like "or".
///
/// ```ignore
/// Separator::horizontal()
/// Separator::vertical()
/// Separator::horizontal().label("or")
/// Separator::horizontal().subtle()   // between rows inside a raised panel
/// ```
#[derive(IntoElement)]
pub struct Separator {
    vertical: bool,
    subtle: bool,
    label: Option<SharedString>,
    layout: LayoutStyle,
}

impl Separator {
    pub fn horizontal() -> Self {
        Self { vertical: false, subtle: false, label: None, layout: LayoutStyle::default() }
    }
    pub fn vertical() -> Self {
        Self { vertical: true, subtle: false, label: None, layout: LayoutStyle::default() }
    }
    /// The quieter border color, for lines between rows inside a card or panel (Dokedu's
    /// `divide-neutral-subtle`). The default is the translucent `tint-strong`.
    pub fn subtle(mut self) -> Self {
        self.subtle = true;
        self
    }
    /// Short text in the middle of a horizontal line.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Layout for Separator {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Separator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let color = if self.subtle { c.border_subtle } else { c.tint_strong };
        let line = || div().flex_shrink_0().bg(color);
        if self.vertical {
            return self.layout.apply(line().w(gpui_kit::px(1.)).self_stretch());
        }
        match self.label {
            None => self.layout.apply(line().h(gpui_kit::px(1.)).w_full()),
            Some(label) => self.layout.apply(
                div()
                    .flex()
                    .items_center()
                    .w_full()
                    .gap(gpui_kit::px(12.))
                    .child(line().h(gpui_kit::px(1.)).flex_1())
                    .child(TextSize::Xs.apply(div(), cx).text_color(c.fg_weak).child(label))
                    .child(line().h(gpui_kit::px(1.)).flex_1()),
            ),
        }
    }
}
