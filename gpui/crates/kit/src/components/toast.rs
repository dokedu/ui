//! Short notifications. Show one from anywhere with `toast(...)`; they appear in a `ToastViewport`, which
//! the app renders once, at the end of its root view.
//!
//! A toast has a title, an optional description, a tone (shown as an icon), an optional action and a close
//! button. It closes after its duration (5 seconds by default, paused while the pointer is over the toasts
//! or they have focus), from the close button, the action, Escape or a swipe to the right.
//!
//! F8 moves focus to the newest toast, which also fans out a stack; Tab moves between them, Escape closes
//! the focused one.
//!
//! Ordering, timeouts and exit timing come from `gpui-base`'s ToastManager, the collapsed pile that fans
//! out on hover from its ToastStack. The kit adds the toast surface and the global `toast()` entry point.
//!
//! ```ignore
//! // Once, in the root view:
//! Screen::new().child(...).child(ToastViewport::new())
//! // Anywhere with an `App`:
//! toast(Toast::new("Invite sent").description("We emailed the team.").tone(Tone::Success), cx);
//! toast(Toast::new("File moved to trash").action("Undo", |_, cx| ...), cx);
//! dismiss_all_toasts(cx);
//! ```

use crate::typography::BodyText as _;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use foundation::{Layout, LayoutStyle};
use gpui_kit::base::{ElementExt as _, TestSupportExt as _};
use gpui_kit::{
    Anchor, Animation, AnimationExt as _, App, ElementId, FocusHandle, Global, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement as _, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Subscription, Task, Window, anchored, base, deferred, div, point,
    prelude::*, px,
};

use crate::components::button::{Button, Variant};
use crate::components::icon::{Icon, icon_svg};
use crate::components::overlay::{POP_IN, POP_OUT, ease_in, ease_out};
use crate::components::wrapped_text::WrappedText;
use crate::theme::colors;
use crate::tokens::{Material, Radius, Size, Tone};

/// How long a toast stays before it closes on its own, unless `duration` says otherwise.
pub const TOAST_DURATION: Duration = Duration::from_secs(5);
/// How often the toaster's clock advances. Timers are counted in ticks, so tests can drive them with the
/// executor's simulated clock.
const TICK: Duration = Duration::from_millis(50);

type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// One notification, passed to `toast()`.
#[derive(Clone)]
pub struct Toast {
    title: SharedString,
    description: Option<SharedString>,
    tone: Tone,
    action: Option<(SharedString, ActionHandler)>,
    duration: Option<Duration>,
}

impl Toast {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            tone: Tone::Neutral,
            action: None,
            duration: Some(TOAST_DURATION),
        }
    }
    pub fn success(title: impl Into<SharedString>) -> Self {
        Self::new(title).tone(Tone::Success)
    }
    pub fn danger(title: impl Into<SharedString>) -> Self {
        Self::new(title).tone(Tone::Danger)
    }
    pub fn warning(title: impl Into<SharedString>) -> Self {
        Self::new(title).tone(Tone::Warning)
    }
    pub fn info(title: impl Into<SharedString>) -> Self {
        Self::new(title).tone(Tone::Info)
    }
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// Neutral toasts have no icon; other tones show one in their color.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// A button in the toast. Pressing it runs the handler and closes the toast.
    pub fn action(mut self, label: impl Into<SharedString>, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(handler)));
        self
    }
    /// How long it stays. `None` keeps it until it's closed.
    pub fn duration(mut self, duration: Option<Duration>) -> Self {
        self.duration = duration;
        self
    }
}

/// Identifies a shown toast, for `dismiss_toast`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ToastId(u64);

/// How a viewport shows several toasts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastMode {
    /// Toasts pile up behind the newest one and fan out while the pointer is over them.
    #[default]
    Stack,
    /// Toasts sit in a list; a repeat (same title and tone) replaces the open one and restarts its timer
    /// instead of adding another.
    Dedup,
}

