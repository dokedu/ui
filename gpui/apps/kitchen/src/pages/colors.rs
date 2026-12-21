//! The color system: Radix scales and the semantic tokens components use, after Dokedu's colors page.

use std::time::Duration;

use dokedu_ui::prelude::*;
use gpui_kit::{
    AnyElement, App, AppContext as _, ClipboardItem, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Window, px,
};

use super::typography::{divided, prose};
use crate::scaffold::{Group, PageInfo, Section, page};

pub const INFO: PageInfo = PageInfo {
    slug: "colors",
    title: "Colors",
    group: Group::Foundations,
    description: "Radix color scales and semantic tokens for light and dark interfaces.",
    build: |_, cx| cx.new(|_| ColorsPage { copied: None, last_copied: None, generation: 0 }).into(),
};

/// The last copied swatch or row shows a check for a second, like Dokedu's `useClipboard({ copiedDuring: 1000 })`.
pub struct ColorsPage {
    copied: Option<SharedString>,
    /// The key copied last, whose check keeps fading out after `copied` clears.
    last_copied: Option<SharedString>,
    generation: usize,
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
    description: &'static str,
    tokens: Vec<(ColorToken, String, &'static str)>,
    /// A tone family's first row describes the family, like Dokedu's `Quiet background for ...`.
    quiet: Option<String>,
}

fn group(title: &'static str, description: &'static str, tokens: &[(ColorToken, &str, &'static str)]) -> TokenGroup {
    TokenGroup {
        title,
        description,
        tokens: tokens.iter().map(|(t, n, d)| (*t, n.to_string(), *d)).collect(),
        quiet: None,
    }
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
        description,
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
            "Three background layers establish the page, content, and raised surfaces.",
            &[
                (T::Layer(Layer::L0), "bg-layer-0", "Page shell, app chrome, and recessed areas."),
                (T::Layer(Layer::L1), "bg-layer-1", "Main content surfaces and panels."),
                (T::Layer(Layer::L2), "bg-layer-2", "Raised controls, menus, popovers, and dialogs."),
                (T::Layer(Layer::L3), "bg-layer-3", "The selected item inside a track, like an active pill tab."),
            ],
        ),
        group(
            "Tints",
            "Transparent interaction overlays and their opaque counterparts.",
            &[
                (T::TintSubtle, "bg-tint-subtle", "Quiet hover overlay on any background layer."),
                (T::Tint, "bg-tint", "Hover, active, or selected overlay."),
                (T::TintStrong, "bg-tint-strong", "Pressed or emphasized overlay."),
                (T::TintSubtleSolid, "bg-tint-subtle-solid", "Opaque resting fill for soft neutral controls."),
                (T::TintSolid, "bg-tint-solid", "Opaque hover fill for soft neutral controls."),
                (T::TintStrongSolid, "bg-tint-strong-solid", "Opaque pressed fill for soft neutral controls."),
            ],
        ),
        group(
            "Text",
            "Four semantic roles for text hierarchy. Body and strong text currently share the same scale step.",
            &[
                (T::TextStrong, "text-neutral-strong", "Headings and primary labels."),
                (T::Text, "text-neutral", "Default body copy."),
                (T::TextSubtle, "text-neutral-subtle", "Supporting text and descriptions."),
                (T::TextWeak, "text-neutral-weak", "Placeholders and de-emphasized metadata."),
            ],
        ),
        group(
            "Borders",
            "Resting edges and separators. Divide utilities apply edges between siblings.",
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
            "Rings sit one scale step above borders to signal interaction.",
            &[
                (T::RingSubtle, "ring-neutral-subtle", "Quiet ring around a control or swatch."),
                (T::Ring, "ring-neutral", "Default interactive edge."),
                (T::RingStrong, "ring-neutral-strong", "Visible keyboard focus and emphasized interaction."),
                (T::RingOffset, "ring-offset-layer-1", "Focus-ring gap matching the content surface."),
            ],
        ),
        group(
            "Neutral fills",
            "Opaque neutral fills between tints and primary. Keep hover and pressed overlays on tint tokens.",
            &[
                (T::NeutralSubtle, "bg-neutral-subtle", "Low-emphasis neutral indicators and fills."),
                (T::Neutral, "bg-neutral", "Default neutral indicators and fills."),
                (T::NeutralStrong, "bg-neutral-strong", "Emphasized neutral indicators and fills."),
            ],
        ),
        group(
            "Primary",
            "Brand-neutral solid fills for the most prominent actions.",
            &[
                (T::Primary, "bg-primary", "Primary solid buttons and high-emphasis accents."),
                (T::PrimaryStrong, "bg-primary-strong", "Hover and emphasis for primary buttons."),
                (T::OnPrimary, "text-on-primary", "Text and icons on primary fills."),
            ],
        ),
        tone("Accent", "Selected states and primary color accents.", ToneScale::Accent, "accent"),
        tone("Danger", "Destructive actions and error states.", ToneScale::Danger, "danger"),
        group(
            "Muted status text",
            "Quieter status labels within otherwise neutral rows.",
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
        group(
            "Overlay",
            "Scrims separate modal content from the interface behind it.",
            &[(T::Overlay, "bg-overlay", "Backdrop behind dialogs and drawers in either theme.")],
        ),
    ]
}

fn scale_row(scale: Scale, copied: Option<u8>, settling: Option<u8>, page: Entity<ColorsPage>) -> AnyElement {
    let name = scale.name().to_lowercase().replace(' ', "-");
    Stack::row()
        .w_full()
        .gap(Space::S4)
        .align(Align::Start)
        .child(
            Stack::row()
                .w(px(96.))
                .h(px(40.))
                .flex_shrink_0()
                .child(Text::new(scale.name()).weight(Weight::Medium).color(Fg::Strong)),
        )
        .child(ScaleStrip::new(scale).copied(copied).settling(settling).flex_1().min_w_0().on_copy(
            move |&step, _, cx| {
                let key = SharedString::from(format!("{name}-{step}"));
                copy(&page, key, format!("Swatch::step(Scale::{scale:?}, {step})"), cx)
            },
        ))
        .into_any_element()
}

fn token_row(
    token: ColorToken,
    utility: String,
    description: String,
    copied: bool,
    settling: bool,
    page: Entity<ColorsPage>,
) -> AnyElement {
    let key = SharedString::from(utility.clone());
    let clip = utility.clone();
    Hover::new(SharedString::from(format!("token-{utility}")))
        .full_width()
        .hoverable(false)
        .pressable(false)
        .radius(Radius::None)
        .on_click(move |_, _, cx| copy(&page, key.clone(), clip.clone(), cx))
        .child(
            Stack::row()
                .w_full()
                .min_h(px(40.))
                .gap(Space::S3)
                .py(Space::S2_5)
                .child(Swatch::token(token).copied(copied).settling(settling))
                .child(Text::new(utility).mono().weight(Weight::Medium).color(Fg::Strong).w(px(240.)).flex_shrink_0())
                .child(Text::new(description).color(Fg::Subtle).flex_1().min_w_0()),
        )
        .into_any_element()
}

impl Render for ColorsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page_entity = cx.entity();
        let copied = self.copied.clone();
        let last_copied = self.last_copied.clone();
        let step_of = |key: &Option<SharedString>, name: &str| -> Option<u8> {
            key.as_ref().and_then(|key| key.strip_prefix(&format!("{name}-"))).and_then(|step| step.parse().ok())
        };
        let mut sections = vec![
            Section::intro()
                .child(
                    prose("The color system has two tiers: Radix scales in ")
                        .code("palette.rs")
                        .append(" and role-based tokens in ")
                        .code("theme.rs")
                        .append(". Always use semantic tokens in components. Click a row to copy its token."),
                )
                .child(prose("Use the theme control in the header to see every swatch resolve in light and dark.")),
            Section::new("Color scales")
                .plain()
                .child(prose(
                    "Each Radix scale has 12 steps: 1–2 are backgrounds, 3–5 component fills, 6–8 borders, 9–10 solid \
                     fills, and 11–12 text. Gray alpha is the transparent version of Gray, behind the tints. \
                     Components never use raw steps; they use the semantic tokens below, which map onto these \
                     scales. Click a swatch to copy its variable.",
                ))
                .child(Stack::column().gap(Space::S3).children(Scale::ALL.map(|scale| {
                    let name = scale.name().to_lowercase().replace(' ', "-");
                    scale_row(scale, step_of(&copied, &name), step_of(&last_copied, &name), page_entity.clone())
                }))),
        ];
        for g in groups() {
            let quiet = g.quiet;
            let rows = g.tokens.into_iter().enumerate().map(|(ix, (token, utility, description))| {
                let description = match (&quiet, ix) {
                    (Some(quiet), 0) => quiet.clone(),
                    _ => description.to_string(),
                };
                let is_copied = copied.as_deref() == Some(utility.as_str());
                let settling = last_copied.as_deref() == Some(utility.as_str());
                token_row(token, utility, description, is_copied, settling, page_entity.clone())
            });
            sections.push(Section::new(g.title).plain().child(prose(g.description)).child(divided(rows)));
        }
        sections.push(
            Section::new("Dark mode")
                .plain()
                .child(
                    prose("Tokens resolve through ")
                        .code("LightDark")
                        .append(" pairs. ")
                        .code("SchemeChoice::System")
                        .append(" follows the system; ")
                        .code("set_scheme")
                        .append(" forces a scheme for every window. Components use the same semantic tokens in both themes."),
                )
                .child(prose(
                    "Tints are transparent overlays that work on any layer. Their solid counterparts are opaque fills for \
                     controls that need to cover the surface behind them.",
                )),
        );
        page(&INFO, sections, window, cx)
    }
}
