// SPDX-License-Identifier: MPL-2.0
use super::*;

impl Ui<'_> {
    pub(super) fn search_field(&mut self, area: Rect, action: Action, value: &str) {
        let Rect(x, y, w, h) = area;
        let field = Rect(x + 22., y, w - 26., h);
        let Some(editor) = self.inline.filter(|e| e.search_window() == self.id) else {
            if self.hit(area, action) {
                self.c.fill(area, 0., 0xf3ecde);
            }
            self.c.icon(LENS, x + 4., y + 6., 14., 1.6, FAINT);
            self.c.clip(field);
            let label = if action == SearchNotebook && value.is_empty() {
                self.t("Search notebook…", "Notizbuch durchsuchen…", "Quaere…")
            } else if value.is_empty() {
                self.t("Look up…", "Suchen…", "Quaere…")
            } else {
                value
            };
            self.c.text(
                UiFont,
                13.,
                field.0,
                y + 18.,
                label,
                if action == TopicSearch { BLUE } else { FAINT },
            );
            self.c.unclip();
            return;
        };
        self.c.fill(area, 0., 0xffffff);
        self.c.fill(Rect(x, y + h - 1., w, 1.), 0., BLUE);
        self.hit(Rect(x, y, 22., h), SubmitSearch);
        self.c.icon(LENS, x + 4., y + 6., 14., 1.6, BLUE);
        let before = &editor.text[..editor.cursor];
        let dx = self.c.width(UiFont, 13., before);
        let composing = self.c.width(UiFont, 13., &editor.preedit);
        let left = field.0 - (dx + composing - field.2 + 3.).max(0.);
        let mut text = editor.text.clone();
        text.insert_str(editor.cursor, &editor.preedit);
        self.c.clip(field);
        if editor.selected_all {
            self.c.fill(Rect(left, y + 4., dx, 18.), 0., SELECT);
        }
        self.c.text(UiFont, 13., left, y + 18., &text, INK);
        if composing > 0. {
            self.c
                .fill(Rect(left + dx, y + 21., composing, 1.), 0., BLUE);
        }
        self.c
            .fill(Rect(left + dx + composing, y + 5., 1., 16.), 0., BLUE);
        self.c.unclip();

        // Snap clicks to a grapheme boundary, even for letters with combining marks.
        let mut at = left;
        let mut edge = field.0;
        for (i, g) in editor.text.grapheme_indices(true) {
            let step = self.c.width(UiFont, 13., g);
            let next = (at + step / 2.).min(x + w);
            if next > edge {
                self.hit(Rect(edge, y, next - edge, h), SearchCursor(i));
                edge = next;
            }
            if edge >= x + w {
                break;
            }
            at += step;
        }
        if edge < x + w {
            self.hit(
                Rect(edge, y, x + w - edge, h),
                SearchCursor(editor.text.len()),
            );
        }
    }

    pub(super) fn analysis(&mut self, desc: &str, body: Rect, mut y: f32, size: f32) -> f32 {
        let mut highlight = SelectionRun::default();
        let mut words = desc.split_whitespace().peekable();
        let left = body.0 + 14.;
        let mut x = left;
        while let Some(mut word) = words.next() {
            if word == "future" && words.peek() == Some(&"perfect") {
                words.next();
                word = "future perfect";
            }
            let width = self.c.width(Roman, size, word);
            if x > left && x + width > body.0 + body.2 - 14. {
                x = left;
                y += size * 1.41;
            }
            let rect = Rect(x, y - size, width, size * 1.30);
            let selected = self
                .reference_paint
                .token(self.hits, self.id, rect, word, false);
            if selected {
                self.c.fill(highlight.join(rect), 0., REFERENCE_SELECTION);
            }
            let term = latin::guide_term(word);
            if let Some(term) = term {
                let area = Rect(x - 1., y - size, width + 2., size * 1.30);
                if self.clipped_hit(area, body, FindTerm(term)) && !selected {
                    self.c.fill(area, 0., SELECT);
                }
            }
            self.c.text(
                Roman,
                size,
                x,
                y,
                word,
                if term.is_some() { BLUE } else { INK },
            );
            x += width + size * 0.255;
        }
        y + size * 1.41
    }

    pub(super) fn topic_results(
        &mut self,
        topics: &[crate::study::Topic],
        hits: &[crate::study::TopicHit],
        body: Rect,
        mut y: f32,
        zoom: i32,
    ) -> f32 {
        if hits.is_empty() {
            let label = self.t(
                "No matching sections",
                "Keine passenden Abschnitte",
                "Nihil inventum",
            );
            return wrapped(
                self.c,
                label,
                body.0 + 13.,
                y + 23.,
                body.2 - 26.,
                15.,
                FAINT,
            );
        }
        let fs = 15. + zoom as f32;
        for hit in hits {
            let Some(t) = topics.get(hit.index) else {
                continue;
            };
            let x = body.0 + 13.;
            let width = body.2 - 26.;
            let top = y;
            y = wrapped(
                self.c,
                &format!("{}   {}", t.label, t.title),
                x,
                y + fs + 5.,
                width,
                fs,
                BLUE,
            );
            if let Some(text) = &hit.excerpt {
                y = wrapped(self.c, text, x, y, width, fs - 1., FAINT);
            }
            y -= fs * 0.55;
            let row = Rect(x - 4., top, width + 8., y - top);
            if self.clipped_hit(row, body, Guide(Some(hit.index))) {
                self.c
                    .fill(Rect(row.0 - 3., top + 3., 2., row.3 - 6.), 0., BLUE);
            }
            self.c.fill(Rect(row.0, y - 1., row.2, 1.), 0., LINE);
        }
        y
    }
}
