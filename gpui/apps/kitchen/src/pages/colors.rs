//! Live appearance assignments and semantic colors.

use std::time::Duration;

use dokedu_ui::prelude::*;
use gpui_kit::{
    AnyElement, App, AppContext as _, ClipboardItem, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Window, px,
};

use super::typography::divided;
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "colors",
    title: "Colors & themes",
    group: Group::Foundations,
    description: "Surfaces, text, borders and status colors adapt to the selected theme.",
    build: |_, cx| cx.new(|_| ColorsPage { copied: None, last_copied: None, editor: None, generation: 0 }).into(),
};

/// The last copied swatch or row shows a check for a second, like Dokedu's `useClipboard({ copiedDuring: 1000 })`.
pub struct ColorsPage {
    copied: Option<SharedString>,
    /// The key copied last, whose check keeps fading out after `copied` clears.
    last_copied: Option<SharedString>,
    generation: usize,
    editor: Option<Editor>,
}

use dokedu_ui::{PRESETS, SchemeChoice, ThemeColors, ThemePair, set_scheme, set_theme, theme_pair};

struct Editor {
    dark: bool,
    fields: [Entity<InputState>; 2],
    contrast: Entity<SliderState>,
}
fn parse_hex(value: &str) -> Option<u32> {
    let value = value.trim();
    let value = value.strip_prefix('#').unwrap_or(value);
    if value.len() != 6 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(value, 16).ok()
}
fn slot(pair: ThemePair, dark: bool) -> ThemeColors {
    if dark { pair.dark } else { pair.light }
}
fn assign(value: ThemeColors, dark: bool, cx: &mut App) {
    let mut pair = theme_pair(cx);
    if dark {
        pair.dark = value
    } else {
        pair.light = value
    }
    set_theme(pair, cx);
}
impl ColorsPage {
    fn edit(&mut self, dark: bool, window: &mut Window, cx: &mut Context<Self>) {
        let value = slot(theme_pair(cx), dark);
        let fields = [value.background, value.accent].map(|rgb| {
            let input = cx.new(|cx| InputState::new(window, cx).default_value(format!("#{rgb:06X}")));
            cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.apply(cx);
                }
            })
            .detach();
            input
        });
        let contrast = cx.new(|_| SliderState::new().step(1.).default_value(f32::from(value.contrast)));
        cx.subscribe(&contrast, |this, _, event: &SliderEvent, cx| {
            if matches!(event, SliderEvent::Change(_)) {
                this.apply(cx);
            }
        })
        .detach();
        self.editor = Some(Editor { dark, fields, contrast });
        set_scheme(if dark { SchemeChoice::Dark } else { SchemeChoice::Light }, cx);
        cx.notify()
    }
    fn apply(&self, cx: &mut Context<Self>) {
        let Some(editor) = &self.editor else { return };
        let mut value = slot(theme_pair(cx), editor.dark);
        let [bg, accent] = editor.fields.each_ref().map(|field| parse_hex(&field.read(cx).value()));
        value.background = bg.unwrap_or(value.background);
        value.accent = accent.unwrap_or(value.accent);
        if let SliderValue::Single(n) = editor.contrast.read(cx).value() {
            value.contrast = n.round() as u8;
        }
        assign(value, editor.dark, cx);
        cx.notify()
    }
    fn settings(&self, cx: &Context<Self>) -> SettingsGroup {
        let pair = theme_pair(cx);
        let mut group = SettingsGroup::new();
        for (dark, label, id, edit_id) in
            [(false, "Light theme", "light-theme", "edit-light"), (true, "Dark theme", "dark-theme", "edit-dark")]
        {
            let selected = PRESETS.iter().find(|(_, p)| slot(*p, dark) == slot(pair, dark)).map(|(name, _)| *name);
            let picker = Select::new(id)
                .options(PRESETS.map(|(name, _)| SelectOption::new(name, name)))
                .placeholder("Custom")
                .value(selected)
                .flex_1()
                .on_change(cx.listener(move |this, v: &SharedString, _, cx| {
                    if let Some((_, p)) = PRESETS.iter().find(|(name, _)| *name == v.as_ref()) {
                        this.editor = None;
                        assign(slot(*p, dark), dark, cx);
                        cx.notify()
                    }
                }));
            let editing = self.editor.as_ref().is_some_and(|e| e.dark == dark);
            let edit = Button::new(edit_id, if editing { "Done" } else { "Edit" }).on_click(cx.listener(
                move |this, _, w, cx| {
                    if editing {
                        this.editor = None;
                        cx.notify()
                    } else {
                        this.edit(dark, w, cx)
                    }
                },
            ));
            group = group.child(SettingsRow::new(label).responsive(id).child(picker).child(edit));
        }
        if let Some(editor) = &self.editor {
            let value = slot(pair, editor.dark);
            for (field, title, id) in
                [(&editor.fields[0], "Background", "theme-background"), (&editor.fields[1], "Accent", "theme-accent")]
            {
                let mut row = SettingsRow::new(title).responsive(id).control(Input::new(field));
                if parse_hex(&field.read(cx).value()).is_none() {
                    row = row.error("Enter six hex digits.")
                }
                group = group.child(row);
            }
            group = group.child(
                SettingsRow::new("Contrast")
                    .responsive("theme-contrast-row")
                    .child(Slider::new("theme-contrast", &editor.contrast).accessibility_label("Contrast").flex_1())
                    .child(Text::new(value.contrast.to_string())),
            );
        }
        group
    }
}
fn copy(page: &Entity<ColorsPage>, key: SharedString, text: String, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    page.update(cx, |this, cx| {
        this.last_copied = Some(key.clone());
        this.copied = Some(key);
        this.generation += 1;
        let generation = this.generation;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(1000)).await;
            _ = this.update(cx, |this, cx| {
                if this.generation == generation {
                    this.copied = None;
                    cx.notify();
                }
            });
        })
        .detach();
    });
}

