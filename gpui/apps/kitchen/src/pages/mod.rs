//! Every kitchen page. Add a page: create `pages/<slug>.rs` with an `INFO` constant and a view, then add
//! it to `ALL` below (order doesn't matter; the navigation sorts by group and title).

use crate::scaffold::{Group, PageInfo};

mod accordion;
mod alert_dialog;
mod avatar;
mod badge;
mod banner;
mod breadcrumb;
mod button;
mod button_group;
mod card;
mod checkbox;
mod collapsible;
mod colors;
mod combobox;
mod content_shell;
mod context_menu;
mod dialog;
mod drawer;
mod dropdown;
mod empty_state;
mod fields;
mod hover;
mod hover_card;
mod icons;
mod input;
mod kbd;
mod link;
mod list;
mod loader;
mod motion;
mod number_field;
mod overview;
mod pagination;
mod pill;
mod pin_input;
mod popover;
mod progress;
mod radio_group;
mod scroll_area;
mod secret_input;
mod segmented;
mod select;
mod separator;
mod shadows;
mod sidebar;
mod skeleton;
mod slider;
mod switch;
mod tabs;
mod tags_input;
mod textarea;
mod toast;
mod toggle;
mod tone_icon;
mod tooltip;
mod typography;

pub const ALL: &[&PageInfo] = &[
    &overview::INFO,
    &motion::INFO,
    &typography::INFO,
    &shadows::INFO,
    &icons::INFO,
    &button::INFO,
    &input::INFO,
    &dialog::INFO,
    &dropdown::INFO,
    &checkbox::INFO,
    &radio_group::INFO,
    &switch::INFO,
    &toggle::INFO,
    &slider::INFO,
    &textarea::INFO,
    &number_field::INFO,
    &pin_input::INFO,
    &secret_input::INFO,
    &tags_input::INFO,
    &select::INFO,
    &combobox::INFO,
    // Navigation and actions
    &tabs::INFO,
    &breadcrumb::INFO,
    &pagination::INFO,
    &sidebar::INFO,
    &pill::INFO,
    &segmented::INFO,
    &button_group::INFO,
    &hover::INFO,
    &link::INFO,
    &content_shell::INFO,
    &popover::INFO,
    &tooltip::INFO,
    &hover_card::INFO,
    &context_menu::INFO,
    &alert_dialog::INFO,
    &drawer::INFO,
    &toast::INFO,
    &tone_icon::INFO,
    &colors::INFO,
    &avatar::INFO,
    &kbd::INFO,
    &card::INFO,
    &list::INFO,
    &accordion::INFO,
    &collapsible::INFO,
    &scroll_area::INFO,
    &empty_state::INFO,
    &banner::INFO,
    &progress::INFO,
    &loader::INFO,
    &skeleton::INFO,
    &badge::INFO,
    &separator::INFO,
];

/// Foundations keep this order; other groups sort by title.
const FOUNDATIONS: &[&str] = &["colors", "typography", "motion", "shadows", "icons"];

/// Pages in navigation order: by group, then by title.
pub fn ordered() -> Vec<&'static PageInfo> {
    let mut pages: Vec<&'static PageInfo> = ALL.to_vec();
    pages.sort_by_key(|p| {
        let group = Group::ALL.iter().position(|g| *g == p.group).unwrap_or(usize::MAX);
        let foundation = FOUNDATIONS.iter().position(|s| *s == p.slug).unwrap_or(usize::MAX);
        (group, foundation, p.title)
    });
    pages
}

pub fn find(slug: &str) -> &'static PageInfo {
    ALL.iter().find(|p| p.slug == slug).copied().unwrap_or(ALL[0])
}

/// A page's source file, for "View code". Every page module must be listed here.
pub fn source(slug: &str) -> &'static str {
    match slug.replace('-', "_").as_str() {
        "accordion" => include_str!("accordion.rs"),
        "alert_dialog" => include_str!("alert_dialog.rs"),
        "avatar" => include_str!("avatar.rs"),
        "badge" => include_str!("badge.rs"),
        "banner" => include_str!("banner.rs"),
        "breadcrumb" => include_str!("breadcrumb.rs"),
        "button" => include_str!("button.rs"),
        "button_group" => include_str!("button_group.rs"),
        "card" => include_str!("card.rs"),
        "checkbox" => include_str!("checkbox.rs"),
        "collapsible" => include_str!("collapsible.rs"),
        "colors" => include_str!("colors.rs"),
        "combobox" => include_str!("combobox.rs"),
        "content_shell" => include_str!("content_shell.rs"),
        "context_menu" => include_str!("context_menu.rs"),
        "dialog" => include_str!("dialog.rs"),
        "drawer" => include_str!("drawer.rs"),
        "dropdown" => include_str!("dropdown.rs"),
        "empty_state" => include_str!("empty_state.rs"),
        "hover" => include_str!("hover.rs"),
        "hover_card" => include_str!("hover_card.rs"),
        "icons" => include_str!("icons.rs"),
        "input" => include_str!("input.rs"),
        "kbd" => include_str!("kbd.rs"),
        "link" => include_str!("link.rs"),
        "list" => include_str!("list.rs"),
        "loader" => include_str!("loader.rs"),
        "motion" => include_str!("motion.rs"),
        "number_field" => include_str!("number_field.rs"),
        "overview" => include_str!("overview.rs"),
        "pagination" => include_str!("pagination.rs"),
        "pill" => include_str!("pill.rs"),
        "pin_input" => include_str!("pin_input.rs"),
        "popover" => include_str!("popover.rs"),
        "progress" => include_str!("progress.rs"),
        "radio_group" => include_str!("radio_group.rs"),
        "scroll_area" => include_str!("scroll_area.rs"),
        "secret_input" => include_str!("secret_input.rs"),
        "segmented" => include_str!("segmented.rs"),
        "select" => include_str!("select.rs"),
        "separator" => include_str!("separator.rs"),
        "shadows" => include_str!("shadows.rs"),
        "sidebar" => include_str!("sidebar.rs"),
        "skeleton" => include_str!("skeleton.rs"),
        "slider" => include_str!("slider.rs"),
        "switch" => include_str!("switch.rs"),
        "tabs" => include_str!("tabs.rs"),
        "tags_input" => include_str!("tags_input.rs"),
        "textarea" => include_str!("textarea.rs"),
        "tone_icon" => include_str!("tone_icon.rs"),
        "toast" => include_str!("toast.rs"),
        "toggle" => include_str!("toggle.rs"),
        "tooltip" => include_str!("tooltip.rs"),
        "typography" => include_str!("typography.rs"),
        _ => "",
    }
}

#[test]
fn every_page_has_a_unique_route_and_viewable_source() {
    let mut routes = std::collections::HashSet::new();
    for page in ALL {
        assert!(routes.insert(page.slug), "duplicate route: {}", page.slug);
        assert!(!source(page.slug).is_empty(), "missing source: {}", page.slug);
    }
}
