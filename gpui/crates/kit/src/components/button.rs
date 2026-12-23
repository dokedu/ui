//! Buttons: every clickable action in the kit, from a solid primary action to a link in running text.
//!
//! ```ignore
//! Button::new("save", "Save").variant(Variant::Solid).on_click(|_, _, _| ...)
//! Button::new("more", "More").variant(Variant::Ghost).trailing(ChevronDirection::Down)
//! Button::icon("close", Icon::Close, "Close")
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle, halo_corners, over};
use gpui_kit::{
    App, ClickEvent, Corners, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window, base, div, prelude::*, px,
};

use crate::components::avatar::Avatar;
use crate::components::icon::{Chevron, ChevronDirection, Icon, icon_svg, spinner};
use crate::components::kbd::{Kbd, caps};
use crate::theme::{Colors, colors};
use crate::tokens::{Radius, Size, Tone};

/// How much a button stands out. Pick the quietest one that still reads as an action.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Variant {
    /// The one primary action of a view.
    Solid,
    /// Secondary actions. The default.
    #[default]
    Outline,
    /// A tinted fill, for actions inside colored or dense areas.
    Soft,
    /// Toolbar and row actions: no fill until hovered.
    Ghost,
    /// An action in running text.
    Link,
}

impl Variant {
    pub const ALL: [Variant; 5] = [Variant::Solid, Variant::Outline, Variant::Soft, Variant::Ghost, Variant::Link];

    pub fn name(self) -> &'static str {
        match self {
            Variant::Solid => "solid",
            Variant::Outline => "outline",
            Variant::Soft => "soft",
            Variant::Ghost => "ghost",
            Variant::Link => "link",
        }
    }
}

/// What a button shows before or after its label.
#[derive(Clone, Debug)]
pub enum Slot {
    Icon(Icon),
    Chevron(ChevronDirection),
    /// An avatar filling the slot box, like the current user in a menu trigger.
    Avatar(Box<Avatar>),
    /// Small keycaps for the button's shortcut; they widen the slot.
    Keys(Vec<SharedString>),
    /// A loader in place of an icon, for a button whose action is running.
    Loader,
    /// A down chevron turned by 0 to 1 (0 to 180°), for a trigger whose content opens; set by `Collapsible`.
    Disclosure(f32),
}

impl From<Avatar> for Slot {
    fn from(avatar: Avatar) -> Self {
        Slot::Avatar(Box::new(avatar))
    }
}

impl From<Kbd> for Slot {
    fn from(kbd: Kbd) -> Self {
        Slot::Keys(kbd.into_labels())
    }
}

impl From<Icon> for Slot {
    fn from(icon: Icon) -> Self {
        Slot::Icon(icon)
    }
}

impl From<ChevronDirection> for Slot {
    fn from(direction: ChevronDirection) -> Self {
        Slot::Chevron(direction)
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Where a button sits in a `ButtonGroup`: only the group's outer corners stay round.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Attached {
    #[default]
    Alone,
    Start,
    Middle,
    End,
}

impl Attached {
    fn corners(self, r: Pixels) -> Corners<Pixels> {
        let (left, right) = match self {
            Attached::Alone => (r, r),
            Attached::Start => (r, px(0.)),
            Attached::Middle => (px(0.), px(0.)),
            Attached::End => (px(0.), r),
        };
        Corners { top_left: left, bottom_left: left, top_right: right, bottom_right: right }
    }
}

fn round<E: Styled>(el: E, c: Corners<Pixels>) -> E {
    el.rounded_tl(c.top_left).rounded_tr(c.top_right).rounded_br(c.bottom_right).rounded_bl(c.bottom_left)
}

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: Option<SharedString>,
    icon_only: Option<(Slot, SharedString)>,
    variant: Variant,
    tone: Tone,
    size: Size,
    leading: Option<Slot>,
    trailing: Option<Slot>,
    interaction: crate::Interaction,
    loading: bool,
    disabled: bool,
    selected: bool,
    spread: bool,
    centered: bool,
    placeholder: bool,
    narrow: bool,
    shrink: bool,
    strong: bool,
    attached: Attached,
    on_click: Option<ClickHandler>,
    href: Option<SharedString>,
    focus: Option<gpui_kit::FocusHandle>,
    layout: LayoutStyle,
}

