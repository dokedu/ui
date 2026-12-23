//! How far a task has come, on gpui-base's Progress. Without a value the end isn't known yet, and the bar
//! pulses. Give it a label that names the task.
//!
//! ```ignore
//! Progress::new("upload").value(40.).label("Uploading files")
//! Progress::new("export").label("Preparing export")           // indeterminate
//! Progress::new("quota").value(9.).max(10.).tone(Tone::Danger).size(Size::Sm)
//! ```

use std::time::Duration;

use foundation::{Layout, LayoutStyle};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled, Window,
    base, base::TestSupportExt as _, div, px, relative,
};

use crate::components::motion::pulse;
use crate::theme::colors;
use crate::tokens::{Radius, Size, Tone};

#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    value: Option<f32>,
    max: f32,
    tone: Tone,
    size: Size,
    label: Option<SharedString>,
    layout: LayoutStyle,
}

impl Progress {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            max: 100.,
            tone: Tone::Neutral,
            size: Size::Md,
            label: None,
            layout: LayoutStyle::default(),
        }
    }
    /// How much is done, out of `max` (100 unless set). Leave it out while the end isn't known.
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }
    /// Back to indeterminate.
    pub fn indeterminate(mut self) -> Self {
        self.value = None;
        self
    }
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Bar height: `Lg` 8px, `Md` 6px, `Sm` 4px.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
    /// Names the task for screen readers.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The fill's id, `<id>-indicator`, for tests.
    pub fn indicator_id(id: impl Into<ElementId>) -> ElementId {
        ElementId::NamedChild(std::sync::Arc::new(id.into()), "indicator".into())
    }
}

impl Layout for Progress {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Progress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let t = c.tone(self.tone);
        let height = match self.size {
            Size::Lg => px(8.),
            Size::Md => px(6.),
            Size::Sm | Size::Inline => px(4.),
        };
        let percent = self.value.map(|v| if self.max > 0. { (v / self.max * 100.).clamp(0., 100.) } else { 0. });
        // The fill eases to a new value over 300ms, like Dokedu's `transition-transform duration-300 ease-out`
        let shown = base::transition(
            ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), "fill".into()),
            percent.unwrap_or(100.),
            base::Transition::new(Duration::from_millis(300)).easing(crate::components::motion::ease_out()),
            window,
            cx,
        );

        let fill = div()
            .id(Self::indicator_id(self.id.clone()))
            .test_support()
            .h_full()
            .w(relative(shown / 100.))
            .rounded(Radius::Full.px())
            .bg(t.solid);
        let fill = match percent {
            Some(_) => fill.into_any_element(),
            None => pulse(ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), "pulse".into()), fill, 0.6, cx),
        };

        let mut root = base::Progress::new(self.id)
            .value(percent.unwrap_or(0.))
            .indeterminate(percent.is_none())
            .w_full()
            .h(height)
            .flex()
            .overflow_hidden()
            .rounded(Radius::Full.px())
            .bg(c.tint)
            .child(fill);
        if let Some(label) = self.label {
            root = root.accessibility_label(label);
        }
        self.layout.apply(root)
    }
}
