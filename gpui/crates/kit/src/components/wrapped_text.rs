//! Paragraph text that wraps like a browser.
//!
//! GPUI's own wrapping (`StyledText`) decides where lines break by summing each character's advance on its
//! own, without kerning, then draws the line kerned. Inter kerns a lot (digits and punctuation most), so its
//! lines measure 0.1-2.5% wider than they draw and break a word earlier than CSS would. Here each paragraph is
//! shaped once, kerned, and broken greedily at spaces and dashes using the shaped glyph positions, with
//! trailing spaces hanging past the edge like CSS. Lines sit on the exact line height (CSS doesn't snap it to
//! device pixels either).

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::{
    App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, SharedString, Size, Style, TextRun, WhiteSpace, Window, WrappedLine, px,
};
use smallvec::SmallVec;

pub(crate) struct WrappedText {
    text: SharedString,
    runs: Option<Vec<TextRun>>,
    tight: bool,
    state: Rc<RefCell<Option<Shaped>>>,
}

struct Shaped {
    wrap: Option<Pixels>,
    size: Size<Pixels>,
    line_height: Pixels,
    lines: SmallVec<[WrappedLine; 1]>,
}

impl WrappedText {
    pub(crate) fn new(text: SharedString) -> Self {
        Self { text, tight: false, runs: None, state: Rc::default() }
    }
    pub(crate) fn tight(mut self, tight: bool) -> Self {
        self.tight = tight;
        self
    }
    /// Styled runs covering the whole text, like `StyledText::with_runs`.
    pub(crate) fn with_runs(mut self, runs: Vec<TextRun>) -> Self {
        self.runs = Some(runs);
        self
    }
}

/// A one-line label (buttons, pills, tabs): fractional width like CSS. Truncating labels keep GPUI's text,
/// which knows how to cut with an ellipsis.
pub(crate) fn label(text: SharedString, truncates: bool) -> gpui_kit::AnyElement {
    if truncates { text.into_any_element() } else { WrappedText::new(text).into_any_element() }
}

impl Element for WrappedText {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line_height = style.line_height.to_pixels(font_size.into(), window.rem_size());
        let runs = self.runs.take().unwrap_or_else(|| vec![style.to_run(self.text.len())]);
        let text = self.text.clone();
        let state = self.state.clone();
        let spacing = self.tight.then_some(font_size * -0.025);
        let wraps = style.white_space == WhiteSpace::Normal;
        let layout_id = window.request_measured_layout(Style::default(), move |known, available, window, _| {
            let wrap = if wraps {
                known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    _ => None,
                })
            } else {
                None
            };
            if let Some(shaped) = state.borrow().as_ref()
                && shaped.wrap == wrap
            {
                return shaped.size;
            }
            let (broken, broken_runs) = match wrap {
                Some(width) => break_lines(&text, &runs, font_size, width, spacing, window),
                None => (text.clone(), runs.clone()),
            };
            let mut lines =
                window.text_system().shape_text(broken, font_size, &broken_runs, None, None).unwrap_or_default();
            if let Some(spacing) = spacing {
                for line in &mut lines {
                    let layout = tracked(&line.unwrapped_layout, spacing);
                    **line = std::sync::Arc::new(gpui_kit::WrappedLineLayout {
                        unwrapped_layout: std::sync::Arc::new(layout),
                        ..Default::default()
                    });
                }
            }
            // Fractional, like CSS: GPUI's text rounds its width up, which makes every label up to 1px wider
            let width = lines.iter().map(|line| line.width()).fold(px(0.), Pixels::max);
            // GPUI rounds a measured size up to whole device pixels, so a 22.75px line would always take 23px and
            // a page of paragraphs would creep down. Rounding to the nearest device pixel (ties to even) first
            // lets the errors cancel out instead, closer to CSS, which keeps fractional positions.
            let scale = window.scale_factor();
            let exact = f32::from(line_height) * lines.len() as f32 * scale;
            let size = Size { width, height: px(exact.round_ties_even() / scale) };
            state.borrow_mut().replace(Shaped { wrap, size, line_height, lines });
            size
        });
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let state = self.state.borrow();
        let Some(shaped) = state.as_ref() else { return };
        let align = window.text_style().text_align;
        let mut origin = bounds.origin;
        for line in &shaped.lines {
            _ = line.paint(origin, shaped.line_height, align, Some(bounds), window, cx);
            origin.y += shaped.line_height;
        }
    }
}

