//! A modal dialog. Focus trapping, Escape, backdrop dismissal and accessibility come from `gpui-base`;
//! the kit adds the modal surface, title, description, close button, scrolling body and pinned footer.
//!
//! The dialog is controlled: keep `open` in your view and update it from `on_open_change`, which
//! fires for Escape, backdrop clicks and the close button as well as your own buttons.
//!
//! ```ignore
//! Dialog::new("rename", cx)
//!     .open(self.renaming)
//!     .on_open_change(cx.listener(|this, open, _, cx| { this.renaming = *open; cx.notify() }))
//!     .size(DialogSize::Md)
//!     .title("Rename workspace")
//!     .description("Everyone in the workspace sees the new name.")
//!     .child(Input::new(&self.name))
//!     .footer(Stack::row().gap(Space::S2).child(...))
//! ```

use crate::typography::BodyText as _;
use std::cell::Cell;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, ElementId, FocusHandle, Global, InteractiveElement as _, IntoElement, ParentElement, Pixels,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window, base, div, prelude::*, px,
};
use smallvec::SmallVec;

use crate::components::button::{Button, Variant};
use crate::components::icon::Icon;
use crate::components::overlay::{FADE_IN, FADE_OUT, POP_IN, POP_OUT, presence, toward};
use crate::components::wrapped_text::WrappedText;
use crate::theme::Colors;
use crate::tokens::{Material, Radius, Size};

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// How wide a dialog grows. It shrinks to fit small windows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DialogSize {
    /// 384px
    Sm,
    /// 512px
    #[default]
    Md,
    /// 672px
    Lg,
}

impl DialogSize {
    pub const ALL: [DialogSize; 3] = [DialogSize::Sm, DialogSize::Md, DialogSize::Lg];

    pub fn label(self) -> &'static str {
        match self {
            DialogSize::Sm => "Small",
            DialogSize::Md => "Medium",
            DialogSize::Lg => "Large",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            DialogSize::Sm => "sm",
            DialogSize::Md => "md",
            DialogSize::Lg => "lg",
        }
    }

    pub(crate) fn width(self) -> Pixels {
        px(match self {
            DialogSize::Sm => 384.,
            DialogSize::Md => 512.,
            DialogSize::Lg => 672.,
        })
    }
}

#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    base: base::Dialog,
    open: bool,
    initial_focus: Option<FocusHandle>,
    on_open_change: Option<OpenChange>,
    size: DialogSize,
    closable: bool,
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: SmallVec<[AnyElement; 2]>,
    footer: Option<AnyElement>,
    footer_leading: Option<AnyElement>,
    layout: LayoutStyle,
}

impl Dialog {
    /// The id keeps the dialog's focus state across renders.
    pub fn new(id: impl Into<ElementId>, cx: &mut App) -> Self {
        Self {
            id: id.into(),
            base: base::Dialog::new(cx),
            open: false,
            initial_focus: None,
            on_open_change: None,
            size: DialogSize::Md,
            closable: true,
            title: None,
            description: None,
            children: SmallVec::new(),
            footer: None,
            footer_leading: None,
            layout: LayoutStyle::default(),
        }
    }
    /// Focus a control in the panel when it opens.
    pub fn initial_focus(mut self, focus: FocusHandle) -> Self {
        self.initial_focus = Some(focus);
        self
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    /// Called with the requested open state: `false` for Escape, a backdrop click or the close button.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
    /// How wide the dialog grows. `Md` by default.
    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }
    /// Shows the close button in the corner. On by default; Escape closes the dialog either way.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// Actions, right-aligned in a bar pinned below the body. Usually a `Stack::row()` of buttons.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
    /// A secondary action on the footer's left, like "Download".
    pub fn footer_leading(mut self, leading: impl IntoElement) -> Self {
        self.footer_leading = Some(leading.into_any_element());
        self
    }
}

