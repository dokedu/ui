//! Picks exactly one of a few options, like a view mode or a period. The choice can't be cleared. Drawn as
//! a `Pill`; arrow keys move between options, Enter or Space picks one.
//!
//! ```ignore
//! Segmented::new("theme")
//!     .item(SegmentedItem::icon(Icon::Monitor, "Auto"))
//!     .item(SegmentedItem::icon(Icon::Sun, "Light"))
//!     .item(SegmentedItem::label("Dark").leading(Icon::Moon))
//!     .selected(self.theme)
//!     .on_change(cx.listener(|this, ix: &usize, _, cx| { this.theme = *ix; cx.notify() }))
//! ```

use foundation::{Layout, LayoutStyle};
use gpui_kit::{App, ElementId, IntoElement, RenderOnce, Window};

use crate::components::pill::{ChangeHandler, Pill, PillItem};
use crate::tokens::Size;

/// An option in a `Segmented` control: the same item a `Pill` holds.
pub type SegmentedItem = PillItem;

#[derive(IntoElement)]
pub struct Segmented {
    id: ElementId,
    items: Vec<SegmentedItem>,
    selected: usize,
    animated: bool,
    motion: Option<std::rc::Rc<dyn Fn()>>,
    measure: Option<super::pill::MeasureItem>,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler>,
    layout: LayoutStyle,
}

impl Segmented {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selected: 0,
            animated: true,
            motion: None,
            measure: None,
            size: Size::Md,
            disabled: false,
            on_change: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn item(mut self, item: SegmentedItem) -> Self {
        self.items.push(item);
        self
    }
    /// Slide the selection between items. Reduced motion always switches immediately.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
    /// Request another frame from the native host only while the indicator moves.
    pub fn on_animation_frame(mut self, request: impl Fn() + 'static) -> Self {
        self.motion = Some(std::rc::Rc::new(request));
        self
    }
    /// Mirror the actual button bounds for native input and accessibility.
    pub fn on_item_bounds(mut self, measure: impl Fn(usize, gpui_kit::Bounds<gpui_kit::Pixels>) + 'static) -> Self {
        self.measure = Some(std::rc::Rc::new(measure));
        self
    }
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }
    /// `Md` or `Sm`.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
    /// Disables every option.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(std::rc::Rc::new(handler));
        self
    }
}

impl Layout for Segmented {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Segmented {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut pill = Pill::new(self.id)
            .items(self.items)
            .selected(self.selected)
            .animated(self.animated)
            .host_callbacks(self.motion, self.measure)
            .size(self.size)
            .disabled(self.disabled)
            .on_change_rc(self.on_change);
        *pill.layout_style() = self.layout;
        pill
    }
}