/// Keep the shaper's kerning and move each glyph cluster as a unit. The original layout
/// belongs to the window cache and may also be used by normally spaced text.
fn tracked(source: &gpui_kit::LineLayout, spacing: Pixels) -> gpui_kit::LineLayout {
    let mut previous = None;
    let mut offset = px(0.);
    let runs = source
        .runs
        .iter()
        .map(|run| {
            let glyphs = run
                .glyphs
                .iter()
                .cloned()
                .map(|mut glyph| {
                    if previous != Some(glyph.index) {
                        if previous.is_some() {
                            offset += spacing;
                        }
                        previous = Some(glyph.index);
                    }
                    glyph.position.x += offset;
                    glyph
                })
                .collect();
            gpui_kit::ShapedRun { font_id: run.font_id, glyphs }
        })
        .collect();
    gpui_kit::LineLayout {
        runs,
        font_size: source.font_size,
        ascent: source.ascent,
        descent: source.descent,
        len: source.len,
        width: if previous.is_some() { (source.width + offset + spacing).max(px(0.)) } else { source.width },
    }
}
/// Where a line may end: the line's text stops at `end`, the next line starts at `resume` (past a space).
#[derive(Clone, Copy)]
struct Break {
    end: usize,
    resume: usize,
}

/// The text with a newline at every soft wrap, and its runs adjusted to match.
fn break_lines(
    text: &SharedString,
    runs: &[TextRun],
    font_size: Pixels,
    width: Pixels,
    spacing: Option<Pixels>,
    window: &mut Window,
) -> (SharedString, Vec<TextRun>) {
    let mut breaks: Vec<Break> = Vec::new();
    let mut start = 0;
    for paragraph in text.split('\n') {
        let end = start + paragraph.len();
        if !paragraph.is_empty() {
            let shaped = window.text_system().shape_line(
                SharedString::from(paragraph.to_owned()),
                font_size,
                &slice_runs(runs, start, end),
                None,
            );
            let adjusted = spacing.map(|spacing| tracked(&shaped, spacing));
            let shaped = adjusted.as_ref().unwrap_or(&shaped);
            // The pen position before each byte, from the kerned glyph positions
            let mut xs: Vec<Option<Pixels>> = vec![None; paragraph.len() + 1];
            for run in &shaped.runs {
                for glyph in &run.glyphs {
                    let slot = &mut xs[glyph.index.min(paragraph.len())];
                    *slot = Some(slot.map_or(glyph.position.x, |x| x.min(glyph.position.x)));
                }
            }
            xs[paragraph.len()] = Some(shaped.width);
            let mut next = shaped.width;
            let xs: Vec<Pixels> = xs
                .into_iter()
                .rev()
                .map(|x| {
                    next = x.unwrap_or(next);
                    next
                })
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            for b in paragraph_breaks(paragraph, &xs, width) {
                breaks.push(Break { end: start + b.end, resume: start + b.resume });
            }
        }
        start = end + 1;
    }
    if breaks.is_empty() {
        return (text.clone(), runs.to_vec());
    }
    let mut out = String::with_capacity(text.len() + breaks.len());
    let mut out_runs: Vec<TextRun> = Vec::with_capacity(runs.len() + breaks.len());
    let mut from = 0;
    for b in &breaks {
        out.push_str(&text[from..b.end]);
        push_runs(&mut out_runs, runs, from, b.end);
        out.push('\n');
        // The newline takes the style of the text before it
        match out_runs.last_mut() {
            Some(run) => run.len += 1,
            None => {
                let mut run = runs[0].clone();
                run.len = 1;
                out_runs.push(run);
            }
        }
        from = b.resume;
    }
    out.push_str(&text[from..]);
    push_runs(&mut out_runs, runs, from, text.len());
    out_runs.retain(|run| run.len > 0);
    (SharedString::from(out), out_runs)
}