impl Button {
    /// A button with a text label.
    pub fn interaction(mut self, value: crate::Interaction) -> Self {
        self.interaction = value;
        self
    }
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::build(id.into(), Some(label.into()), None)
    }

    /// An icon-only button: an `Icon`, or a `ChevronDirection` for previous/next and menu triggers. The label
    /// is read to screen readers instead of being shown.
    pub fn icon(id: impl Into<ElementId>, icon: impl Into<Slot>, label: impl Into<SharedString>) -> Self {
        Self::build(id.into(), None, Some((icon.into(), label.into())))
    }

    fn build(id: ElementId, label: Option<SharedString>, icon_only: Option<(Slot, SharedString)>) -> Self {
        Self {
            id,
            label,
            icon_only,
            variant: Variant::Outline,
            tone: Tone::Neutral,
            size: Size::Md,
            leading: None,
            trailing: None,
            interaction: Default::default(),
            loading: false,
            disabled: false,
            selected: false,
            spread: false,
            centered: false,
            placeholder: false,
            narrow: false,
            shrink: false,
            strong: false,
            attached: Attached::Alone,
            on_click: None,
            href: None,
            focus: None,
            layout: LayoutStyle::default(),
        }
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
    pub fn leading(mut self, slot: impl Into<Slot>) -> Self {
        self.leading = Some(slot.into());
        self
    }
    pub fn trailing(mut self, slot: impl Into<Slot>) -> Self {
        self.trailing = Some(slot.into());
        self
    }
    /// Shows a spinner over the content, keeping the width. The button can't be used meanwhile.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Fills the width, label left-aligned and truncated.
    pub fn placeholder(mut self) -> Self {
        self.placeholder = true;
        self
    }
    pub fn spread(mut self) -> Self {
        self.centered = false;
        self.spread = true;
        self
    }
    /// Fills the available width while centering the contents.
    pub fn spread_center(mut self) -> Self {
        self.spread = true;
        self.centered = true;
        self
    }
    /// Same height, less horizontal room.
    pub fn narrow(mut self) -> Self {
        self.narrow = true;
        self
    }
    /// Shows the button as active, like the current page in a sidebar or a trigger whose menu is open.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
    /// Makes the button a link with the same look: clicking opens the URL (after any `on_click`).
    pub fn href(mut self, url: impl Into<SharedString>) -> Self {
        self.href = Some(url.into());
        self
    }
    /// Lets the label shrink and truncate when the button is squeezed (breadcrumb items).
    pub(crate) fn shrink(mut self) -> Self {
        self.shrink = true;
        self
    }
    /// Shows the label in its hover color without a fill (the current breadcrumb as a menu trigger).
    pub(crate) fn strong(mut self) -> Self {
        self.strong = true;
        self
    }
    pub(crate) fn is_outline(&self) -> bool {
        self.variant == Variant::Outline
    }
    /// Squares the corners that touch a neighbour in a `ButtonGroup`.
    pub(crate) fn attached(mut self, attached: Attached) -> Self {
        self.attached = attached;
        self
    }
    /// Tracks a focus handle the caller owns, so it can move focus to this button (an alert dialog focuses
    /// its cancel button when it opens).
    pub(crate) fn focus_handle(mut self, handle: &gpui_kit::FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }
}

