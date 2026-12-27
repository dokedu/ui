use super::{Button, DateState, Variant, wrapped_text::label};
use crate::{
    theme::colors,
    tokens::{Radius, Size, TextSize},
};
use foundation::{Layout, LayoutStyle, halo};
use gpui_kit::{
    App, Entity, FocusHandle, FontFeatures, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window, base, base::TestSupportExt as _, div,
    prelude::FluentBuilder as _, px,
};

use super::{ChevronDirection, Date, ToSpan};
/// A six-week grid. A range state enables two-click selection and hover preview.
#[derive(IntoElement)]
pub struct Calendar {
    id: SharedString,
    state: Entity<DateState>,
    disabled: bool,
    focus: Option<FocusHandle>,
    layout: LayoutStyle,
}
impl Calendar {
    pub fn new(id: impl Into<SharedString>, state: &Entity<DateState>) -> Self {
        Self { id: id.into(), state: state.clone(), disabled: false, focus: None, layout: LayoutStyle::default() }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub(super) fn focus(mut self, focus: FocusHandle) -> Self {
        self.focus = Some(focus);
        self
    }
}
impl Layout for Calendar {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}
fn month_name(day: Date, german: bool) -> String {
    if german {
        [
            "Januar",
            "Februar",
            "März",
            "April",
            "Mai",
            "Juni",
            "Juli",
            "August",
            "September",
            "Oktober",
            "November",
            "Dezember",
        ][day.month() as usize - 1]
            .into()
    } else {
        day.strftime("%B").to_string()
    }
}
impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let s = *self.state.read(cx);
        let focus = self
            .focus
            .unwrap_or_else(|| {
                window
                    .use_keyed_state(SharedString::from(format!("{}-focus", self.id)), cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            })
            .tab_stop(!self.disabled);
        let keyboard = focus.is_focused(window) && window.last_input_was_keyboard();
        let arrow = |next: bool| {
            let state = self.state.clone();
            let target = s.adjacent(if next { 1 } else { -1 });
            let (id, dir, title) = if next {
                ("next", ChevronDirection::Right, "Next month")
            } else {
                ("prev", ChevronDirection::Left, "Previous month")
            };
            Button::icon(SharedString::from(format!("{}-{id}", self.id)), dir, title)
                .variant(Variant::Ghost)
                .size(Size::Sm)
                .w(px(32.))
                .disabled(self.disabled || target.is_none())
                .on_click(move |_, window, cx| {
                    if let Some(month) = target {
                        state.update(cx, |s, cx| {
                            s.month = month;
                            s.cursor = s.start.filter(|d| d.first_of_month() == month).unwrap_or(month);
                            s.preview = None;
                            cx.notify();
                        });
                        window.refresh();
                    }
                })
        };
        let last = s.month + i32::from(s.two).months();
        let mut title = month_name(s.month, s.german);
        if s.two {
            if s.month.year() != last.year() {
                title.push_str(&format!(" {}", s.month.year()));
            }
            title.push_str(&format!(" - {}", month_name(last, s.german)));
        }
        title.push_str(&format!(" {}", last.year()));
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .mb(px(8.))
            .child(arrow(false))
            .child(div().text_color(c.fg_strong).font_weight(FontWeight::MEDIUM).child(label(title.into(), false)))
            .child(arrow(true));
        let state = self.state.clone();
        let mut grids = div().id(self.id.clone()).test_support().flex().gap(px(16.)).when(!self.disabled, |g| {
            g.track_focus(&focus).on_key_down(move |e, window, cx| {
                let key = e.keystroke.key.as_str();
                state.update(cx, |s, cx| {
                    if matches!(key, "enter" | "space") {
                        s.choose(s.cursor);
                    } else if !s.navigate(key, e.keystroke.modifiers.shift) {
                        return;
                    }
                    cx.stop_propagation();
                    cx.notify();
                    window.refresh();
                });
            })
        });
        let names = if s.german {
            ["So", "Mo", "Di", "Mi", "Do", "Fr", "Sa"]
        } else {
            ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
        };
        let band = s.band();
        for offset in 0..=i32::from(s.two) {
            let month = s.month + offset.months();
            let skip = (month.weekday().to_sunday_zero_offset() - s.monday as i8).rem_euclid(7);
            let weekdays = TextSize::Xs.apply(div(), cx).flex().text_color(c.fg_subtle).children((0..7).map(|i| {
                div()
                    .flex()
                    .w(px(32.))
                    .h(px(28.))
                    .items_center()
                    .justify_center()
                    .child(label(names[(i + s.monday as usize) % 7].into(), false))
            }));
            let mut grid = div().flex().flex_col().gap(px(2.)).child(weekdays);
            for row in 0..6 {
                let mut week = div().flex();
                for col in 0..7 {
                    let Some(day) = month.checked_add((row * 7 + col - skip as i32).days()).ok() else {
                        week = week.child(div().size(px(32.)));
                        continue;
                    };
                    let outside = day.month() != month.month();
                    let unavailable = s.blocked(day);
                    let disabled = self.disabled || !s.in_bounds(day);
                    let selected = band.map_or(s.start == Some(day), |(a, b)| day == a || day == b);
                    let ink = if selected {
                        c.on_primary
                    } else if disabled || outside || unavailable {
                        c.fg_weak
                    } else if day == s.today {
                        c.accent.text
                    } else {
                        c.fg_strong
                    };
                    let mut cell = div().size(px(32.)).relative();
                    if !outside
                        && let Some((a, b)) = band
                        && (a..=b).contains(&day)
                    {
                        cell = cell
                            .bg(c.tint)
                            .when(day == a || col == 0, |x| x.rounded_l(Radius::Lg.px()))
                            .when(day == b || col == 6, |x| x.rounded_r(Radius::Lg.px()));
                    }
                    let id = SharedString::from(format!("{}-{offset}-{day}", self.id));
                    let state = self.state.clone();
                    let handle = focus.clone();
                    let mut button = base::Button::new(id.clone())
                        .focusable(false)
                        .tab_stop(false)
                        .accessibility_label(day.to_string())
                        .selected(selected)
                        .disabled(disabled || unavailable)
                        .flex()
                        .relative()
                        .size(px(32.))
                        .items_center()
                        .justify_center()
                        .rounded(Radius::Lg.px())
                        .text_color(ink)
                        .when(selected, |x| x.bg(c.primary))
                        .when(day == s.today, |x| x.font_weight(FontWeight::MEDIUM))
                        .when(disabled, |x| x.opacity(0.6))
                        .when(!disabled && !unavailable, |x| {
                            x.hover(move |x| x.bg(if selected { c.primary_strong } else { c.tint_subtle }))
                        })
                        .child(label(day.day().to_string().into(), false))
                        .on_click(move |_, window, cx| {
                            handle.focus(window, cx);
                            state.update(cx, |s, cx| {
                                s.choose(day);
                                cx.notify();
                            });
                            window.refresh();
                        });
                    if unavailable {
                        button = button
                            .child(div().absolute().h(px(1.)).w(px(if day.day() < 10 { 9. } else { 18. })).bg(ink));
                    }
                    if !outside && keyboard && day == s.cursor {
                        button = button.child(halo(Radius::Lg.px(), 0., 2., c.ring_strong));
                    }
                    cell = cell.child(button);
                    if !disabled && !unavailable && s.range && s.start.is_some() && s.end.is_none() {
                        let state = self.state.clone();
                        week = week.child(cell.id(SharedString::from(format!("{id}-preview"))).on_hover(
                            move |over, window, cx| {
                                state.update(cx, |s, cx| {
                                    if *over || s.preview == Some(day) {
                                        s.preview = over.then_some(day);
                                        cx.notify();
                                        window.refresh();
                                    }
                                });
                            },
                        ));
                    } else {
                        week = week.child(cell);
                    }
                }
                grid = grid.child(week);
            }
            grids = grids.child(grid);
        }
        self.layout.apply(
            TextSize::Sm
                .apply(div(), cx)
                .flex()
                .flex_col()
                .w(px(if s.two { 464. } else { 224. }))
                .font_features(FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])))
                .when(self.disabled, |x| x.opacity(0.4))
                .child(header)
                .child(grids),
        )
    }
}