struct TokenGroup {
    title: &'static str,
    tokens: Vec<(ColorToken, String, &'static str)>,
    /// A tone family's first row describes the family, like Dokedu's `Quiet background for ...`.
    quiet: Option<String>,
}

fn group(title: &'static str, tokens: &[(ColorToken, &str, &'static str)]) -> TokenGroup {
    TokenGroup { title, tokens: tokens.iter().map(|(t, n, d)| (*t, n.to_string(), *d)).collect(), quiet: None }
}

/// The thirteen roles of a tone family, named like Dokedu's utilities (`bg-danger-subtle`, ...).
fn tone(title: &'static str, description: &'static str, scale: ToneScale, name: &str) -> TokenGroup {
    const USES: [&str; 13] = [
        "",
        "Hover fill for subtle controls and rows.",
        "Pressed or selected fill for subtle controls and rows.",
        "Solid fill for prominent actions and status indicators.",
        "Hover or emphasized state of the solid fill.",
        "Colored text and icons on neutral or subtle surfaces.",
        "High-contrast headings and labels on subtle surfaces.",
        "Text and icons on the matching solid fill.",
        "Default edge for tinted controls and status panels.",
        "Emphasized edge for interactive or selected controls.",
        "Quiet ring around tinted controls.",
        "Interaction ring for tinted controls.",
        "Strong focus or selected-state ring.",
    ];
    let utilities = [
        format!("bg-{name}-subtle"),
        format!("bg-{name}-subtle-hover"),
        format!("bg-{name}-subtle-active"),
        format!("bg-{name}"),
        format!("bg-{name}-strong"),
        format!("text-{name}"),
        format!("text-{name}-strong"),
        format!("text-on-{name}"),
        format!("border-{name}"),
        format!("border-{name}-strong"),
        format!("ring-{name}-subtle"),
        format!("ring-{name}"),
        format!("ring-{name}-strong"),
    ];
    TokenGroup {
        title,
        tokens: ToneRole::ALL
            .into_iter()
            .zip(utilities)
            .zip(USES)
            .map(|((role, utility), uses)| (ColorToken::Tone(scale, role), utility, uses))
            .collect(),
        quiet: Some(format!("Quiet background for {}", description.to_lowercase())),
    }
}

