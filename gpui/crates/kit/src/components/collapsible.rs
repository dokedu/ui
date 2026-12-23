//! One section that shows and hides, on gpui-base's Collapsible. It brings no look of its own: the trigger
//! is a kit `Button` and the content is whatever you put in. Controlled: pass `open` and update it in
//! `on_open_change`. The content grows in and out.
//!
//! ```ignore
//! Collapsible::new("advanced")
//!     .open(self.open)
//!     .on_open_change(cx.listener(|this, open: &bool, _, cx| { this.open = *open; cx.notify() }))
//!     .trigger(Button::new("advanced-trigger", "Advanced settings").variant(Variant::Ghost))
//!     .chevron()                                     // turns over as it opens
//!     .gap(Space::S2)
//!     .child(Surface::layer(Layer::L1).p(Space::S3).child(...))
//! ```

use std::rc::Rc;

use foundation::{Layout, LayoutStyle, Space};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, Styled, Window, base,
    base::TestSupportExt as _, div,
};
use smallvec::SmallVec;

use crate::components::button::{Button, Slot};
use crate::components::motion::{openness, reveal, turn};

type OpenHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Collapsible {
    id: ElementId,
    open: bool,
    disabled: bool,
    trigger: Option<Button>,
    chevron: bool,
    gap: Option<Space>,
    on_open_change: Option<OpenHandler>,
    children: SmallVec<[AnyElement; 2]>,
    layout: LayoutStyle,
}

impl Collapsible {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            disabled: false,
            trigger: None,
            chevron: false,
            gap: None,
            on_open_change: None,
            children: SmallVec::new(),
            layout: LayoutStyle::default(),
        }
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    /// The trigger can't be used and the content stays as it is.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// The button that toggles the content. Its click handler is replaced by the toggle.
    pub fn trigger(mut self, button: Button) -> Self {
        self.trigger = Some(button);
        self
    }
    /// Puts a chevron at the end of the trigger that turns over as the content opens (200ms).
    pub fn chevron(mut self) -> Self {
        self.chevron = true;
        self
    }
    /// Space between the trigger and the content.
    pub fn gap(mut self, gap: Space) -> Self {
        self.gap = Some(gap);
        self
    }
    /// The id of the content, for tests.
    pub fn content_id(id: impl Into<ElementId>) -> ElementId {
        ElementId::NamedChild(std::sync::Arc::new(id.into()), "content".into())
    }
    /// Called with the requested state when the trigger is used.
    pub fn on_open_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl Layout for Collapsible {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = |part: &'static str| ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), part.into());
        let progress = openness(key("open"), self.open, window, cx);
        let mut root = base::Collapsible::new().open(progress > 0.).flex().flex_col();
        if let Some(gap) = self.gap.filter(|_| progress > 0.) {
            root = root.gap(gap.px());
        }
        let turned = turn(key("turn"), self.open, window, cx);
        if let Some(trigger) = self.trigger {
            let (open, handler) = (self.open, self.on_open_change.clone());
            let trigger = if self.disabled { trigger.disabled(true) } else { trigger };
            let trigger = if self.chevron { trigger.trailing(Slot::Disclosure(turned)) } else { trigger };
            // Like a reka-ui trigger's `data-state=open`, the button shows its open look while the content shows
            let trigger = trigger.selected(self.open);
            let trigger = trigger.on_click(move |_, window, cx| {
                if let Some(handler) = &handler {
                    handler(&!open, window, cx);
                }
            });
            root = root.child(div().flex().child(trigger));
        }
        let content = div()
            .id(Self::content_id(self.id.clone()))
            .test_support()
            .flex()
            .flex_col()
            .children(self.children)
            .into_any_element();
        if let Some(panel) = reveal(key("reveal"), progress, content) {
            root = root.content(panel);
        }
        self.layout.apply(root)
    }
}