struct Toaster {
    manager: base::ToastManager<u64, Toast>,
    stack: base::ToastStackState,
    mode: ToastMode,
    list_hovered: bool,
    /// Focus is on a toast in the dedup list, updated as the viewport renders.
    list_focused: Rc<Cell<bool>>,
    /// The newest toast's height, measured as it paints. A collapsed stack cuts the toasts behind it to
    /// this height, so each one peeks out by the same amount.
    front_height: Rc<Cell<Pixels>>,
    next_id: u64,
    /// The toaster's own clock: a fixed start plus the ticks counted since.
    start: Instant,
    elapsed: Duration,
    ticker: Option<Task<()>>,
    /// The viewport's focus scope: focus inside fans the stack out and pauses the timers.
    focus: Option<FocusHandle>,
    /// One Tab stop per toast, so F8, Tab and Escape reach them.
    toast_focus: HashMap<u64, FocusHandle>,
    /// What had focus before F8, to hand it back when the last focused toast closes.
    previous_focus: Option<FocusHandle>,
    /// Listens for F8 anywhere in the app.
    hotkey: Option<Subscription>,
    /// How often each toast has been repeated in dedup mode; each repeat pulses it.
    bumps: HashMap<u64, u32>,
    /// A toast being dragged to the right: its id, where the drag started and how far it has moved.
    swipe: Option<Swipe>,
}

/// A drag on a toast. Past `SWIPE_THRESHOLD` to the right, letting go closes it; short of that it springs
/// back.
#[derive(Clone, Copy)]
struct Swipe {
    id: u64,
    start: Pixels,
    offset: Pixels,
    /// Let go past the threshold: the toast stays where it was dropped while it fades out.
    ended: bool,
}

/// How far a toast has to be dragged right before letting go closes it (reka-ui's swipe threshold).
const SWIPE_THRESHOLD: f32 = 50.;

impl Global for Toaster {}

fn motion() -> base::ToastMotion {
    base::ToastMotion {
        duration: Duration::from_millis(400),
        // Dokedu's toasts pop out over 80ms
        exit_duration: POP_OUT,
        collapsed_peek: px(8.),
        expanded_gap: px(8.),
        collapsed_scale_step: 0.05,
        collapsed_visible: 3,
    }
}

impl Default for Toaster {
    fn default() -> Self {
        Self {
            manager: base::ToastManager::new(motion()),
            stack: base::ToastStackState::default(),
            mode: ToastMode::Stack,
            list_hovered: false,
            list_focused: Rc::new(Cell::new(false)),
            front_height: Rc::new(Cell::new(px(0.))),
            next_id: 1,
            start: Instant::now(),
            elapsed: Duration::ZERO,
            ticker: None,
            focus: None,
            toast_focus: HashMap::new(),
            previous_focus: None,
            hotkey: None,
            bumps: HashMap::new(),
            swipe: None,
        }
    }
}

impl Toaster {
    fn now(&self) -> Instant {
        self.start + self.elapsed
    }

    fn paused(&self) -> bool {
        match self.mode {
            ToastMode::Stack => self.stack.is_expanded(),
            ToastMode::Dedup => self.list_hovered || self.list_focused.get(),
        }
    }
}

/// Shows a toast in the window's `ToastViewport` and returns its id.
pub fn toast(toast: Toast, cx: &mut App) -> ToastId {
    let toaster = cx.default_global::<Toaster>();
    let id = match toaster.mode {
        // A repeat replaces the open toast with the same title and tone
        ToastMode::Dedup => toaster
            .manager
            .iter()
            .find(|(_, t, status)| {
                *status != base::ToastTransitionStatus::Ending && t.title == toast.title && t.tone == toast.tone
            })
            .map(|(id, _, _)| *id),
        ToastMode::Stack => None,
    }
    .unwrap_or_else(|| {
        let id = toaster.next_id;
        toaster.next_id += 1;
        id
    });
    let now = toaster.now();
    let options = base::ToastOptions { timeout: toast.duration };
    // A repeat pulses the open toast instead of adding another
    if toaster.manager.push(id, toast, options, now).is_some() {
        *toaster.bumps.entry(id).or_default() += 1;
    }
    ensure_ticking(cx);
    cx.refresh_windows();
    ToastId(id)
}

