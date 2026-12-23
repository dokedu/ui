//! A person's or workspace's picture. Shows initials from the name until the image loads, or when it fails;
//! `square()` is for workspaces and organizations. An icon can stand in for the initials.
//!
//! ```ignore
//! Avatar::new("Ada Lovelace")                       // "AL"
//! Avatar::new("Ada Lovelace").src(path).size(Size::Lg)
//! Avatar::new("Acme").square()
//! Avatar::icon(Icon::Users, "Unknown person")
//! AvatarGroup::new().overflow(4).child(Avatar::new("Ada Lovelace")).child(Avatar::new("Grace Hopper"))
//! Button::new("me", "Ada Lovelace").variant(Variant::Ghost).leading(Avatar::new("Ada Lovelace"))
//! ```

use std::time::Duration;

use foundation::{Layout, LayoutStyle, edge, halo};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, ImageSource, InteractiveElement as _, IntoElement, ObjectFit,
    ParentElement as _, Pixels, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, StyledImage as _,
    Window, base::TestSupportExt as _, base::TestTextExt as _, div, img, px, svg,
};

use crate::components::icon::Icon;
use crate::components::wrapped_text;
use crate::theme::{Colors, colors};
use crate::tokens::{Layer, Radius, Size};

/// How long a picture's initials wait before showing, like Dokedu's `delay-ms`: a cached picture loads first, so
/// the initials don't flash. Without a picture they show right away.
pub const FALLBACK_DELAY: Duration = Duration::from_millis(400);

/// First letters of the first and last word: "Ada Lovelace" is "AL", "workspace" is "W".
pub(crate) fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let first = words.first().and_then(|w| w.chars().next());
    let last = if words.len() > 1 { words.last().and_then(|w| w.chars().next()) } else { None };
    first.into_iter().chain(last).flat_map(char::to_uppercase).collect()
}

/// A person's or workspace's picture, with initials as the fallback.
#[derive(IntoElement, Clone)]
pub struct Avatar {
    id: Option<ElementId>,
    name: SharedString,
    fallback_text: Option<SharedString>,
    label: Option<SharedString>,
    src: Option<ImageSource>,
    icon: Option<Icon>,
    square: bool,
    size: Size,
    /// Set by a group: a ring in the surface color around the avatar, so overlapping avatars read apart.
    cutout: Option<Layer>,
    /// Set by a button slot: the box side and the initials' font size.
    slot: Option<(Pixels, Pixels)>,
    layout: LayoutStyle,
}

impl std::fmt::Debug for Avatar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Avatar").field("name", &self.name).field("square", &self.square).finish_non_exhaustive()
    }
}

impl Avatar {
    /// An avatar for a person or workspace. The name gives the initials and the accessible label.
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            name: name.into(),
            fallback_text: None,
            label: None,
            src: None,
            icon: None,
            square: false,
            size: Size::Md,
            cutout: None,
            slot: None,
            layout: LayoutStyle::default(),
        }
    }

    /// An icon instead of initials, with a label for screen readers.
    pub fn icon(icon: Icon, label: impl Into<SharedString>) -> Self {
        let mut avatar = Self::new("");
        avatar.icon = Some(icon);
        avatar.label = Some(label.into());
        avatar
    }

    /// The picture: a file path, an embedded asset path or a URL. Initials show while it loads and when it
    /// fails.
    pub fn src(mut self, src: impl Into<ImageSource>) -> Self {
        self.src = Some(src.into());
        self
    }

    /// Rounded corners instead of a circle, for workspaces and organizations.
    pub fn square(mut self) -> Self {
        self.square = true;
        self
    }

    /// `Lg` 40px, `Md` 32px, `Sm` 24px.
    pub fn size(mut self, size: Size) -> Self {
        self.size = if size == Size::Inline { Size::Sm } else { size };
        self
    }

    /// An id for tests.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub(crate) fn in_slot(mut self, side: Pixels, text: Pixels) -> Self {
        self.slot = Some((side, text));
        self
    }

    fn metrics(&self) -> (Pixels, Pixels) {
        if let Some(slot) = self.slot {
            return slot;
        }
        match self.size {
            Size::Lg => (px(40.), px(14.)),
            Size::Md | Size::Inline => (px(32.), px(12.)),
            Size::Sm => (px(24.), px(10.)),
        }
    }

    fn radius(&self) -> Pixels {
        let (side, _) = self.metrics();
        match self.square {
            false => Radius::Full.px(),
            true if side >= px(32.) => Radius::Lg.px(),
            true => Radius::Md.px(),
        }
    }
}

impl Layout for Avatar {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

fn fallback(c: &Colors, initials: SharedString, icon: Option<Icon>, side: Pixels, text: Pixels) -> AnyElement {
    let content = match icon {
        Some(icon) => svg().path(icon.path()).size(side / 2.).text_color(c.fg_subtle).into_any_element(),
        None => div()
            .text_size(text)
            .line_height(text)
            .child(wrapped_text::label(initials.clone(), false))
            .test_text(initials)
            .into_any_element(),
    };
    // Fills the avatar so it stays centered when an image's fallback stands in for the picture
    div().size_full().flex().items_center().justify_center().child(content).into_any_element()
}

impl RenderOnce for Avatar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let (side, text) = self.metrics();
        let radius = self.radius();
        let initials = self.fallback_text.unwrap_or_else(|| SharedString::from(initials(&self.name)));
        let label = self.label.clone().unwrap_or_else(|| self.name.clone());

        let mut root = div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(side)
            .rounded(radius)
            .bg(c.layer[Layer::L2 as usize])
            .text_color(c.fg_subtle)
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap();

