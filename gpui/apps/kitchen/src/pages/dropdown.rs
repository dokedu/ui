use dokedu_ui::prelude::*;
use gpui_kit::{App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, Navigator, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "dropdown",
    title: "Dropdown",
    group: Group::Overlays,
    description: "A menu of actions behind a button.",
    build: |_, cx| cx.new(|_| DropdownPage { columns: [true, true, false] }).into(),
};

pub struct DropdownPage {
    columns: [bool; 3],
}

/// A menu item that goes to another kitchen page.
fn go_to(slug: &'static str) -> impl Fn(&mut Window, &mut App) + 'static {
    move |_, cx| {
        if let Some(kitchen) = cx.try_global::<Navigator>().map(|n| n.0.clone()) {
            _ = kitchen.update(cx, |kitchen, cx| kitchen.go_to(slug, cx));
        }
    }
}

impl Render for DropdownPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // `KITCHEN_OPEN=dropdown` (or `dropdown-columns`, `dropdown-icon`) starts with a menu open, for screenshots
        let open = std::env::var("KITCHEN_OPEN").unwrap_or_default();
        let mut columns = Dropdown::new("columns-menu", Button::new("columns", "Columns").leading(Icon::Columns3))
            .default_open(open == "dropdown-columns")
            .label("Show columns")
            .item(MenuItem::new("column-name", "Name").checked(true).disabled(true));
        for (i, label) in ["Role", "Status", "Joined"].into_iter().enumerate() {
            let page = cx.entity().downgrade();
            columns = columns.item(MenuItem::new(label, label).checked(self.columns[i]).keep_open().on_select(
                move |_, cx| {
                    _ = page.update(cx, |this, cx| {
                        this.columns[i] = !this.columns[i];
                        cx.notify();
                    });
                },
            ));
        }
        let sections = vec![
            Section::example().child(
                Dropdown::new(
                    "options-menu",
                    Button::new("options-trigger", "Options").trailing(ChevronDirection::Down),
                )
                .default_open(open == "dropdown")
                .label("Workspace")
                .item(MenuItem::new("rename", "Rename").leading(Icon::Settings))
                .item(
                    MenuItem::new("invite", "Invite people")
                        .leading(Icon::Users)
                        .trailing(Kbd::new(["mod", "i"]).size(Size::Sm)),
                )
                .item(MenuItem::new("archive", "Archive").leading(Icon::Archive).disabled(true))
                .separator()
                .item(MenuItem::new("delete", "Delete").leading(Icon::Trash).tone(Tone::Danger)),
            ),
            Section::new("Checkbox items").child(columns),
            Section::new("Icon trigger").child(
                Dropdown::new(
                    "more-menu",
                    Button::icon("more-trigger", Icon::MoreHorizontal, "More").variant(Variant::Ghost).size(Size::Sm),
                )
                .default_open(open == "dropdown-icon")
                .align_end()
                .item(MenuItem::new("go-button", "Go to Button").on_select(go_to("button")))
                .item(MenuItem::new("go-input", "Go to Input").on_select(go_to("input"))),
            ),
        ];
        page(&INFO, sections, window, cx)
    }
}