/// Starts closing one toast.
pub fn dismiss_toast(id: ToastId, cx: &mut App) {
    let toaster = cx.default_global::<Toaster>();
    let now = toaster.now();
    if toaster.manager.dismiss(&id.0, now) {
        ensure_ticking(cx);
        cx.refresh_windows();
    }
}

/// Starts closing every toast.
pub fn dismiss_all_toasts(cx: &mut App) {
    let toaster = cx.default_global::<Toaster>();
    let now = toaster.now();
    if !toaster.manager.dismiss_all(now).is_empty() {
        ensure_ticking(cx);
        cx.refresh_windows();
    }
}

/// Runs the toaster's clock while any toast is mounted.
fn ensure_ticking(cx: &mut App) {
    if cx.global::<Toaster>().ticker.is_some() {
        return;
    }
    let task = cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(TICK).await;
            let keep = cx.update(|cx| {
                let toaster = cx.global_mut::<Toaster>();
                toaster.elapsed += TICK;
                let now = toaster.now();
                let paused = toaster.paused();
                let advance = toaster.manager.advance(now, paused);
                let mounted: Vec<u64> = toaster.manager.iter().map(|(id, _, _)| *id).collect();
                toaster.bumps.retain(|id, _| mounted.contains(id));
                toaster.toast_focus.retain(|id, _| mounted.contains(id));
                if toaster.swipe.is_some_and(|s| !mounted.contains(&s.id)) {
                    toaster.swipe = None;
                }
                let keep = !toaster.manager.is_empty();
                if !keep {
                    toaster.ticker = None;
                }
                if advance.changed {
                    cx.refresh_windows();
                }
                keep
            });
            if !keep {
                break;
            }
        }
    });
    cx.global_mut::<Toaster>().ticker = Some(task);
}

/// Where toasts show: the window's bottom-right corner. Render it once, last in the root view.
#[derive(IntoElement)]
pub struct ToastViewport {
    mode: ToastMode,
    layout: LayoutStyle,
}

impl ToastViewport {
    pub fn new() -> Self {
        Self { mode: ToastMode::Stack, layout: LayoutStyle::default() }
    }
    /// `Stack` by default. Switching modes clears the toasts.
    pub fn mode(mut self, mode: ToastMode) -> Self {
        self.mode = mode;
        self
    }
}