impl Layout for Button {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

/// A trigger shows it's open (a dropdown or popover it controls is showing) through its selected state.
impl base::Selectable for Button {
    fn selected(self, selected: bool) -> Self {
        Button::selected(self, selected)
    }
    fn is_selected(&self) -> bool {
        self.selected
    }
}

struct Look {
    fill: Option<Hsla>,
    hover: Option<Hsla>,
    active: Option<Hsla>,
    open: Option<Hsla>,
    text: Hsla,
    text_hover: Hsla,
    edge: bool,
}

fn look(c: &Colors, variant: Variant, tone: Tone) -> Look {
    let t = c.tone(tone);
    let tint = |color: Hsla| over(if tone == Tone::Neutral { c.on_primary.opacity(color.a) } else { color }, t.solid);
    match variant {
        Variant::Solid => Look {
            fill: Some(t.solid),
            hover: Some(tint(c.tint)),
            active: Some(tint(c.tint_strong)),
            open: None,
            text: t.on_solid,
            text_hover: t.on_solid,
            edge: false,
        },
        Variant::Outline => {
            let surface = c.layer[2];
            let tone_text = if tone == Tone::Purple { t.text_strong } else { t.text };
            Look {
                fill: Some(surface),
                hover: Some(c.surface_hover),
                active: Some(c.surface_pressed),
                // Dokedu's outline button has no open fill: a trigger whose menu is open keeps its surface
                open: None,
                text: tone_text,
                text_hover: tone_text,
                edge: true,
            }
        }
        Variant::Soft => Look {
            fill: Some(t.subtle),
            hover: Some(t.subtle_hover),
            active: Some(t.subtle_active),
            open: Some(t.subtle_hover),
            text: if tone == Tone::Purple { t.text_strong } else { t.text },
            text_hover: if tone == Tone::Purple { t.text_strong } else { t.text },
            edge: false,
        },
        Variant::Ghost => match tone {
            Tone::Neutral => Look {
                fill: None,
                hover: Some(c.surface_hover),
                active: Some(c.surface_pressed),
                open: Some(c.surface_hover),
                text: c.fg_subtle,
                text_hover: c.fg_strong,
                edge: false,
            },
            _ => Look {
                fill: None,
                hover: Some(t.subtle_hover),
                active: Some(t.subtle_active),
                open: Some(t.subtle_hover),
                text: if tone == Tone::Purple { t.text_strong } else { t.text },
                text_hover: if tone == Tone::Purple { t.text_strong } else { t.text },
                edge: false,
            },
        },
        Variant::Link => {
            let text = if tone == Tone::Purple { t.text_strong } else { t.text };
            Look { fill: None, hover: None, active: None, open: None, text, text_hover: text, edge: false }
        }
    }
}

/// How far a disabled button fades.
const DISABLED_OPACITY: f32 = 0.4;

/// Slot content drawn in the label color (faded through it) or in colors of its own (faded separately).
enum SlotKind {
    Glyph,
    Picture,
}

/// Horizontal padding at each end, by size: normal and narrow.
pub(crate) fn end_padding(size: Size, narrow: bool) -> Pixels {
    px(match (size, narrow) {
        (Size::Lg, false) => 12.,
        (Size::Md, false) => 8.,
        (Size::Sm, false) => 6.,
        (Size::Inline, false) => 4.,
        (Size::Lg, true) => 6.,
        (Size::Md, true) => 4.,
        (Size::Sm, true) => 2.,
        (Size::Inline, true) => 2.,
    })
}

impl RenderOnce for Button {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Structure, like Dokedu's: a transparent root holds the label and slots; the fill, edge and shadow
        // sit on a surface layer behind them. Hover recolors the surface; pressing insets it by 1px while
        // the label stays put.
        let c =
            if self.variant == Variant::Outline { crate::theme::colors_at(window, cx, 2) } else { colors(window, cx) };
        let look = look(&c, self.variant, self.tone);
        let interactive = !self.disabled && !self.loading;
        let height = self.size.height();
        let open = self.selected;
        let radius = match (self.variant, self.size) {
            (Variant::Link, _) => Radius::Sm.px(),
            (_, Size::Inline) => Radius::Md.px(),
            _ => Radius::Lg.px(),
        };
        let corners = self.attached.corners(radius);
        let group = SharedString::from(format!("button-{}", self.id));
        let text = if open || self.strong || (interactive && self.interaction != crate::Interaction::Idle) {
            look.text_hover
        } else {
            look.text
        };
        // Disabled fades to 40%. CSS fades the composited button, so the label covers the fill; fading each
        // layer on its own would let the faded fill show through the label. The label is painted opaque in
        // the color a faded label has over the panel (layer 1), and only the fill fades.
        let text = if self.disabled { over(text.opacity(DISABLED_OPACITY), c.layer[1]) } else { text };

        let mut button = base::Button::new(self.id.clone())
            .group(group.clone())
            .relative()
            .flex()
            .items_center()
            .whitespace_nowrap()
            .body_text(crate::typography(cx))
            .line_height(px(20.))
            .text_color(text)
            .disabled(self.disabled || self.loading)
            .when(self.attached != Attached::Alone, |b| b.selected(self.selected));

