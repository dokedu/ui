//! Roving focus for rows of options (tabs, pill items, segmented controls): one Tab stop for the row, arrow
//! keys move between the enabled items, Home and End jump to the ends.

use std::rc::Rc;

use gpui_kit::{App, ElementId, FocusHandle, KeyDownEvent, Window};

/// One focus handle per item, kept across frames. Only the selected item (or the first enabled one) is a
/// Tab stop, so Tab enters and leaves the row in one step.
pub(crate) fn handles(
    id: &ElementId,
    enabled: &[bool],
    selected: usize,
    window: &mut Window,
    cx: &mut App,
) -> Vec<FocusHandle> {
    let stop =
        if enabled.get(selected).copied().unwrap_or(false) { Some(selected) } else { enabled.iter().position(|e| *e) };
    (0..enabled.len())
        .map(|ix| {
            window
                .use_keyed_state(ElementId::NamedChild(id.clone().into(), format!("focus-{ix}").into()), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone()
                .tab_stop(stop == Some(ix))
        })
        .collect()
}

/// The item an arrow key moves to from `from`, skipping disabled items and wrapping around.
pub(crate) fn step(enabled: &[bool], from: usize, key: &str) -> Option<usize> {
    let n = enabled.len();
    if n == 0 {
        return None;
    }
    let forward = |start: usize| (0..n).map(|k| (start + k) % n).find(|&i| enabled[i]);
    let backward = |start: usize| (0..n).map(|k| (start + n - k) % n).find(|&i| enabled[i]);
    match key {
        "right" | "down" => forward(from + 1),
        "left" | "up" => backward(from + n - 1),
        "home" => forward(0),
        "end" => backward(n - 1),
        _ => None,
    }
}

pub(crate) type Activate = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A key handler for the row's container: moves focus between items and, with `activate`, selects the
/// item focus lands on (tabs switch on focus; segmented controls wait for Enter or Space).
pub(crate) fn on_key(
    handles: Vec<FocusHandle>,
    enabled: Vec<bool>,
    activate: Option<Activate>,
) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        let Some(from) = handles.iter().position(|h| h.is_focused(window)) else { return };
        let Some(to) = step(&enabled, from, event.keystroke.key.as_str()) else { return };
        cx.stop_propagation();
        handles[to].focus(window, cx);
        if let Some(activate) = &activate {
            activate(&to, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn arrows_skip_disabled_items_and_wrap() {
        let enabled = [true, false, true, true];
        assert_eq!(step(&enabled, 0, "right"), Some(2));
        assert_eq!(step(&enabled, 3, "right"), Some(0));
        assert_eq!(step(&enabled, 0, "left"), Some(3));
        assert_eq!(step(&enabled, 2, "left"), Some(0));
        assert_eq!(step(&enabled, 2, "home"), Some(0));
        assert_eq!(step(&enabled, 0, "end"), Some(3));
        assert_eq!(step(&enabled, 0, "a"), None);
    }
}
