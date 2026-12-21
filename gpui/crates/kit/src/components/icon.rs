//! Icons, chevrons and the embedded assets they draw from.

use std::borrow::Cow;

use gpui_kit::{
    Animation, AnimationExt as _, App, AssetSource, Hsla, IntoElement, Pixels, RenderOnce, Result, SharedString,
    Styled, Transformation, Window, percentage, px, svg,
};
use strata::{Layout, LayoutStyle};

use crate::components::layout::fg_color;
use crate::theme::colors;
use crate::tokens::Fg;

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

/// The kit's embedded icons and fonts. Pass to `gpui_kit::application().with_assets(dokedu_ui::Assets)`.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(EMBEDDED.binary_search_by_key(&path, |(p, _)| *p).ok().map(|i| Cow::Borrowed(EMBEDDED[i].1)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(EMBEDDED.iter().filter(|(p, _)| p.starts_with(path)).map(|(p, _)| SharedString::from(*p)).collect())
    }
}

pub(crate) fn fonts() -> Vec<Cow<'static, [u8]>> {
    EMBEDDED.iter().filter(|(p, _)| p.starts_with("fonts/")).map(|(_, bytes)| Cow::Borrowed(*bytes)).collect()
}

/// Icons are 16px.
pub(crate) const ICON_SIZE: Pixels = px(16.);

pub(crate) fn icon_svg(path: &'static str, color: Hsla) -> gpui_kit::Svg {
    svg().path(path).size(ICON_SIZE).flex_none().text_color(color)
}

pub(crate) fn spinner(color: Hsla) -> impl IntoElement {
    spinner_sized(color, ICON_SIZE, std::time::Duration::from_millis(800))
}

/// Dokedu's loader: a faint track with a turning quarter arc. One turn per `period`.
pub(crate) fn spinner_sized(
    color: Hsla,
    size: Pixels,
    period: std::time::Duration,
) -> gpui_kit::AnimationElement<gpui_kit::Svg> {
    svg().path("internal/spinner.svg").size(size).flex_none().text_color(color).with_animation(
        "spinner",
        Animation::new(period).repeat(),
        |svg, delta| svg.with_transformation(Transformation::rotate(percentage(delta))),
    )
}

impl Icon {
    /// The icon in a text color. On its own an icon uses `Fg::Subtle`.
    pub fn color(self, color: Fg) -> IconView {
        IconView { icon: self, color, layout: LayoutStyle::default() }
    }
}

/// An icon drawn in a text color. Inside a button or input, pass an `Icon` instead and the control
/// colors it.
#[derive(IntoElement)]
pub struct IconView {
    icon: Icon,
    color: Fg,
    layout: LayoutStyle,
}

impl Layout for IconView {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for IconView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        self.layout.apply(svg().path(self.icon.path()).size(ICON_SIZE).flex_none().text_color(fg_color(&c, self.color)))
    }
}

impl gpui_kit::IntoElement for Icon {
    type Element = <IconView as gpui_kit::IntoElement>::Element;

    fn into_element(self) -> Self::Element {
        self.color(Fg::Subtle).into_element()
    }
}

/// The direction a chevron points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChevronDirection {
    Up,
    Down,
    Left,
    Right,
    /// Up and down, for selects.
    UpDown,
}

/// The only way to draw a chevron.
#[derive(IntoElement)]
pub struct Chevron {
    direction: ChevronDirection,
    color: Fg,
    layout: LayoutStyle,
}

impl Chevron {
    pub fn new(direction: ChevronDirection) -> Self {
        Self { direction, color: Fg::Subtle, layout: LayoutStyle::default() }
    }
    pub fn color(mut self, color: Fg) -> Self {
        self.color = color;
        self
    }
    pub(crate) fn path(direction: ChevronDirection) -> &'static str {
        match direction {
            ChevronDirection::Up => "internal/chevron-up.svg",
            ChevronDirection::Down => "internal/chevron-down.svg",
            ChevronDirection::Left => "internal/chevron-left.svg",
            ChevronDirection::Right => "internal/chevron-right.svg",
            ChevronDirection::UpDown => "internal/chevron-up-down.svg",
        }
    }
}

impl Layout for Chevron {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Chevron {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        self.layout.apply(
            svg().path(Self::path(self.direction)).size(ICON_SIZE).flex_none().text_color(fg_color(&c, self.color)),
        )
    }
}

/// Anything the icons page shows: an icon, a chevron or a caret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Icon(Icon),
    Chevron(ChevronDirection),
    Caret(ChevronDirection),
}

impl Glyph {
    /// Every glyph in the kit, sorted by its code like Dokedu's icons page sorts by tag.
    pub fn all() -> Vec<Glyph> {
        static GLYPHS: std::sync::LazyLock<Vec<Glyph>> = std::sync::LazyLock::new(|| {
            use ChevronDirection::*;
            let mut all: Vec<Glyph> = Icon::ALL.iter().map(|icon| Glyph::Icon(*icon)).collect();
            all.extend([Up, Down, Left, Right, UpDown].map(Glyph::Chevron));
            all.extend([Up, Down, Left, Right].map(Glyph::Caret));
            all.sort_by_cached_key(|g| g.code());
            all
        });
        GLYPHS.clone()
    }