        if let Some((_, label)) = &self.icon_only {
            button = button.accessibility_label(label.clone());
        }

        button = match self.variant {
            Variant::Link => button.gap(px(4.)).rounded(radius),
            _ => {
                let b = round(button.h(height), corners).justify_center();
                if self.icon_only.is_some() {
                    let width = if self.narrow {
                        match self.size {
                            Size::Inline => px(18.),
                            Size::Sm => px(20.),
                            Size::Md => px(24.),
                            Size::Lg => px(26.),
                        }
                    } else {
                        height
                    };
                    b.w(width)
                } else {
                    let start = if self.leading.is_some() { px(4.) } else { end_padding(self.size, self.narrow) };
                    let end = if self.trailing.is_some() { px(4.) } else { end_padding(self.size, self.narrow) };
                    b.pl(start).pr(end).gap(match self.size {
                        Size::Sm => px(2.),
                        Size::Inline => px(4.),
                        _ => px(0.),
                    })
                }
            }
        };

        // The surface layer
        if self.variant != Variant::Link {
            let fill = if open { look.open.or(look.fill) } else { look.fill };
            let fill = match self.interaction {
                crate::Interaction::Hover if interactive => look.hover.or(fill),
                crate::Interaction::Pressed if interactive => look.active.or(fill),
                _ => fill,
            };
            let (hover, active) = (look.hover, look.active);
            let mut surface = div()
                .id(ElementId::NamedChild(self.id.clone().into(), "surface".into()))
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0();
            surface = round(surface, corners);
            if let Some(fill) = fill {
                surface = surface.bg(fill);
            }
            if look.edge && self.attached == Attached::Alone {
                surface = surface
                    .shadow(c.material_shadows(crate::tokens::Material::Small))
                    .child(c.material_edge_corners(corners, None));
            }
            if self.disabled {
                surface = surface.opacity(DISABLED_OPACITY);
            }
            if interactive {
                let inset = self.attached == Attached::Alone && !cx.reduce_motion();
                surface = surface
                    .group_hover(group.clone(), move |s| match hover {
                        Some(h) => s.bg(h),
                        None => s,
                    })
                    .group_active(group.clone(), move |s| {
                        let s = if inset { s.top(px(1.)).left(px(1.)).right(px(1.)).bottom(px(1.)) } else { s };
                        match active {
                            Some(a) => s.bg(a),
                            None => s,
                        }
                    });
            }
            if matches!(self.attached, Attached::Middle | Attached::End) {
                let rule = div().absolute().left_0().w(px(1.));
                surface = match self.variant {
                    Variant::Outline => surface.child(rule.top_0().bottom_0().bg(c.shadow_ring)),
                    Variant::Solid => surface.child(rule.top(px(6.)).bottom(px(6.)).bg(text.opacity(0.25))),
                    _ => surface,
                };
            }
            button = button.child(surface);
        }

        if interactive {
            let text_hover = look.text_hover;
            let underline = self.variant == Variant::Link;
            button = button.hover(move |s| {
                let s = s.text_color(text_hover);
                if underline { s.underline() } else { s }
            });
        }

        // Keyboard focus draws a ring 2px outside the button, with concentric corners
        let focus = match self.focus.take() {
            Some(focus) => focus,
            None => window
                .use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "focus".into()), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone(),
        };
        let show_ring = self.interaction == crate::Interaction::Focus
            || (focus.is_focused(window) && window.last_input_was_keyboard());
        button = button.track_focus(&focus);

        let href = self.href.take();
        if self.on_click.is_some() || href.is_some() {
            let handler = self.on_click.take();
            button = button.on_click(move |event, window, cx| {
                if let Some(handler) = &handler {
                    handler(event, window, cx);
                }
                if let Some(url) = &href {
                    cx.open_url(url);
                }
            });
        }

