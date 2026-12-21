use std::path::Path;

use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window};

use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "avatar",
    title: "Avatar",
    group: Group::Display,
    description: "A person's or workspace's picture, with initials until it loads or when it fails.",
    build: |_, cx| cx.new(|_| AvatarPage).into(),
};

pub struct AvatarPage;

fn picture(name: &str) -> &'static Path {
    match name {
        "one" => Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/one.svg")),
        "two" => Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/two.svg")),
        _ => Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/missing.png")),
    }
}

impl Render for AvatarPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sections: Vec<Section> = Size::CONTROLS
            .map(|size| {
                Section::new(match size {
                    Size::Lg => "Size: lg",
                    Size::Md => "Size: md",
                    _ => "Size: sm",
                })
                .child(Avatar::new("Ada Lovelace").src(picture("one")).size(size))
                .child(Avatar::new("Ada Lovelace").size(size))
                .child(Avatar::new("workspace").square().size(size))
                .child(Avatar::new("Broken image").src(picture("missing")).size(size))
                .child(Avatar::icon(Icon::Users, "Unknown person").size(size))
            })
            .into_iter()
            .collect();
        sections.push(
            Section::new("Group")
                .description("Each avatar gets a cutout; on this surface, --avatar-cutout is set to layer-0.")
                .children(Size::CONTROLS.map(|size| {
                    AvatarGroup::new()
                        .size(size)
                        .overflow(4)
                        .cutout(Layer::L0)
                        .child(Avatar::new("Ada Lovelace").src(picture("one")))
                        .child(Avatar::new("Grace Hopper"))
                        .child(Avatar::new("Alan Turing").src(picture("two")))
                })),
        );
        page(&INFO, sections, window, cx)
    }
}