impl Default for ToastViewport {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for ToastViewport {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

/// Space between the toasts and the window edges.
const MARGIN: f32 = 16.;
const WIDTH: f32 = 384.;

/// F8: focus the newest toast, remembering what had focus.
fn focus_newest_toast(window: &mut Window, cx: &mut App) {
    let toaster = cx.global::<Toaster>();
    let newest = toaster
        .manager
        .iter()
        .rev()
        .find(|(_, _, status)| *status != base::ToastTransitionStatus::Ending)
        .and_then(|(id, _, _)| toaster.toast_focus.get(id).cloned());
    let Some(handle) = newest else { return };
    if !toaster.toast_focus.values().any(|h| h.is_focused(window)) {
        let previous = window.focused(cx);
        cx.global_mut::<Toaster>().previous_focus = previous;
    }
    window.focus(&handle, cx);
}

/// Escape on a toast: close it and move focus to the next newest one, or back to what had it before F8.
fn close_focused_toast(id: u64, window: &mut Window, cx: &mut App) {
    dismiss_toast(ToastId(id), cx);
    let toaster = cx.global::<Toaster>();
    let next = toaster
        .manager
        .iter()
        .rev()
        .find(|(other, _, status)| **other != id && *status != base::ToastTransitionStatus::Ending)
        .and_then(|(other, _, _)| toaster.toast_focus.get(other).cloned());
    match next {
        Some(handle) => window.focus(&handle, cx),
        None => match cx.global_mut::<Toaster>().previous_focus.take() {
            Some(previous) => window.focus(&previous, cx),
            None => window.blur(cx),
        },
    }
}

impl RenderOnce for ToastViewport {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        if cx.default_global::<Toaster>().focus.is_none() {
            let handle = cx.focus_handle();
            cx.global_mut::<Toaster>().focus = Some(handle);
        }
        // F8 anywhere moves focus to the toasts
        if cx.global::<Toaster>().hotkey.is_none() {
            let hotkey = cx.observe_keystrokes(|event, window, cx| {
                let m = &event.keystroke.modifiers;
                if event.keystroke.key == "f8" && !(m.control || m.alt || m.shift || m.platform) {
                    focus_newest_toast(window, cx);
                }
            });
            cx.global_mut::<Toaster>().hotkey = Some(hotkey);
        }
        let toaster = cx.global_mut::<Toaster>();
        if toaster.mode != self.mode {
            toaster.mode = self.mode;
            let now = toaster.now();
            if !toaster.manager.dismiss_all(now).is_empty() {
                ensure_ticking(cx);
            }
        }
        let missing: Vec<u64> = {
            let toaster = cx.global::<Toaster>();
            toaster.manager.iter().map(|(id, _, _)| *id).filter(|id| !toaster.toast_focus.contains_key(id)).collect()
        };
        for id in missing {
            let handle = cx.focus_handle();
            cx.global_mut::<Toaster>().toast_focus.insert(id, handle);
        }
        let toaster = cx.global::<Toaster>();
        let items: Vec<(u64, Toast, base::ToastTransitionStatus)> =
            toaster.manager.iter().map(|(id, t, status)| (*id, t.clone(), status)).collect();
        let stack_state = toaster.stack.clone();
        let front_height = toaster.front_height.clone();
        let focus = toaster.focus.clone().unwrap_or_else(|| cx.focus_handle());
        let toaster = cx.global::<Toaster>();
        let toast_focus = toaster.toast_focus.clone();
        let bumps = toaster.bumps.clone();
        let swipe = toaster.swipe;
        toaster.list_focused.set(focus.contains_focused(window, cx));
        let collapsed = self.mode == ToastMode::Stack && !stack_state.is_expanded();
        let front = items
            .iter()
            .rev()
            .find(|(_, _, status)| *status != base::ToastTransitionStatus::Ending)
            .map(|(id, _, _)| *id);
        if items.is_empty() {
            return div().into_any_element();
        }