impl Layout for Dialog {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Focus a modal owns across renders: its own handle, and what had focus before it opened.
struct ModalFocus {
    handle: FocusHandle,
    was_open: bool,
    previous: Option<FocusHandle>,
    /// Focus has been inside since the modal opened; after that it's the user's (or a nested modal's).
    settled: bool,
}

/// gpui-base traps focus inside a modal but leaves moving it there to the caller. This focuses the modal
/// (or `initial`, inside it) when it opens, so Escape and Tab work, and hands focus back when it closes.
/// A modal stepped back behind a nested one (`nested`) leaves the focus to it. Returns the handle the modal
/// host tracks.
pub(crate) fn modal_focus(
    id: &ElementId,
    open: bool,
    nested: bool,
    initial: Option<FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let state = window.use_keyed_state(id.clone(), cx, |_, cx| ModalFocus {
        handle: cx.focus_handle(),
        was_open: false,
        previous: None,
        settled: false,
    });
    let previous = window.focused(cx);
    let inside = state.read(cx).handle.contains_focused(window, cx);
    let (handle, restore, settled) = state.update(cx, |s, _| {
        let mut restore = None;
        if open && !s.was_open {
            s.previous = previous;
            s.settled = false;
        } else if !open && s.was_open {
            restore = s.previous.take();
        }
        s.was_open = open;
        s.settled |= open && inside;
        (s.handle.clone(), restore, s.settled)
    });
    // Until focus is inside, every render asks for it: the first render's request runs after the update,
    // and a second render can come before it. Once it has been inside, focus is left alone, so a modal
    // that a nested one just handed focus back to doesn't take it again
    if open && !nested && !settled && !inside {
        let target = initial.unwrap_or_else(|| handle.clone());
        window.defer(cx, move |window, cx| window.focus(&target, cx));
    }
    // Clicking blank space can blur an editor without focusing another control.
    // Keep Escape and Tab routed through the modal without refocusing the editor.
    if open && !nested && settled && window.focused(cx).is_none() {
        let target = handle.clone();
        window.defer(cx, move |window, cx| {
            if window.focused(cx).is_none() {
                window.focus(&target, cx);
            }
        });
    }
    if let Some(previous) = restore {
        window.defer(cx, move |window, cx| window.focus(&previous, cx));
    }
    handle
}

/// Counts the open modals, so one that opens another can step back behind it. Each modal takes the next
/// level while it's open; it's nested while a modal above it is open.
#[derive(Default)]
struct ModalStack(Rc<Cell<usize>>);

impl Global for ModalStack {}

/// One modal's place in the stack. Dropped with the modal's element state, it gives its level back.
struct StackLevel {
    count: Rc<Cell<usize>>,
    level: Cell<Option<usize>>,
}

impl StackLevel {
    fn release(&self) {
        if self.level.take().is_some() {
            self.count.set(self.count.get().saturating_sub(1));
        }
    }
}

impl Drop for StackLevel {
    fn drop(&mut self) {
        self.release();
    }
}

/// Where a modal sits among the open ones.
#[derive(Clone, Copy, Default)]
pub(crate) struct Stacking {
    /// Its level, 0 for the first open modal; the host's paint layer.
    pub level: usize,
    /// A modal opened above it is open.
    pub nested: bool,
}

/// Takes or gives back the modal's stack level as it opens and closes.
pub(crate) fn modal_stack(id: &ElementId, open: bool, window: &mut Window, cx: &mut App) -> Stacking {
    let count = cx.default_global::<ModalStack>().0.clone();
    let state = window.use_keyed_state(ElementId::NamedChild(id.clone().into(), "stack".into()), cx, |_, _| {
        StackLevel { count, level: Cell::new(None) }
    });
    let state = state.read(cx);
    if open && state.level.get().is_none() {
        let next = state.count.get();
        state.level.set(Some(next));
        state.count.set(next + 1);
    } else if !open {
        state.release();
    }
    match state.level.get() {
        Some(level) => Stacking { level, nested: level + 1 < state.count.get() },
        None => Stacking::default(),
    }
}

/// How a modal shows this frame: the panel's and the backdrop's opacity, and how far it has stepped back
/// behind a nested modal (0 to 1). `None` once it has closed and finished leaving.
pub(crate) struct ModalMotion {
    pub panel: f32,
    pub backdrop: f32,
    pub back: f32,
}

/// Dokedu's modal motion: the panel pops in over 120ms and out over 80ms (a fade here; GPUI can't scale),
/// the backdrop fades in over 150ms and out over 100ms, and a modal with a nested one open steps back
/// (up 8px, 80% opacity) over 150ms.
pub(crate) fn modal_motion(
    id: &ElementId,
    open: bool,
    nested: bool,
    panel_in: std::time::Duration,
    panel_out: std::time::Duration,
    window: &mut Window,
    cx: &mut App,
) -> Option<ModalMotion> {
    let part = |name: &'static str| ElementId::NamedChild(id.clone().into(), name.into());
    let panel = presence(part("panel-motion"), open, panel_in, panel_out, window, cx);
    let backdrop = presence(part("backdrop-motion"), open, FADE_IN, FADE_OUT, window, cx);
    let back = toward(part("back-motion"), open && nested, window, cx);
    if panel.is_none() && backdrop.is_none() {
        return None;
    }
    Some(ModalMotion { panel: panel.unwrap_or(0.), backdrop: backdrop.unwrap_or(0.), back })
}

/// The title and description block shared by modal surfaces.
pub(crate) fn heading(c: &Colors, title: Option<SharedString>, description: Option<SharedString>) -> gpui_kit::Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(4.))
        .when_some(title, |d, title| {
            d.child(
                base::DialogTitle::new()
                    .text_size(px(16.))
                    .line_height(px(24.))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(c.fg_strong)
                    .child(title),
            )
        })
        .when_some(description, |d, description| {
            d.child(base::DialogDescription::new().text_color(c.fg_subtle).child(WrappedText::new(description)))
        })
}