fn groups() -> Vec<TokenGroup> {
    use ColorToken as T;
    vec![
        group(
            "Layers",
            &[
                (T::Layer(Layer::L0), "bg-layer-0", "Page shell, app chrome, and recessed areas."),
                (T::Layer(Layer::L1), "bg-layer-1", "Main content surfaces and panels."),
                (T::Layer(Layer::L2), "bg-layer-2", "Raised controls, menus, popovers, and dialogs."),
                (T::Layer(Layer::L3), "bg-layer-3", "The selected item inside a track, like an active pill tab."),
            ],
        ),
        group(
            "Tints",
            &[
                (T::TintSubtle, "bg-tint-subtle", "Quiet hover overlay on any background layer."),
                (T::Tint, "bg-tint", "Hover, active, or selected overlay."),
                (T::TintStrong, "bg-tint-strong", "Pressed or emphasized overlay."),
                (T::TintSubtleSolid, "bg-tint-subtle-solid", "Opaque resting fill for soft neutral controls."),
                (T::TintSolid, "bg-tint-solid", "Opaque hover fill for soft neutral controls."),
                (T::TintStrongSolid, "bg-tint-strong-solid", "Opaque pressed fill for soft neutral controls."),
                (
                    T::TintInverseSubtle,
                    "bg-tint-inverse-subtle",
                    "Quiet hover overlay on inverted surfaces like primary.",
                ),
                (T::TintInverse, "bg-tint-inverse", "Hover overlay on inverted surfaces, e.g. a primary button."),
                (T::TintInverseStrong, "bg-tint-inverse-strong", "Pressed overlay on inverted surfaces."),
            ],
        ),
        group(
            "Text",
            &[
                (T::TextStrong, "text-neutral-strong", "Headings and primary labels."),
                (T::Text, "text-neutral", "Default body copy."),
                (T::TextSubtle, "text-neutral-subtle", "Supporting text and descriptions."),
                (T::TextWeak, "text-neutral-weak", "Placeholders and de-emphasized metadata."),
            ],
        ),
        group(
            "Borders",
            &[
                (T::BorderSubtle, "border-neutral-subtle", "Hairline separators and quiet surface edges."),
                (T::Border, "border-neutral", "Default borders for inputs and panels."),
                (T::BorderStrong, "border-neutral-strong", "Emphasized component borders."),
                (T::BorderSubtle, "divide-neutral-subtle", "Hairline dividers between list rows."),
                (T::Border, "divide-neutral", "Stronger dividers between adjacent sections."),
            ],
        ),
        group(
            "Rings",
            &[
                (T::RingSubtle, "ring-neutral-subtle", "Quiet ring around a control or swatch."),
                (T::Ring, "ring-neutral", "Default interactive edge."),
                (T::RingStrong, "ring-neutral-strong", "Emphasized interaction, such as a selected card."),
                (T::RingFocus, "ring-focus", "Keyboard focus ring and the edge of a focused input."),
                (T::RingFocusSubtle, "ring-focus-subtle", "Halo around a focused input."),
                (T::RingOffset, "ring-offset-layer-1", "Focus-ring gap matching the content surface."),
            ],
        ),
        group(
            "Neutral fills",
            &[
                (T::NeutralSubtle, "bg-neutral-subtle", "Low-emphasis neutral indicators and fills."),
                (T::Neutral, "bg-neutral", "Default neutral indicators and fills."),
                (T::NeutralStrong, "bg-neutral-strong", "Emphasized neutral indicators and fills."),
            ],
        ),
        group(
            "Primary",
            &[
                (T::Primary, "bg-primary", "Primary solid buttons and high-emphasis accents."),
                (T::OnPrimary, "text-on-primary", "Text and icons on primary fills."),
            ],
        ),
        tone("Accent", "Selected states and primary color accents.", ToneScale::Accent, "accent"),
        tone("Danger", "Destructive actions and error states.", ToneScale::Danger, "danger"),
        group(
            "Muted status text",
            &[
                (T::DangerMuted, "text-danger-muted", "Failure labels that should not overpower the row."),
                (T::WarningMuted, "text-warn-muted", "Caution labels alongside secondary text."),
            ],
        ),
        tone("Warning", "Caution states and non-blocking alerts.", ToneScale::Warning, "warn"),
        tone("Success", "Positive states and confirmations.", ToneScale::Success, "success"),
        tone("Attention", "Items needing attention and important notices.", ToneScale::Attention, "attention"),
        tone("Info", "Informational states and contextual messages.", ToneScale::Info, "info"),
        tone("Purple", "Secondary accents and categorical labels.", ToneScale::Purple, "purple"),
        group("Overlay", &[(T::Overlay, "bg-overlay", "Backdrop behind dialogs and drawers in either theme.")]),
    ]
}

fn token_row(
    token: ColorToken,
    utility: String,
    description: String,
    copied: bool,
    settling: bool,
    compact: bool,
    page: Entity<ColorsPage>,
) -> AnyElement {
    let key = SharedString::from(utility.clone());
    let clip = utility.clone();
    let name = Text::new(utility.clone()).mono().weight(Weight::Medium).color(Fg::Strong);
    let about = Text::new(description).color(Fg::Subtle);
    let row = Stack::row()
        .w_full()
        .min_h(px(40.))
        .gap(Space::S3)
        .py(Space::S2_5)
        .child(Swatch::token(token).copied(copied).settling(settling));
    let row = if compact {
        row.align(Align::Start).child(Stack::column().flex_1().min_w_0().gap(Space::S1).child(name).child(about))
    } else {
        row.child(name.w(px(240.)).flex_shrink_0()).child(about.flex_1().min_w_0())
    };
    Hover::new(SharedString::from(format!("token-{utility}")))
        .full_width()
        .hoverable(false)
        .pressable(false)
        .radius(Radius::None)
        .on_click(move |_, _, cx| copy(&page, key.clone(), clip.clone(), cx))
        .child(row)
        .into_any_element()
}

impl Render for ColorsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page_entity = cx.entity();
        let copied = self.copied.clone();
        let last_copied = self.last_copied.clone();
        let mut sections = vec![Section::intro().child(self.settings(cx))];
        let compact = window.viewport_size().width < px(640.);
        for g in groups() {
            let quiet = g.quiet;
            let rows = g.tokens.into_iter().enumerate().map(|(ix, (token, utility, description))| {
                let description = match (&quiet, ix) {
                    (Some(quiet), 0) => quiet.clone(),
                    _ => description.to_string(),
                };
                let is_copied = copied.as_deref() == Some(utility.as_str());
                let settling = last_copied.as_deref() == Some(utility.as_str());
                token_row(token, utility, description, is_copied, settling, compact, page_entity.clone())
            });
            sections.push(Section::new(g.title).plain().child(divided(rows)));
        }
        page(&INFO, sections, window, cx)
    }
}
