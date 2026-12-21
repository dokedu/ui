use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "context-menu",
    title: "Context menu",
    group: Group::Overlays,
    description: "A menu of actions on right-click. Items match the dropdown's.",
    build: |_, cx| cx.new(|_| ContextMenuPage).into(),
};

pub struct ContextMenuPage;

impl Render for ContextMenuPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let area = |height: f32, label: &'static str, color: Fg| {
            Surface::layer(Layer::L1)
                .dashed()
                .radius(Radius::Lg)
                .w_full()
                .h(px(height))
                .align(Align::Center)
                .justify(Justify::Center)
                .child(Text::new(label).color(color))
        };
        let menu = ContextMenu::new("team-menu", area(128., "Right-click here", Fg::Subtle))
            .w_full()
            .label("Team")
            .item(MenuItem::new("rename", "Rename").leading(Icon::Settings))
            .item(MenuItem::new("copy-link", "Copy link").leading(Icon::Link).shortcut("⌘L"))
            .item(MenuItem::new("archive", "Archive").disabled(true))
            .separator()
            .item(MenuItem::new("delete", "Delete").leading(Icon::Trash).tone(Tone::Danger));
        // `KITCHEN_OPEN=context-menu` starts with the menu open, for screenshots
        let menu = if std::env::var("KITCHEN_OPEN").as_deref() == Ok("context-menu") { menu.open(true) } else { menu };
        let sections = vec![
            Section::new("Basic").child(menu),
            // Dokedu: "The browser's own menu shows instead." A desktop window has no menu of its own to show
            Section::new("Disabled").description("Right-clicking does nothing.").child(
                ContextMenu::new("disabled-menu", area(80., "No menu here", Fg::Weak))
                    .w_full()
                    .disabled(true)
                    .item(MenuItem::new("never", "Never shown")),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
