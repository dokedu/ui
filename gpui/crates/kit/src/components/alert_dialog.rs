//! Asks to confirm a consequential action. It closes through its buttons or Escape, never on an outside
//! click, and its cancel button takes the focus when it opens, so Enter never confirms by accident.
//!
//! Focus trapping, Escape and the alert-dialog role come from `gpui-base`'s AlertDialog; the kit adds the
//! modal surface, the buttons and moving focus to cancel. Like `Dialog` it's controlled: keep `open` in your
//! view and update it from `on_open_change`. Both buttons close it; the action runs `on_confirm` first.
//!
//! ```ignore
//! AlertDialog::new("delete-workspace", cx)
//!     .open(self.deleting)
//!     .on_open_change(cx.listener(|this, open, _, cx| { this.deleting = *open; cx.notify() }))
//!     .title("Delete workspace?")
//!     .description("This can't be undone.")
//!     .action("Delete")
//!     .tone(Tone::Danger)
//!     .on_confirm(cx.listener(|this, _, _, cx| this.delete(cx)))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, base,
    div, prelude::*, px,
};
use smallvec::SmallVec;

use crate::components::button::{Button, Variant};
use crate::components::dialog::{DialogSize, heading, modal_focus, modal_motion, modal_stack};
use crate::components::overlay::{POP_IN, POP_OUT};
use crate::theme::colors;
use crate::tokens::{Material, Radius, Tone};

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type Confirm = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct AlertDialog {
    id: ElementId,
    base: base::AlertDialog,
    open: bool,
    on_open_change: Option<OpenChange>,
    on_confirm: Option<Confirm>,
    size: DialogSize,
    tone: Tone,
    title: SharedString,
    description: Option<SharedString>,
    cancel: SharedString,
    action: SharedString,
    children: SmallVec<[AnyElement; 2]>,
    layout: LayoutStyle,
}

impl AlertDialog {
    /// The id keeps the dialog's focus state across renders and prefixes its buttons' ids (`<id>-cancel`,
    /// `<id>-action`).
    pub fn new(id: impl Into<ElementId>, cx: &mut App) -> Self {
        Self {
            id: id.into(),
            base: base::AlertDialog::new(cx),
            open: false,
            on_open_change: None,
            on_confirm: None,
            size: DialogSize::Sm,
            tone: Tone::Neutral,
            title: SharedString::default(),
            description: None,
            cancel: "Cancel".into(),
            action: "Confirm".into(),
            children: SmallVec::new(),
            layout: LayoutStyle::default(),
        }
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    /// Called with `false` for Escape and either button.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
    /// Runs when the action button is pressed, before the dialog asks to close.
    pub fn on_confirm(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }
    /// `Sm` by default; `Md` or `Lg` for a dialog with a body.
    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }
    /// The action button's tone. `Danger` for destructive actions.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// The question, like "Delete workspace?".
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }
    /// What happens if you go ahead.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// The cancel button's label. "Cancel" by default.
    pub fn cancel(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel = label.into();
        self
    }
    /// The action button's label, naming the action ("Delete", not "OK").
    pub fn action(mut self, label: impl Into<SharedString>) -> Self {
        self.action = label.into();
        self
    }
}

impl Layout for AlertDialog {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for AlertDialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let cancel_focus = window
            .use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "cancel-focus".into()), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let stacking = modal_stack(&self.id, self.open, window, cx);
        let handle = modal_focus(&self.id, self.open, stacking.nested, Some(cancel_focus.clone()), window, cx);
        let motion = modal_motion(&self.id, self.open, stacking.nested, POP_IN, POP_OUT, window, cx);
        let viewport = window.viewport_size();
        let radius = Radius::Xl.px();
        let Some(motion) = motion else {
            return self.base.focus_handle(handle).open(false).into_any_element();
        };
        let close = self.on_open_change.clone();
        let request_close = move |window: &mut Window, cx: &mut App| {
            if let Some(handler) = &close {
                handler(&false, window, cx);
            }
        };

        let cancel = {
            let request_close = request_close.clone();
            Button::new(SharedString::from(format!("{}-cancel", self.id)), self.cancel)
                .focus_handle(&cancel_focus)
                .on_click(move |_, window, cx| request_close(window, cx))
        };
        let action = {
            let request_close = request_close.clone();
            let confirm = self.on_confirm.clone();
            Button::new(SharedString::from(format!("{}-action", self.id)), self.action)
                .variant(Variant::Solid)
                .tone(self.tone)
                .on_click(move |event, window, cx| {
                    if let Some(confirm) = &confirm {
                        confirm(event, window, cx);
                    }
                    request_close(window, cx);
                })
        };

        let popup = base::AlertDialogPopup::new()
            .opacity(motion.panel * (1. - 0.2 * motion.back))
            .top(px(-8.) * motion.back)
            .w(self.size.width())
            .max_w(viewport.width - px(32.))
            .max_h(viewport.height * 0.7)
            .p(px(20.))
            .flex()
            .flex_col()
            .rounded(radius)
            .bg(c.layer[2])
            .relative()
            .shadow(c.material_shadows(Material::Modal))
            .child(c.material_edge(radius, None))
            .text_color(c.fg)
            .body_text(crate::typography(cx))
            .line_height(px(20.))
            .child(heading(&c, Some(self.title), self.description))
            .when(!self.children.is_empty(), |p| p.child(div().mt(px(12.)).flex().flex_col().children(self.children)))
            .child(div().mt(px(20.)).flex().items_center().justify_end().gap(px(8.)).child(cancel).child(action));
        let popup = self.layout.apply(popup);

        let on_open_change = self.on_open_change;
        let confirm = self.on_confirm;
        self.base
            .focus_handle(handle)
            .layer(stacking.level, !stacking.nested)
            .open(true)
            .items_start()
            .pt(viewport.height * 0.2)
            .backdrop(base::AlertDialogBackdrop::new().absolute().inset_0().bg(c.overlay).opacity(motion.backdrop))
            .popup(popup)
            .on_open_change(move |open, reason, window, cx| {
                if reason == base::DialogChangeReason::Confirm
                    && let Some(confirm) = &confirm
                {
                    confirm(&ClickEvent::default(), window, cx);
                }
                if let Some(handler) = &on_open_change {
                    handler(&open, window, cx);
                }
            })
            .into_any_element()
    }
}
