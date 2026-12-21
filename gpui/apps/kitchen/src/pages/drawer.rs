use dokedu_ui::prelude::*;
use gpui_kit::{
    App, AppContext as _, ClickEvent, Context, Entity, IntoElement, ParentElement as _, Render, SharedString, Window,
};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "drawer",
    title: "Drawer",
    group: Group::Overlays,
    description: "A panel from the edge of the screen for details and longer forms.",
    build: |window, cx| cx.new(|cx| DrawerPage::new(window, cx)).into(),
};

/// Which drawer is open.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Open {
    Form,
    Left,
    Size(DrawerSize),
    Activity,
}

pub struct DrawerPage {
    open: Option<Open>,
    name: Entity<InputState>,
    description: Entity<InputState>,
}

impl DrawerPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // `KITCHEN_OPEN=drawer` (or `drawer-left`, `drawer-long`) starts with a drawer open, for screenshots
        let open = match std::env::var("KITCHEN_OPEN").as_deref() {
            Ok("drawer") => Some(Open::Form),
            Ok("drawer-left") => Some(Open::Left),
            Ok("drawer-long") => Some(Open::Activity),
            _ => None,
        };
        Self {
            open,
            name: cx.new(|cx| InputState::new(window, cx).default_value("Design team")),
            description: cx.new(|cx| InputState::new(window, cx)),
        }
    }
}

impl Render for DrawerPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity().downgrade();
        let set = move |open: Option<Open>| {
            let me = me.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                _ = me.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                });
            }
        };
        let show = |which: Open, _: &mut Context<Self>| set(Some(which));
        let close = |_: &mut Context<Self>| set(None);
        let open = self.open;
        let drawer = |id: SharedString, which: Open, cx: &mut Context<Self>| {
            Drawer::new(id, cx).open(open == Some(which)).on_open_change(cx.listener(|this, open: &bool, _, cx| {
                if !*open {
                    this.open = None;
                    cx.notify();
                }
            }))
        };
        let sections = vec![
            Section::new("Form")
                .child(Button::new("team-settings", "Team settings").on_click(show(Open::Form, cx)))
                .child(
                    drawer("form-drawer".into(), Open::Form, cx)
                        .title("Team settings")
                        .description("Changes apply to everyone on the team.")
                        .child(
                            Stack::column()
                                .gap(Space::S4)
                                .child(Field::new().label("Name").control(Input::new(&self.name)))
                                .child(
                                    Field::new()
                                        .label("Description")
                                        .description("Shown on the team page.")
                                        .control(Input::new(&self.description)),
                                ),
                        )
                        .footer(
                            Stack::row()
                                .gap(Space::S2)
                                .child(Button::new("form-cancel", "Cancel").on_click(close(cx)))
                                .child(Button::new("form-save", "Save").variant(Variant::Solid).on_click(close(cx))),
                        ),
                ),
            Section::new("Sides")
                .child(Button::new("from-left", "From the left").on_click(show(Open::Left, cx)))
                .child(
                    drawer("left-drawer".into(), Open::Left, cx)
                        .side(DrawerSide::Left)
                        .size(DrawerSize::Sm)
                        .title("Workspaces")
                        .child(Text::new("Without a footer, the body runs to the bottom.").color(Fg::Subtle)),
                ),
            Section::new("Sizes")
                .children(DrawerSize::ALL.map(|size| {
                    Button::new(SharedString::from(format!("size-{}", size.name())), format!("Size {}", size.name()))
                        .on_click(show(Open::Size(size), cx))
                }))
                .children(DrawerSize::ALL.map(|size| {
                    drawer(SharedString::from(format!("size-{}-drawer", size.name())), Open::Size(size), cx)
                        .size(size)
                        .title(format!("Size {}", size.name()))
                        .child(Text::new("The panel shrinks to fit small screens.").color(Fg::Subtle))
                })),
            Section::new("Long content")
                .description("The body scrolls; the footer stays at the bottom.")
                .child(Button::new("activity", "Activity").on_click(show(Open::Activity, cx)))
                .child(
                    drawer("activity-drawer".into(), Open::Activity, cx)
                        .title("Activity")
                        .description("Everything that happened in the workspace this week.")
                        .children(
                            (1..=40)
                                .map(|n| Text::new(format!("Someone on the team updated file {n}.")).color(Fg::Subtle)),
                        )
                        .footer_leading(Button::new("export", "Export").variant(Variant::Link))
                        .footer(Button::new("activity-close", "Close").on_click(close(cx))),
                ),
        ];
        page(&INFO, sections, window, cx)
    }
}