        let viewport = window.viewport_size();
        let width = px(WIDTH).min(viewport.width - px(MARGIN * 2.));
        let typography = crate::typography(cx);
        let toasts = items.into_iter().map(|(id, t, status)| {
            let layer = match front {
                Some(f) if f == id => Layer::Front(front_height.clone()),
                _ if collapsed => Layer::Behind(front_height.get()),
                _ => Layer::Open,
            };
            let parts = Parts {
                focus: toast_focus.get(&id).cloned(),
                reduced: cx.reduce_motion(),
                bumps: bumps.get(&id).copied().unwrap_or(0),
                swipe: swipe.filter(|s| s.id == id),
                width,
            };
            (id, render_toast(id, t, status, layer, parts, &c, typography))
        });
        let content = match self.mode {
            ToastMode::Stack => {
                let mut stack = base::ToastStack::new("toast-stack", stack_state)
                    .motion(motion())
                    .placement(Anchor::BottomRight)
                    .track_focus(&focus)
                    .focus_handle(focus.clone());
                for (id, toast) in toasts {
                    stack = stack.item(ElementId::Integer(id), toast);
                }
                stack.w(width).into_any_element()
            }
            ToastMode::Dedup => div()
                .id("toast-list")
                .track_focus(&focus)
                .w(width)
                .flex()
                .flex_col()
                .gap(px(8.))
                .on_hover(|hovered, _, cx| {
                    cx.default_global::<Toaster>().list_hovered = *hovered;
                })
                .children(toasts.map(|(_, toast)| toast))
                .into_any_element(),
        };
        let content = self.layout.apply(div().child(content));
        deferred(
            anchored()
                .anchor(Anchor::BottomRight)
                .position(point(viewport.width - px(MARGIN), viewport.height - px(MARGIN)))
                .child(content),
        )
        .with_priority(base::POPUP_PRIORITY + 50)
        .into_any_element()
    }
}

/// Where a toast sits in the stack.
enum Layer {
    /// The newest toast, which records its height.
    Front(Rc<Cell<Pixels>>),
    /// Behind the newest one in a collapsed stack: cut to its height, content hidden, only the edge peeks.
    Behind(Pixels),
    /// Spread out, in an expanded stack or a list.
    Open,
}

/// A toast's interaction state for one frame.
struct Parts {
    focus: Option<FocusHandle>,
    /// Repeats so far; each one pulses the toast.
    bumps: u32,
    reduced: bool,
    swipe: Option<Swipe>,
    width: Pixels,
}

fn start_swipe(id: u64, event: &MouseDownEvent, cx: &mut App) {
    cx.default_global::<Toaster>().swipe = Some(Swipe { id, start: event.position.x, offset: px(0.), ended: false });
}

fn move_swipe(id: u64, event: &MouseMoveEvent, window: &mut Window, cx: &mut App) {
    let toaster = cx.default_global::<Toaster>();
    let Some(swipe) = toaster.swipe.as_mut().filter(|s| s.id == id && !s.ended) else { return };
    if event.pressed_button != Some(MouseButton::Left) {
        return;
    }
    // Only to the right, the viewport's edge (reka-ui's `swipe-direction`)
    swipe.offset = (event.position.x - swipe.start).max(px(0.));
    window.refresh();
}

fn end_swipe(id: u64, window: &mut Window, cx: &mut App) {
    let toaster = cx.default_global::<Toaster>();
    let Some(swipe) = toaster.swipe.filter(|s| s.id == id && !s.ended) else { return };
    if swipe.offset >= px(SWIPE_THRESHOLD) {
        toaster.swipe = Some(Swipe { ended: true, ..swipe });
        dismiss_toast(ToastId(id), cx);
    } else {
        toaster.swipe = None;
    }
    window.refresh();
}

fn render_toast(
    id: u64,
    t: Toast,
    status: base::ToastTransitionStatus,
    layer: Layer,
    parts: Parts,
    c: &crate::theme::Colors,
    typography: crate::Typography,
) -> impl IntoElement {
    let radius = Radius::Xl.px();
    let toast_id = ToastId(id);
    let status_icon = match t.tone {
        Tone::Neutral => None,
        Tone::Danger => Some(Icon::Error),
        Tone::Success => Some(Icon::Success),
        Tone::Warning => Some(Icon::Warning),
        Tone::Info | Tone::Purple => Some(Icon::Info),
    }
    .map(|icon| div().h(px(20.)).flex_none().flex().items_center().child(icon_svg(icon.path(), c.tone(t.tone).text)));
    let has_description = t.description.is_some();
    let action = t.action.map(|(label, handler)| {
        Button::new(ElementId::NamedChild(ElementId::Integer(id).into(), "action".into()), label)
            .size(Size::Sm)
            .on_click(move |_, window, cx| {
                handler(window, cx);
                dismiss_toast(toast_id, cx);
            })
    });
    let close =
        Button::icon(ElementId::NamedChild(ElementId::Integer(id).into(), "close".into()), Icon::Close, "Dismiss")
            .variant(Variant::Ghost)
            .size(Size::Inline)
            .on_click(move |_, _, cx| dismiss_toast(toast_id, cx));

    let behind = matches!(layer, Layer::Behind(_));
    let row = div()
        .flex()
        .when(has_description, |d| d.items_start())
        .when(!has_description, |d| d.items_center())
        .gap(px(10.))
        .px(px(12.))
        .py(px(10.))
        .when(behind, |d| d.invisible())
        .children(status_icon)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().text_color(c.fg_strong).child(WrappedText::new(t.title)))
                .when_some(t.description, |d, desc| {
                    d.child(div().text_color(c.fg_subtle).child(WrappedText::new(desc)))
                }),
        )
        .children(action)
        .child(close);
    let panel = base::Toast::new(SharedString::from(format!("toast-{id}")))
        .transition_status(status)
        .rounded(radius)
        .bg(c.layer[2])
        .relative()
        .shadow(c.material_shadows(Material::Menu))
        .child(c.material_edge(radius, None))
        .body_text(typography)
        .line_height(px(20.))
        .child(row);
    let panel = match layer {
        Layer::Front(height) => panel.on_prepaint(move |bounds, window, _| {
            if height.replace(bounds.size.height) != bounds.size.height {
                window.refresh();
            }
        }),
        Layer::Behind(height) => panel.h(height),
        Layer::Open => panel,
    };

    // A repeat in dedup mode pulses the toast (Dokedu's `animate-bump`: up to 104% at a quarter of 350ms,
    // then back). GPUI can't scale, so the surface grows by the same amount around its content.
    let width = parts.width;
    let panel = div().child(panel);
    let panel = if parts.bumps > 0 && !parts.reduced {
        panel
            .with_animation(
                ElementId::NamedChild(ElementId::Integer(id).into(), format!("bump-{}", parts.bumps).into()),
                Animation::new(Duration::from_millis(350)),
                move |el, t| {
                    let amount =
                        if t < 0.25 { ease_out().sample(t / 0.25) } else { 1. - ease_out().sample((t - 0.25) / 0.75) };
                    el.mx(-width * 0.02 * amount).my(px(-1.) * amount)
                },
            )
            .into_any_element()
    } else {
        panel.into_any_element()
    };

    // Swiping moves it with the pointer; letting go short of the threshold springs it back
    let offset = parts.swipe.map(|s| s.offset).unwrap_or(px(0.));
    let mut shell = div()
        .id(ElementId::NamedChild(ElementId::Integer(id).into(), "shell".into()))
        .test_support()
        .relative()
        .left(offset)
        .on_mouse_down(MouseButton::Left, move |event, _, cx| start_swipe(id, event, cx))
        .on_mouse_move(move |event, window, cx| move_swipe(id, event, window, cx))
        .on_mouse_up(MouseButton::Left, move |_, window, cx| end_swipe(id, window, cx))
        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| end_swipe(id, window, cx))
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.key == "escape" {
                close_focused_toast(id, window, cx);
                cx.stop_propagation();
            }
        })
        .child(panel);
    if let Some(focus) = &parts.focus {
        shell = shell.track_focus(&focus.clone().tab_stop(true));
    }

    if parts.reduced {
        return shell.into_any_element();
    }

    // Pops in when it arrives and out when it closes (a fade; GPUI can't scale)
    let (key, from, to, duration, easing) = match status {
        base::ToastTransitionStatus::Ending => ("out", 1., 0., POP_OUT, ease_in()),
        _ => ("in", 0., 1., POP_IN, ease_out()),
    };
    shell
        .with_animation(
            ElementId::NamedChild(ElementId::Integer(id).into(), key.into()),
            Animation::new(duration),
            move |el, delta| el.opacity(from + (to - from) * easing.sample(delta)),
        )
        .into_any_element()
}
