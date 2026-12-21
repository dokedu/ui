//! Register each kitchen page once. The route test checks the Vue kitchen for drift.
use crate::scaffold::{Group, PageInfo};
mod fields;
macro_rules! pages {
    ($($name:ident),* $(,)?) => {
        $(mod $name;)*
        pub const ALL: &[&PageInfo] = &[$(&$name::INFO),*];
    };
}
pages! {
 app_shell, resize_handle, settings,
    accordion,
    alert_dialog,
    avatar,
    badge,
    banner,
    breadcrumb,
    button,
    button_group,
    calendar,
    card,
    checkbox,
    code,
    collapsible,
    colors,
    combobox,
    command,
    content_shell,
    context_menu,
    date_field,
    date_picker,
    date_range_field,
    date_range_picker,
    date_time_picker,
    dialog,
    drawer,
    dropdown,
    empty_state,
    hover,
    hover_card,
    icons,
    input,
    input_otp,
    kbd,
    link,
    list,
    loader,
    number_field,
    overview,
    pagination,
    popover,
    progress,
    radio_group,
    range_calendar,
    scroll_area,
    segmented,
    select,
    separator,
    shadows,
    sidebar,
    skeleton,
    slider,
    switch,
    table,
    tabs,
    tags_input,
    textarea,
    time_field,
    toast,
    toggle,
    tone_icon,
    tooltip,
    typography,
}

/// Foundations keep this order; other groups sort by title.
const FOUNDATIONS: &[&str] = &["colors", "typography", "shadows", "icons"];

/// Pages in navigation order: by group, then by title.
pub fn ordered() -> Vec<&'static PageInfo> {
    let mut pages: Vec<&'static PageInfo> = ALL.to_vec();
    pages.sort_by_key(|p| {
        let group = Group::ALL.iter().position(|g| *g == p.group).unwrap_or(usize::MAX);
        let order: &[&str] =
            if p.group == Group::Layout { &["app-shell", "content-shell", "sidebar", "settings"] } else { FOUNDATIONS };
        let foundation = order.iter().position(|s| *s == p.slug).unwrap_or(usize::MAX);
        (group, foundation, p.title)
    });
    pages
}

pub fn find(slug: &str) -> &'static PageInfo {
    ALL.iter().find(|p| p.slug == slug).copied().unwrap_or(ALL[0])
}

#[test]
fn routes_match_the_vue_kitchen() {
    use std::collections::BTreeSet;
    let pages = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../playground/app/pages");
    let expected = std::fs::read_dir(pages)
        .unwrap()
        .filter_map(|file| {
            let path = file.unwrap().path();
            if path.extension()?.to_str()? != "vue" {
                return None;
            }
            let slug = path.file_stem()?.to_str()?;
            Some(if slug == "index" { "overview".to_string() } else { slug.to_string() })
        })
        .collect::<BTreeSet<_>>();
    let actual = ALL.iter().map(|p| p.slug.to_string()).collect::<BTreeSet<_>>();
    assert_eq!(actual.len(), ALL.len(), "duplicate page route");
    assert_eq!(expected, actual);
}