/// A footer bar pinned under a scrolling body: a top border, secondary actions left, actions right.
pub(crate) fn footer_bar(c: &Colors, leading: Option<AnyElement>, actions: AnyElement) -> gpui_kit::Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(20.))
        .py(px(12.))
        .bg(c.layer[2])
        .border_t_1()
        .border_color(c.border_subtle)
        .when_some(leading, |d, leading| d.child(div().flex().items_center().gap(px(8.)).child(leading)))
        .child(div().flex_1().flex().justify_end().items_center().gap(px(8.)).child(actions))
}

/// The first focusable control in Vue's modal header is the close button.
pub(super) fn close_focus(id: &ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(ElementId::NamedChild(id.clone().into(), "close-focus".into()), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

/// The ghost close button in a modal's header.
pub(crate) fn close_button(id: ElementId, on_open_change: Option<OpenChange>) -> Button {
    Button::icon(id, Icon::Close, "Close").variant(Variant::Ghost).size(Size::Sm).on_click(move |_, window, cx| {
        if let Some(handler) = &on_open_change {
            handler(&false, window, cx);
        }
    })
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = crate::theme::colors_at(window, cx, 2);
        let stacking = modal_stack(&self.id, self.open, window, cx);
        let close_focus = super::dialog::close_focus(&self.id, window, cx);
        let initial = self.initial_focus.or_else(|| self.closable.then(|| close_focus.clone()));
        let handle = modal_focus(&self.id, self.open, stacking.nested, initial, window, cx);
        let motion = modal_motion(&self.id, self.open, stacking.nested, POP_IN, POP_OUT, window, cx);
        let viewport = window.viewport_size();
        let radius = Radius::Xl.px();
        let Some(motion) = motion else {
            return self.base.focus_handle(handle).open(false).into_any_element();
        };

        let mut popup = base::DialogPopup::new()
            .opacity(motion.panel * (1. - 0.2 * motion.back))
            .top(px(-8.) * motion.back)
            .w(self.size.width())
            .max_w(viewport.width - px(32.))
            .max_h(viewport.height * 0.76)
            .flex()
            .flex_col()
            .rounded(radius)
            .bg(c.layer[2])
            .relative()
            .shadow(c.material_shadows(Material::Modal))
            .child(c.material_edge(radius, None))
            .text_color(c.fg)
            .body_text(crate::typography(cx))
            .line_height(px(20.));
        popup = self.layout.apply(popup);

        let has_heading = self.title.is_some() || self.description.is_some();
        if has_heading || self.closable {
            let close = self.closable.then(|| {
                div().flex_none().mt(px(-2.)).mr(px(-6.)).child(
                    close_button(
                        ElementId::NamedChild(self.id.clone().into(), "close".into()),
                        self.on_open_change.clone(),
                    )
                    .focus_handle(&close_focus),
                )
            });
            popup = popup.child(
                div()
                    .flex_none()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .px(px(20.))
                    .pt(px(20.))
                    .pb(px(12.))
                    .child(heading(&c, self.title, self.description))
                    .children(close),
            );
        }
        let has_footer = self.footer.is_some();
        // Without a heading the body starts at the top padding
        let top = if has_heading || self.closable { px(0.) } else { px(20.) };
        // Clipped to the panel's corners when it's last
        let body = div()
            .id(ElementId::NamedChild(self.id.clone().into(), "body".into()))
            .flex_shrink(1.)
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(12.))
            .px(px(20.))
            .pt(top)
            .pb(px(20.))
            .when(!has_footer, |d| d.rounded_b(radius))
            .children(self.children.into_iter().map(|child| crate::scope::wrap(2, child)));
        popup = popup.child(body);
        if let Some(footer) = self.footer {
            popup = popup.child(crate::scope::wrap(2, footer_bar(&c, self.footer_leading, footer).rounded_b(radius)));
        }

        let mut dialog = self
            .base
            .focus_handle(handle)
            .layer(stacking.level, !stacking.nested)
            .open(true)
            .items_start()
            .pt(viewport.height * 0.12)
            .backdrop(base::DialogBackdrop::new().absolute().inset_0().bg(c.overlay).opacity(motion.backdrop))
            .popup(popup);
        if let Some(handler) = self.on_open_change {
            dialog = dialog.on_open_change(move |open, _, window, cx| handler(&open, window, cx));
        }
        dialog.into_any_element()
    }
}