/// Greedy line breaking for one paragraph. `xs[i]` is the pen position before byte `i`.
fn paragraph_breaks(paragraph: &str, xs: &[Pixels], width: Pixels) -> Vec<Break> {
    // A little slack for float noise, so text that was measured to fit still fits
    let width = width + px(0.01);
    let mut breaks = Vec::new();
    let mut line_start = 0;
    let mut candidate: Option<Break> = None;
    let mut chars = paragraph.char_indices().peekable();
    while let Some((ix, c)) = chars.next() {
        let after = ix + c.len_utf8();
        if c == ' ' {
            // Spaces hang past the edge; a line may end before one
            if ix > line_start {
                candidate = Some(Break { end: ix, resume: after });
            }
            continue;
        }
        if xs[after] - xs[line_start] > width && ix > line_start {
            let b = match candidate.filter(|b| b.end > line_start) {
                Some(b) => b,
                // One word wider than the line breaks inside it
                None => Break { end: ix, resume: ix },
            };
            breaks.push(b);
            line_start = b.resume;
            candidate = None;
            // The rest of the word may still be too wide for the new line
            if xs[after] - xs[line_start] > width && ix > line_start {
                breaks.push(Break { end: ix, resume: ix });
                line_start = ix;
            }
        }
        // A line may also end after a dash; a hyphen only before a letter, so "-1" stays together
        let next = chars.peek().map(|&(_, n)| n);
        let dash = matches!(c, '–' | '—') || (c == '-' && next.is_some_and(char::is_alphabetic));
        if dash && after > line_start && next.is_some_and(|n| n != ' ') {
            candidate = Some(Break { end: after, resume: after });
        }
    }
    breaks
}

/// The runs covering bytes `start..end`, cut to that range.
fn slice_runs(runs: &[TextRun], start: usize, end: usize) -> Vec<TextRun> {
    let mut out = Vec::new();
    push_runs(&mut out, runs, start, end);
    out
}

fn push_runs(out: &mut Vec<TextRun>, runs: &[TextRun], start: usize, end: usize) {
    let mut offset = 0;
    for run in runs {
        let (run_start, run_end) = (offset, offset + run.len);
        offset = run_end;
        let (from, to) = (run_start.max(start), run_end.min(end));
        if from < to {
            let mut piece = run.clone();
            piece.len = to - from;
            out.push(piece);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn breaks(text: &str, advance: f32, width: f32) -> Vec<(usize, usize)> {
        let xs: Vec<Pixels> = (0..=text.len()).map(|i| px(i as f32 * advance)).collect();
        paragraph_breaks(text, &xs, px(width)).into_iter().map(|b| (b.end, b.resume)).collect()
    }

    #[test]
    fn breaks_at_spaces_with_hanging_space() {
        // "aaa bbb ccc", 10px a char: "aaa bbb" is 70px and fits 70; the space after it hangs
        assert_eq!(breaks("aaa bbb ccc", 10., 70.), vec![(7, 8)]);
        assert_eq!(breaks("aaa bbb ccc", 10., 69.), vec![(3, 4), (7, 8)]);
    }

    #[test]
    fn breaks_after_a_hyphen_and_inside_long_words() {
        assert_eq!(breaks("fixed-width", 10., 80.), vec![(6, 6)]);
        assert_eq!(breaks("abcdefgh", 10., 30.), vec![(3, 3), (6, 6)]);
        assert!(breaks("short", 10., 100.).is_empty());
    }
}
