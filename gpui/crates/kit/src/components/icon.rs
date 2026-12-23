//! Icons, chevrons and the embedded assets they draw from.

use std::borrow::Cow;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    Animation, AnimationExt as _, App, AssetSource, Hsla, IntoElement, Pixels, RenderOnce, Result, SharedString,
    Styled, Transformation, Window, percentage, px, svg,
};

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
        IconView { icon: self, color, rotation: None, layout: LayoutStyle::default() }
    }
}

/// An icon drawn in a text color. Inside a button or input, pass an `Icon` instead and the control
/// colors it.
#[derive(IntoElement)]
pub struct IconView {
    icon: Icon,
    color: Fg,
    rotation: Option<gpui_kit::Radians>,
    layout: LayoutStyle,
}

impl IconView {
    /// Rotate about the center without changing the icon's layout bounds.
    pub fn rotate(mut self, angle: gpui_kit::Radians) -> Self {
        self.rotation = Some(angle);
        self
    }
}

impl Layout for IconView {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for IconView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let mut icon = svg().path(self.icon.path()).size(ICON_SIZE).flex_none().text_color(fg_color(&c, self.color));
        if let Some(angle) = self.rotation {
            icon = icon.with_transformation(Transformation::rotate(angle));
        }
        self.layout.apply(icon)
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
    /// All native glyphs, including private variants, sorted by their Rust code.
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
            Glyph::Icon(icon) => (icon.path(), ICON_SIZE),
            Glyph::Chevron(d) => (Chevron::path(d), ICON_SIZE),
            Glyph::Caret(d) => (crate::components::caret::Caret::path(d), ICON_SIZE),
        }
    }
}

/// A public Dokedu tag and its search metadata. Internal variants such as
/// Toggle's filled star stay available through Glyph::all().
#[derive(Clone, Copy, Debug)]
pub struct GalleryIcon {
    pub glyph: Glyph,
    pub tag: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub aliases: &'static [&'static str],
    keywords: &'static [&'static str],
    order: usize,
}

impl GalleryIcon {
    pub fn all() -> &'static [Self] {
        GALLERY
    }

    pub fn label(self) -> &'static str {
        self.tag.strip_prefix("d-icon-").or_else(|| self.tag.strip_prefix("d-")).unwrap_or(self.tag)
    }

    pub fn svg(self) -> &'static str {
        let path = self.glyph.svg().0;
        let ix = EMBEDDED.binary_search_by_key(&path, |(p, _)| *p).expect("embedded gallery icon");
        std::str::from_utf8(EMBEDDED[ix].1).expect("SVG text")
    }

    pub fn preview(self) -> impl IntoElement + Layout {
        GalleryPreview { icon: self, layout: LayoutStyle::default() }
    }

    /// Empty queries retain group order. Search ties use the web comparator's
    /// scale-aware order, computed once when syncing the asset snapshot.
    pub fn search(query: &str) -> Vec<Self> {
        let q = query.split_whitespace().collect::<Vec<_>>().join("-").to_lowercase();
        if q.is_empty() {
            return GALLERY.to_vec();
        }
        let mut results: Vec<_> = GALLERY.iter().filter_map(|&icon| Some((icon.rank(&q)?, icon))).collect();
        results.sort_unstable_by_key(|(score, icon)| (*score, icon.tag.len(), icon.order));
        results.into_iter().map(|(_, icon)| icon).collect()
    }

    fn rank(self, q: &str) -> Option<u8> {
        Some(if self.name == q {
            0
        } else if self.aliases.contains(&q) {
            1
        } else if self.name.starts_with(q) {
            2
        } else if self.name.split('-').any(|word| word.starts_with(q)) {
            3
        } else if self.name.contains(q) {
            4
        } else if self.aliases.iter().any(|a| a.contains(q)) {
            5
        } else if self.keywords.contains(&q) {
            6
        } else if self.keywords.iter().any(|k| k.starts_with(q)) {
            7
        } else {
            return None;
        })
    }
}

#[derive(IntoElement)]
struct GalleryPreview {
    icon: GalleryIcon,
    layout: LayoutStyle,
}

impl Layout for GalleryPreview {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for GalleryPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use crate::tokens::Radius;
        use gpui_kit::{ParentElement as _, div};
        let c = colors(window, cx);
        let path = self.icon.glyph.svg().0;
        let preview = div()
            .relative()
            .size(px(112.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(Radius::Lg.px())
            .bg(c.layer[1])
            .child(
                div().absolute().inset_0().rounded(Radius::Lg.px()).bg(gpui_kit::checkerboard(c.tint_subtle_solid, 6.)),
            )
            .child(svg().path(path).size(px(64.)).text_color(c.fg_strong))
            .child(
                div()
                    .absolute()
                    .bottom(px(6.))
                    .left(px(6.))
                    .p(px(2.))
                    .rounded(Radius::Sm.px())
                    .bg(c.layer[2])
                    .child(icon_svg(path, c.fg_strong)),
            );
        self.layout.apply(preview)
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
    selected: bool,
    copied: bool,
    settling: bool,
    on_click: Option<TileClick>,
    layout: LayoutStyle,
}

impl IconTile {
    pub fn new(id: impl Into<gpui_kit::ElementId>, glyph: Glyph) -> Self {
        Self {
            id: id.into(),
            glyph,
            selected: false,
            copied: false,
            settling: false,
            on_click: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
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
        let mut tile = crate::components::hover::Hover::new(self.id)
            .active(self.selected)
            .radius(crate::tokens::Radius::Lg)
            .child(content);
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