        let hidden = self.loading;
        let icon = |path: &'static str| {
            let el = icon_svg(path, text);
            if interactive {
                let hover = look.text_hover;
                el.group_hover(group.clone(), move |s| s.text_color(hover)).into_any_element()
            } else {
                el.into_any_element()
            }
        };
        let size = self.size;
        let loader_label = if matches!(self.leading, Some(Slot::Loader)) || matches!(self.trailing, Some(Slot::Loader))
        {
            self.label.clone()
        } else {
            None
        };
        let slot = |slot: Slot| {
            let content_kind =
                if matches!(slot, Slot::Avatar(_) | Slot::Keys(_)) { SlotKind::Picture } else { SlotKind::Glyph };
            let content = match slot {
                Slot::Icon(i) => icon(i.path()),
                Slot::Chevron(d) => icon(Chevron::path(d)),
                Slot::Disclosure(turned) => {
                    let el = icon_svg(Chevron::path(ChevronDirection::Down), text)
                        .with_transformation(gpui_kit::Transformation::rotate(gpui_kit::percentage(turned * 0.5)));
                    let hover = look.text_hover;
                    if interactive { el.group_hover(group.clone(), move |s| s.text_color(hover)) } else { el }
                        .into_any_element()
                }
                // Avatars fill the slot box less 2px a side; keycaps are the small ones
                Slot::Avatar(avatar) => {
                    let (side, font) = match size {
                        Size::Lg => (px(24.), px(11.)),
                        Size::Md => (px(20.), px(10.)),
                        Size::Sm => (px(16.), px(9.)),
                        Size::Inline => (px(16.), px(8.)),
                    };
                    avatar.in_slot(side, font).into_any_element()
                }
                Slot::Keys(labels) => caps(&c, &labels, Size::Sm).into_any_element(),
                Slot::Loader => super::loader::Loader::new()
                    .size(Size::Sm)
                    .label(loader_label.clone().unwrap_or_else(|| "Loading".into()))
                    .render_colored(text, cx.reduce_motion())
                    .into_any_element(),
            };
            let el = if self.variant == Variant::Link {
                div().flex().child(content)
            } else {
                // A square box the button's height minus 4px a side (inline: the icon itself); the 16px
                // icon sits centered in it, wider content widens it
                let side = if size == Size::Inline { px(16.) } else { height - px(8.) };
                div()
                    .h(side)
                    .min_w(side)
                    .px(if matches!(content_kind, SlotKind::Picture) && size != Size::Inline { px(2.) } else { px(0.) })
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(content)
            };
            let faded = self.disabled && matches!(content_kind, SlotKind::Picture);
            el.when(hidden, |d| d.opacity(0.)).when(faded, |d| d.opacity(DISABLED_OPACITY))
        };

        if let Some((glyph, _)) = self.icon_only {
            let glyph = match glyph {
                Slot::Icon(i) => icon(i.path()),
                Slot::Chevron(d) => icon(Chevron::path(d)),
                Slot::Loader => spinner(text).into_any_element(),
                other => slot(other).into_any_element(),
            };
            button = button.child(div().flex().when(hidden, |d| d.opacity(0.)).child(glyph));
        } else {
            if let Some(leading) = self.leading {
                button = button.child(slot(leading));
            }
            if let Some(label) = self.label {
                let pad = if self.variant == Variant::Link { px(0.) } else { px(2.) };
                button = button.child(
                    div()
                        .relative()
                        .px(pad)
                        .when(self.placeholder, |d| d.text_color(c.fg_weak).font_weight(gpui_kit::FontWeight::NORMAL))
                        .when(self.spread && !self.centered, |d| d.flex_1())
                        .when(self.shrink || self.spread, |d| d.min_w_0().truncate())
                        .when(hidden, |d| d.opacity(0.))
                        .child(super::wrapped_text::label(label, self.spread || self.shrink)),
                );
            }
            if let Some(trailing) = self.trailing {
                button = button.child(slot(trailing));
            }
        }

        if self.loading {
            button =
                button.child(div().absolute().inset_0().flex().items_center().justify_center().child(spinner(text)));
        }
        if show_ring {
            button = button.child(halo_corners(corners, 2., 2., c.ring_strong));
        }
        if self.spread {
            button = button.w_full().min_w_0().when(!self.centered, |b| b.justify_start());
        }
        if self.shrink {
            button = button.min_w_0();
        }

        self.layout.apply(button)
    }
}
