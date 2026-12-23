//! An inline message about the page or section it sits in: a tinted panel with an optional icon, title,
//! description, actions and a dismiss button. Danger and warning banners are announced right away; the rest
//! politely.
//!
//! ```ignore
//! Banner::new("trial").tone(Tone::Warning).description("Your trial ends in three days.")
//! Banner::new("payment")
//!     .tone(Tone::Danger)
//!     .leading(Icon::Close)
//!     .title("Payment failed")
//!     .action_button(Button::new("update-card", "Update card"))
//!     .on_dismiss(cx.listener(|this, _, _, cx| { this.show_payment = false; cx.notify() }))
//! ```

use crate::typography::BodyText as _;
use std::rc::Rc;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window, base::TestSupportExt as _, div, px, svg,
};
use smallvec::SmallVec;

use crate::components::button::{Button, Variant};
use crate::components::icon::{ICON_SIZE, Icon};
use crate::components::wrapped_text::WrappedText;
use crate::theme::colors;
use crate::tokens::{Radius, Size, Tone};

enum Action {
    Custom(AnyElement),
    Button(Box<Button>),
}

type DismissHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Banner {
    id: ElementId,
    tone: Tone,
    leading: Option<Icon>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    actions: SmallVec<[Action; 2]>,
    on_dismiss: Option<DismissHandler>,
    layout: LayoutStyle,
}

impl Banner {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tone: Tone::Neutral,
            leading: None,
            title: None,
            description: None,
            actions: SmallVec::new(),
            on_dismiss: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// An icon before the text, in the banner's color.
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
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
    /// A control at the end, like a small button. Call again for more.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(Action::Custom(action.into_any_element()));
        self
    }
    /// A small outline action that inherits the banner's tone.
    pub fn action_button(mut self, button: Button) -> Self {
        self.actions.push(Action::Button(Box::new(button)));
        self
    }
    /// Shows a close button that calls `handler`. The app hides the banner.
    pub fn on_dismiss(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
    /// The close button's id, `<id>-dismiss`, for tests.
    pub fn dismiss_id(id: impl Into<ElementId>) -> ElementId {
        ElementId::NamedChild(std::sync::Arc::new(id.into()), "dismiss".into())
    }
}

impl Layout for Banner {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Banner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let t = c.tone(self.tone);
        let (bg, text, muted) = match self.tone {
            Tone::Neutral => (c.tint_subtle_solid, c.fg_strong, c.fg_subtle),
            Tone::Purple => (t.subtle, t.text_strong, t.text_strong),
            _ => (t.subtle, t.text, t.text),
        };
        let urgent = matches!(self.tone, Tone::Danger | Tone::Warning);

        let mut root = div()
            .id(self.id.clone())
            .test_support()
            .role(if urgent { gpui_kit::Role::Alert } else { gpui_kit::Role::Status })
            .flex()
            .items_start()
            .w_full()
            .gap(px(10.))
            .px(px(12.))
            .py(px(10.))
            .rounded(Radius::Xl.px())
            .bg(bg)
            .text_color(text)
            .body_text(crate::typography(cx))
            .line_height(px(20.));
        if let Some(icon) = self.leading {
            root = root.child(
                div()
                    .h(px(20.))
                    .flex()
                    .flex_none()
                    .items_center()
                    .child(svg().path(icon.path()).size(ICON_SIZE).text_color(text)),
            );
        }
        let mut body = div().flex().flex_col().flex_1().min_w_0().gap(px(2.)).py(px(1.));
        if let Some(title) = self.title {
            body = body.child(div().font_weight(FontWeight::MEDIUM).child(WrappedText::new(title)));
        }
        if let Some(description) = self.description {
            body = body.child(div().text_color(muted).child(WrappedText::new(description)));
        }
        root = root.child(body);
        if !self.actions.is_empty() || self.on_dismiss.is_some() {
            let mut controls = div().my(px(-4.)).mr(px(-4.)).flex().flex_none().items_center().gap(px(4.));
            if !self.actions.is_empty() {
                let actions = self.actions.into_iter().map(|action| match action {
                    Action::Custom(element) => element,
                    Action::Button(button) => {
                        button.tone(self.tone).variant(Variant::Outline).size(Size::Sm).into_any_element()
                    }
                });
                controls = controls.child(div().flex().items_center().gap(px(8.)).children(actions));
            }
            if let Some(handler) = self.on_dismiss {
                controls = controls.child(
                    Button::icon(Self::dismiss_id(self.id), Icon::Close, "Dismiss")
                        .variant(Variant::Ghost)
                        .tone(self.tone)
                        .size(Size::Sm)
                        .on_click(move |_, window, cx| handler(&(), window, cx)),
                );
            }
            root = root.child(controls);
        }
        self.layout.apply(root)
    }
}