    /// The code that draws it, like `Icon::ArrowLeft` or `Chevron::new(ChevronDirection::Down)`.
    pub fn code(self) -> String {
        match self {
            Glyph::Icon(icon) => format!("Icon::{icon:?}"),
            Glyph::Chevron(d) => format!("Chevron::new(ChevronDirection::{d:?})"),
            Glyph::Caret(d) => format!("Caret::new(ChevronDirection::{d:?})"),
        }
    }

    /// Whether a search matches its code or its file name (`arrow-left`), ignoring case.
    pub fn matches(self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        let file = match self {
            Glyph::Icon(icon) => icon.name(),
            Glyph::Chevron(d) => Chevron::path(d),
            Glyph::Caret(d) => crate::components::caret::Caret::path(d),
        };
        query.is_empty() || self.code().to_lowercase().contains(&query) || file.contains(&query)
    }

    fn svg(self) -> (&'static str, Pixels) {
        match self {
            // Icons draw at 18px on the icons page, like Dokedu's 18px icon grid; chevrons and carets are 16px
            Glyph::Icon(icon) => (icon.path(), px(18.)),
            Glyph::Chevron(d) => (Chevron::path(d), ICON_SIZE),
            Glyph::Caret(d) => (crate::components::caret::Caret::path(d), ICON_SIZE),
        }
    }
}

type TileClick = std::rc::Rc<dyn Fn(&gpui_kit::ClickEvent, &mut Window, &mut App)>;

/// A 56px tile on the icons page: a hover surface around one glyph. After a click, `copied` swaps the glyph
/// for a check, both scaling and fading over 150ms.
///
/// ```ignore
/// IconTile::new("icon-bell", Glyph::Icon(Icon::Bell)).copied(true).on_click(|_, _, cx| { ... })
/// ```
#[derive(IntoElement)]
pub struct IconTile {
    id: gpui_kit::ElementId,
    glyph: Glyph,
    copied: bool,
    settling: bool,
    on_click: Option<TileClick>,
    layout: LayoutStyle,
}

impl IconTile {
    pub fn new(id: impl Into<gpui_kit::ElementId>, glyph: Glyph) -> Self {
        Self { id: id.into(), glyph, copied: false, settling: false, on_click: None, layout: LayoutStyle::default() }
    }
    pub fn copied(mut self, copied: bool) -> Self {
        self.copied = copied;
        self
    }
    /// Keeps the check's fade-out running after `copied` turns off. Set it on the tile copied last; the
    /// others skip the animation entirely, which matters in a grid of hundreds.
    pub fn settling(mut self, settling: bool) -> Self {
        self.settling = settling;
        self
    }
    pub fn on_click(mut self, handler: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(std::rc::Rc::new(handler));
        self
    }
}

impl Layout for IconTile {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for IconTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui_kit::{ParentElement as _, div};
        let c = colors(window, cx);
        let (path, side) = self.glyph.svg();
        let layer = || div().absolute().inset_0().flex().items_center().justify_center();
        let content = if self.copied || self.settling {
            let shown = gpui_kit::base::transition(
                gpui_kit::ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), "copied".into()),
                if self.copied { 1f32 } else { 0. },
                crate::tokens::Easing::OutExpo.transition(std::time::Duration::from_millis(150)),
                window,
                cx,
            );
            let scale = |t: f32| Transformation::scale(gpui_kit::size(0.7 + 0.3 * t, 0.7 + 0.3 * t));
            let glyph = svg().path(path).size(side).text_color(c.fg_strong).with_transformation(scale(1. - shown));
            let check =
                svg().path(Icon::Check.path()).size(px(18.)).text_color(c.fg_strong).with_transformation(scale(shown));
            div()
                .relative()
                .size(px(56.))
                .child(layer().opacity(1. - shown).child(glyph))
                .child(layer().opacity(shown).child(check))
        } else {
            div()
                .size(px(56.))
                .flex()
                .items_center()
                .justify_center()
                .child(svg().path(path).size(side).text_color(c.fg_strong))
        };
        let mut tile = crate::components::hover::Hover::new(self.id).radius(crate::tokens::Radius::Lg).child(content);
        if let Some(handler) = self.on_click {
            tile = tile.on_click(move |e, w, cx| handler(e, w, cx));
        }
        *tile.layout_style() = self.layout;
        tile
    }
}

#[test]
fn embedded_assets_are_sorted_and_all_icons_resolve() {
    assert!(EMBEDDED.windows(2).all(|pair| pair[0].0 < pair[1].0));
    for glyph in Glyph::all() {
        let (path, _) = glyph.svg();
        let svg = Assets.load(path).unwrap().expect("missing glyph");
        assert!(svg.starts_with(b"<svg"), "{path}");
    }
}
