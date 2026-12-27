// SPDX-License-Identifier: MPL-2.0
//! Record the words actually typeset in a reference, including table cells.
// Offsets are independent of line breaks, viewport position and type size.
use super::*;

#[derive(Default)]
pub(super) struct ReferencePaint {
    pub text: Vec<String>,
    pub index: usize,
    pub selected: Option<(usize, Span)>,
    pub area: Rect,
    pub reveal: Option<f32>,
}
impl ReferencePaint {
    pub(super) fn token(
        &mut self,
        hits: &mut Vec<Hit>,
        window: Option<usize>,
        rect: Rect,
        word: &str,
        continuation: bool,
    ) -> bool {
        if word.is_empty() {
            return false;
        }
        if self.text.len() <= self.index {
            self.text.resize_with(self.index + 1, String::new);
        }
        let text = &mut self.text[self.index];
        if !text.is_empty() && !continuation {
            text.push(' ');
        }
        let start = text.len();
        text.push_str(word);
        let span = Span {
            start,
            end: text.len(),
        };
        let selected = self
            .selected
            .is_some_and(|(i, s)| i == self.index && s.start <= start && s.end >= span.end);
        if selected {
            self.reveal.get_or_insert(rect.1 - self.area.1);
        }
        let top = rect.1.max(self.area.1);
        let bottom = (rect.1 + rect.3).min(self.area.1 + self.area.3);
        let end = (rect.0 + rect.2).min(self.area.0 + self.area.2);
        if bottom > top && end > rect.0 {
            hits.push(Hit {
                rect: Rect(rect.0, top, end - rect.0, bottom - top),
                window,
                action: ReferenceWord(self.index, span),
            });
        }
        selected
    }
}
impl Ui<'_> {
    pub(super) fn reference_token(&mut self, rect: Rect, word: &str) {
        if self
            .reference_paint
            .token(self.hits, self.id, rect, word, false)
        {
            self.c.fill(rect, 0., REFERENCE_SELECTION);
        }
    }
    pub(super) fn reference_line(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        width: f32,
        size: f32,
        color: u32,
    ) -> f32 {
        self.styled_reference(text, Rect(x, y, width, size), color, LineStyle::default())
    }
    pub(super) fn styled_reference(
        &mut self,
        text: &str,
        rect: Rect,
        color: u32,
        style: LineStyle,
    ) -> f32 {
        wrap_words(self.c, text, rect, color, style, |r, word, cont| {
            self.reference_paint
                .token(self.hits, self.id, r, word, cont)
        })
    }
}
