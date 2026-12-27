use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

pub const INFO: PageInfo = PageInfo {
    slug: "resize-handle",
    title: "Resize handle",
    description: "Drag a panel's edge to resize it.",
    group: Group::Components,
    build: |_, cx| cx.new(|_| Panels([px(240.), px(160.), px(240.)])).into(),
};
struct Panels([gpui_kit::Pixels; 3]);
impl Render for Panels {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = [
            (Section::example(), "resize-left", ResizeEdge::Right),
            (Section::new("Bottom panel"), "resize-bottom", ResizeEdge::Top),
            (Section::new("Right panel"), "resize-right", ResizeEdge::Left),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (section, id, edge))| {
            let size = self.0[i];
            let (container, panel, min, max) = match edge {
                ResizeEdge::Top => (Stack::column().justify(Justify::End), Stack::column().h(size), 64., 320.),
                _ => (
                    Stack::row().align(Align::Stretch).justify(if edge == ResizeEdge::Left {
                        Justify::End
                    } else {
                        Justify::Start
                    }),
                    Stack::column().w(size),
                    120.,
                    480.,
                ),
            };
            let handle = ResizeHandle::new(
                id,
                size,
                px(min),
                px(max),
                cx.listener(move |this, value, _, cx| {
                    this.0[i] = *value;
                    cx.notify()
                }),
            )
            .edge(edge)
            .bordered();
            section.frame(384.).child(
                Surface::layer(Layer::L1)
                    .size_full()
                    .child(container.size_full().child(panel.relative().flex_shrink_0().child(handle))),
            )
        })
        .collect();
        page(&INFO, sections, w, cx)
    }
}
