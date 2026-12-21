//! Headless tests for the foundations brought to parity with Dokedu: text leading, outlined
//! surfaces taking layout space like a CSS border, scale strips and icon tiles that report copies, rows that
//! report hover, and the glyph list behind the icons page.

use dokedu_ui::prelude::*;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, IntoElement, ParentElement as _, Render, TestAppContext, Window, WindowBounds,
    WindowOptions, point, px, size,
};

#[derive(Default)]
struct Harness {
    copied_steps: Vec<u8>,
    tile_clicks: usize,
    hovered: Option<bool>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Screen::new().child(
            Stack::column()
                .w(px(600.))
                .child(
                    Stack::row()
                        .child(Stack::row().id("normal-width").child(Text::new("Dokedu UI").size(TextSize::X3l)))
                        .child(Stack::row().id("tight-width").child(Text::new("Dokedu UI").size(TextSize::X3l).tight()))
                        .child(Stack::row().id("after-width").child(Text::new("Dokedu UI").size(TextSize::X3l))),
                )
                .child(Stack::column().id("auto").child(Text::new("Auto")))
                .child(Stack::column().id("relaxed").child(Text::new("Relaxed").leading(Leading::Relaxed)))
                .child(
                    Stack::column().id("tight").child(Text::new("Tight").size(TextSize::X3l).leading(Leading::Tight)),
                )
                .child(Stack::row().id("prose").child(Text::new("Body text is 14px ").code("text-sm").append(".")))
                .child(
                    Surface::layer(Layer::L1)
                        .id("panel")
                        .outlined()
                        .child(Stack::column().id("panel-content").h(px(10.))),
                )
                .child(ScaleStrip::new(Scale::Blue).w(px(480.)).on_copy(cx.listener(|this, step: &u8, _, cx| {
                    this.copied_steps.push(*step);
                    cx.notify();
                })))
                .child(Stack::row().child(
                    IconTile::new("tile-bell", Glyph::Icon(Icon::Bell)).selected(self.tile_clicks > 0).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.tile_clicks += 1;
                            cx.notify();
                        }),
                    ),
                ))
                .child(
                    Stack::row()
                        .h(px(40.))
                        .on_hover(
                            "row",
                            cx.listener(|this, over: &bool, _, cx| {
                                this.hovered = Some(*over);
                                cx.notify();
                            }),
                        )
                        .child(Text::new("Hover me")),
                ),
        )
    }
}

fn open(cx: &mut TestAppContext) -> (gpui_kit::AnyWindowHandle, gpui_kit::Entity<Harness>) {
    support::open(cx, |cx| {
        dokedu_ui::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(640.), px(800.))))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Harness::default()))
    })
}

#[gpui_kit::test]
fn tracking_changes_width_without_mutating_the_cached_line(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, w, cx| {
        w.render_frame(cx);
        let width = |id: &'static str| w.find(id).bounds().size.width;
        assert_eq!(width("normal-width"), width("after-width"));
        let difference = width("normal-width") - width("tight-width");
        assert!((difference - px(6.75)).abs() <= px(1.), "{difference:?}");
    })
    .unwrap();
}

#[gpui_kit::test]
fn leading_sets_the_line_height(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("auto").bounds().size.height, px(20.), "Sm keeps the scale's 20px line");
        // Tailwind's leading-relaxed: 14px × 1.625
        let relaxed = window.find("relaxed").bounds().size.height;
        assert!((relaxed - px(22.75)).abs() < px(0.5), "relaxed: {relaxed:?}");
        // A paragraph with inline code lays out as one line of text
        assert_eq!(window.find("prose").bounds().size.height, px(20.));
        // leading-tight on 30px text: 37.5px
        let tight = window.find("tight").bounds().size.height;
        assert!((tight - px(37.5)).abs() < px(0.5), "tight: {tight:?}");
    })
    .unwrap();
}

#[gpui_kit::test]
fn outlined_surface_insets_content_like_a_border(cx: &mut TestAppContext) {
    let (window, _) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let panel = window.find("panel").bounds();
        let content = window.find("panel-content").bounds();
        assert_eq!(content.origin.x - panel.origin.x, px(1.), "the 1px border takes space");
        assert_eq!(content.origin.y - panel.origin.y, px(1.));
        assert_eq!(panel.size.height, px(12.), "10px of content plus a border on each side");
    })
    .unwrap();
}