        root = match self.src {
            Some(src) => {
                // Like reka-ui's `delay-ms`: the initials wait `FALLBACK_DELAY` after the avatar first shows, then
                // stand in while the picture loads or when it fails. One timer re-renders the view at the delay.
                let key = format!("{}-{}", self.name, f32::from(side));
                let mounted = window.use_keyed_state(
                    ElementId::Name(format!("avatar-mounted-{key}").into()),
                    cx,
                    |window, cx| {
                        let view = window.current_view();
                        window
                            .spawn(cx, async move |cx| {
                                cx.background_executor().timer(FALLBACK_DELAY).await;
                                cx.update(move |_, cx| cx.notify(view)).ok();
                            })
                            .detach();
                        cx.background_executor().now()
                    },
                );
                let since = cx.background_executor().now().saturating_duration_since(*mounted.read(cx));
                let ready = since >= FALLBACK_DELAY;
                let make = {
                    let c = c.clone();
                    let (initials, icon) = (initials.clone(), self.icon);
                    move || {
                        if ready { fallback(&c, initials.clone(), icon, side, text) } else { div().into_any_element() }
                    }
                };
                root.child(
                    img(src)
                        .id(ElementId::Name(format!("avatar-picture-{key}").into()))
                        .size_full()
                        .rounded(radius)
                        .object_fit(ObjectFit::Cover)
                        .with_loading(make.clone())
                        .with_fallback(make),
                )
            }
            None => root.child(fallback(&c, initials, self.icon, side, text)),
        };
        // The edge sits over the picture too, so light images keep their outline
        root =
            root.child(div().absolute().inset_0().rounded(radius).shadow(vec![edge(1., c.shadow_ring.opacity(0.6))]));
        if let Some(layer) = self.cutout {
            root = root.child(halo(radius, 0., 2., c.layer[layer as usize]));
        }

        match self.id {
            Some(id) => self
                .layout
                .apply(root.id(id).test_support().role(gpui_kit::Role::Image).aria_label(label))
                .into_any_element(),
            None => self.layout.apply(root).into_any_element(),
        }
    }
}

/// Overlapping avatars, like the members of a team. Give the group the size its avatars should have;
/// `overflow` adds a "+N" for the ones left out. Each avatar gets a cutout in the surface color behind the
/// group (`Layer::L2` unless set).
#[derive(IntoElement)]
pub struct AvatarGroup {
    square: bool,
    size: Size,
    overflow: usize,
    cutout: Layer,
    avatars: Vec<Avatar>,
    layout: LayoutStyle,
}

impl AvatarGroup {
    pub fn new() -> Self {
        Self {
            square: false,
            size: Size::Md,
            overflow: 0,
            cutout: Layer::L2,
            avatars: Vec::new(),
            layout: LayoutStyle::default(),
        }
    }
    pub fn size(mut self, size: Size) -> Self {
        self.size = if size == Size::Inline { Size::Sm } else { size };
        self
    }
    /// Give every avatar, including the overflow count, rounded square corners.
    pub fn square(mut self) -> Self {
        self.square = true;
        self
    }
    /// How many people aren't shown, as a "+N" at the end.
    pub fn overflow(mut self, count: usize) -> Self {
        self.overflow = count;
        self
    }
    /// The surface the group sits on, so the cutouts match it.
    pub fn cutout(mut self, layer: Layer) -> Self {
        self.cutout = layer;
        self
    }
    pub fn child(mut self, avatar: Avatar) -> Self {
        self.avatars.push(avatar);
        self
    }
    pub fn children(mut self, avatars: impl IntoIterator<Item = Avatar>) -> Self {
        self.avatars.extend(avatars);
        self
    }
}

impl Default for AvatarGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for AvatarGroup {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl AvatarGroup {
    fn items(mut self) -> impl Iterator<Item = Avatar> {
        if self.overflow > 0 {
            let count = SharedString::from(format!("+{}", self.overflow));
            let mut more = Avatar::new(count.clone());
            more.fallback_text = Some(count);
            self.avatars.push(more);
        }
        self.avatars.into_iter().enumerate().map(move |(ix, avatar)| {
            let mut avatar = avatar.size(self.size);
            avatar.square |= self.square;
            avatar.cutout = (ix > 0).then_some(self.cutout);
            avatar
        })
    }
}

impl RenderOnce for AvatarGroup {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let layout = std::mem::take(&mut self.layout);
        let mut row = div().flex().items_center();
        for avatar in self.items() {
            let overlap = if avatar.cutout.is_some() { avatar.metrics().0 / 4. } else { px(0.) };
            row = row.child(div().flex_none().ml(-overlap).child(avatar));
        }
        layout.apply(row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_group_applies_shape_and_size_to_the_count() {
        for (size, radius) in [(Size::Lg, Radius::Lg), (Size::Md, Radius::Lg), (Size::Sm, Radius::Md)] {
            let mut items = AvatarGroup::new().square().size(size).child(Avatar::new("Research")).overflow(42).items();
            let first = items.next().unwrap();
            let count = items.next().unwrap();
            assert!(first.cutout.is_none());
            assert!(count.cutout.is_some());
            assert_eq!(first.radius(), radius.px());
            assert_eq!(count.radius(), first.radius());
            assert_eq!(count.metrics(), first.metrics());
            assert_eq!(count.fallback_text.as_deref(), Some("+42"));
        }
    }

    #[test]
    fn initials_come_from_the_first_and_last_word() {
        assert_eq!(initials("Ada Lovelace"), "AL");
        assert_eq!(initials("Grace Brewster Murray Hopper"), "GH");
        assert_eq!(initials("workspace"), "W");
        assert_eq!(initials("  "), "");
        assert_eq!(initials("élodie durand"), "ÉD");
    }
}
