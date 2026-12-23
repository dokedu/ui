//! Monospace snippets. Copy preserves the original string, including a final newline.
use super::{
    Button, Icon, ScrollArea, Variant,
    layout::MONO,
    wrapped_text::{WrappedText, label},
};
use crate::{Material, Radius, Size, Tone, theme::colors};
use foundation::{Layout, LayoutStyle, edge};
use gpui_kit::{
    App, ClipboardItem, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};
use std::time::{Duration, Instant};

#[derive(IntoElement)]
pub struct Code {
    id: ElementId,
    code: SharedString,
    inline: bool,
    copy: bool,
    wrap: bool,
    numbers: bool,
    highlights: Vec<usize>,
    tone: Option<Tone>,
    layout: LayoutStyle,
}

impl Code {
    pub fn new(id: impl Into<ElementId>, code: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            code: code.into(),
            inline: false,
            copy: false,
            wrap: false,
            numbers: false,
            highlights: vec![],
            tone: None,
            layout: LayoutStyle::default(),
        }
    }
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }
    pub fn copyable(mut self) -> Self {
        self.copy = true;
        self
    }
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }
    pub fn line_numbers(mut self) -> Self {
        self.numbers = true;
        self
    }
    /// One-based line numbers.
    pub fn highlight(mut self, lines: impl IntoIterator<Item = usize>) -> Self {
        self.highlights = lines.into_iter().collect();
        self
    }
    /// Defaults to the accent color.
    pub fn highlight_tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }
}

impl Layout for Code {
    fn layout_style(&mut self) -> &mut LayoutStyle {
        &mut self.layout
    }
}

impl RenderOnce for Code {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(window, cx);
        let root = div().relative().flex().min_w_0().font_family(MONO).text_color(c.fg_strong);
        if self.inline {
            return self.layout.apply(
                root.rounded(Radius::Md.px())
                    .bg(c.tint_subtle)
                    .shadow(vec![edge(1., c.border)])
                    .px(px(4.))
                    .py(px(2.))
                    .text_size(px(12.25))
                    .line_height(px(16.))
                    .child(label(self.code, false)),
            );
        }
        let radius = Radius::Lg.px();
        let mut root = root
            .flex_col()
            .w_full()
            .rounded(radius)
            .overflow_hidden()
            .bg(c.layer[2])
            .shadow(c.material_shadows(Material::Small))
            .text_size(px(12.))
            .line_height(px(20.))
            .child(div().absolute().inset_0().rounded(radius).shadow(vec![edge(1., c.border)]));
        let tone = self.tone.map_or(c.accent.clone(), |t| c.tone(t));
        let neutral = self.tone == Some(Tone::Neutral);
        let lines: Vec<_> = self.code.strip_suffix('\n').unwrap_or(&self.code).split('\n').collect();
        let digits = lines.len().to_string().len();
        let mut body = div().flex().flex_none().flex_col().min_w_full().py(px(12.));
        if !self.wrap {
            // Size the scrollable block to the widest shaped line, including fallback glyphs.
            let measure = |text: SharedString| {
                let mut run = window.text_style().to_run(text.len());
                run.font.family = MONO.into();
                window.text_system().shape_line(text, px(12.), &[run], None).width()
            };
            let longest = lines.iter().map(|l| measure(l.to_string().into())).fold(px(0.), gpui_kit::Pixels::max);
            let gutter = if self.numbers { measure(lines.len().to_string().into()) + px(16.) } else { px(0.) };
            body = body.w(longest + gutter + px(if self.copy { 60. } else { 32. }));
        }
        for (i, line) in lines.into_iter().enumerate() {
            let n = i + 1;
            let marked = self.highlights.contains(&n);
            let mut row = div().relative().flex().flex_none().pl(px(16.)).pr(px(if self.copy { 44. } else { 16. }));
            if marked {
                row = row.mr(px(1.)).bg(if neutral { c.tint } else { tone.subtle }).child(
                    div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(if neutral {
                        c.border_strong
                    } else {
                        tone.ring
                    }),
                );
            }
            if self.numbers {
                let ink = if !marked {
                    c.fg_weak
                } else if neutral {
                    c.fg_subtle
                } else {
                    tone.text
                };
                row = row.child(
                    div().flex_none().mr(px(16.)).text_color(ink).child(label(format!("{n:>digits$}").into(), false)),
                );
            }
            let text: SharedString = if line.is_empty() { " ".into() } else { line.to_owned().into() };
            body = body.child(row.child(if self.wrap {
                div().flex_1().min_w_0().child(WrappedText::new(text))
            } else {
                div().flex_none().whitespace_nowrap().child(label(text, false))
            }));
        }
        let scroll = ScrollArea::new(self.id.clone());
        root = root.child(if self.wrap { scroll } else { scroll.both() }.child(body));
        if self.copy {
            let copied =
                window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "copied".into()), cx, |_, _| {
                    None::<Instant>
                });
            let duration = Duration::from_secs(1);
            let done = copied.read(cx).is_some_and(|at| at.elapsed() < duration);
            let (icon, name) = if done { (Icon::Check, "Copied") } else { (Icon::Copy, "Copy") };
            let button = Button::icon(ElementId::NamedChild(self.id.into(), "copy".into()), icon, name)
                .size(Size::Sm)
                .variant(Variant::Ghost)
                .on_click(move |_, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(self.code.to_string()));
                    copied.update(cx, |v, cx| {
                        *v = Some(Instant::now());
                        cx.notify();
                    });
                    window
                        .spawn(cx, async move |cx| {
                            cx.background_executor().timer(duration).await;
                            _ = cx.update(|window, _| window.refresh());
                        })
                        .detach();
                });
            root = root.child(div().absolute().top(px(8.)).right(px(8.)).child(button));
        }
        self.layout.apply(root)
    }
}