#[gpui_kit::test]
fn scale_strip_reports_the_clicked_step(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        for step in 1..=12 {
            assert!(window.try_find(ScaleStrip::step_id(Scale::Blue, step)).is_some(), "step {step} is a button");
        }
        let one = window.find(ScaleStrip::step_id(Scale::Blue, 1)).bounds();
        let twelve = window.find(ScaleStrip::step_id(Scale::Blue, 12)).bounds();
        assert_eq!(one.size.height, px(40.), "swatches are 40px tall");
        assert_eq!(one.size.width, twelve.size.width, "steps share the width");
        window.click(ScaleStrip::step_id(Scale::Blue, 9), cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.copied_steps, vec![9]));
}

#[gpui_kit::test]
fn icon_tile_is_a_56px_button(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("tile-bell").bounds().size, size(px(56.), px(56.)));
        window.click("tile-bell", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.tile_clicks, 1));
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("tile-bell").focused(), Some(true));
        window.press("enter", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.tile_clicks, 2));
}

#[gpui_kit::test]
fn stack_reports_hover(cx: &mut TestAppContext) {
    let (window, harness) = open(cx);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.hover("row", cx);
    })
    .unwrap();
    harness.read_with(cx, |h, _| assert_eq!(h.hovered, Some(true)));
}

#[test]
fn glyphs_sort_like_tags_and_filter_by_name() {
    let all = Glyph::all();
    assert_eq!(all.len(), Icon::ALL.len() + 9, "every icon, five chevrons and four carets");
    let codes: Vec<String> = all.iter().map(|g| g.code()).collect();
    let mut sorted = codes.clone();
    sorted.sort();
    assert_eq!(codes, sorted, "sorted by code, carets before chevrons before icons");
    assert!(codes[0].starts_with("Caret::"));
    assert!(Glyph::Icon(Icon::ArrowLeft).matches("arrow-left"), "file names match");
    assert!(Glyph::Icon(Icon::ArrowLeft).matches("ArrowLeft"), "codes match, ignoring case");
    assert!(Glyph::Chevron(ChevronDirection::Down).matches("chevron"));
    assert!(!Glyph::Icon(Icon::Bell).matches("arrow"));
    assert!(Glyph::Icon(Icon::Bell).matches("  "), "an empty search keeps everything");
}

#[test]
fn materials_stack_on_the_shadow_scale() {
    assert_eq!(Material::Base.shadow(), None, "base is the edge alone");
    for material in [Material::Small, Material::Medium, Material::Large] {
        assert_eq!(material.shadow(), Some(Shadow::Sm));
    }
    for material in [Material::Tooltip, Material::Menu] {
        assert_eq!(material.shadow(), Some(Shadow::Lg));
    }
    for material in [Material::Modal, Material::Fullscreen] {
        assert_eq!(material.shadow(), Some(Shadow::Xl));
    }
}

mod support;

#[test]
fn gallery_uses_public_tags_once_in_dokedu_order() {
    let icons = GalleryIcon::all();
    assert_eq!(icons.len(), 2078);
    assert_eq!(icons.iter().map(|i| i.tag).collect::<std::collections::HashSet<_>>().len(), icons.len());
    assert_eq!(icons.chunk_by(|a, b| a.category == b.category).count(), 20);
    assert_eq!(icons[0].tag, "d-icon-alert-circle");
    assert!(icons.iter().all(|i| i.svg().starts_with("<svg") && i.name != "star-filled"));
    let down = icons.iter().find(|i| i.tag == "d-caret-down").unwrap();
    assert_eq!(down.label(), "caret-down");
    assert_eq!(down.glyph, Glyph::Caret(ChevronDirection::Down));
    assert_eq!(icons.iter().filter(|i| i.tag.starts_with("d-chevron-")).count(), 7);
}

#[test]
fn gallery_search_ranks_names_aliases_and_normalized_keywords() {
    assert_eq!(GalleryIcon::search("  ARROW   LEFT ")[0].name, "arrow-left");
    assert_eq!(GalleryIcon::search("square arrow down enter")[0].name, "download");
    assert!(GalleryIcon::search("magnifying glass").iter().any(|i| i.name == "search"));
    assert!(GalleryIcon::search("no-such-icon-zzz").is_empty());
    assert_eq!(GalleryIcon::search("  ").len(), 2078);
}

#[test]
fn scale_variables_use_dokedu_names() {
    assert_eq!(Scale::GrayAlpha.variable(12), "--radix-gray-a12");
    assert_eq!(Scale::Blue.variable(9), "--radix-blue-9");
}
