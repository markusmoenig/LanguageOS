// SPDX-License-Identifier: MPL-2.0
//! A notebook is a single sheet with two independent selectors and a searchable chapter.
use super::*;

pub(super) struct PageSurface {
    pub slip: Option<usize>,
    pub editing: bool,
    pub drop: bool,
}
impl Ui<'_> {
    pub(super) fn notebook(
        &mut self,
        win: &mut Window,
        books: &[Journal],
        r: Rect,
        active: bool,
        drop: bool,
        focus: bool,
    ) {
        let Rect(x, y, w, h) = r;
        let view = win.notebook.as_mut().unwrap();
        let book = &books[view.book];
        let hover = self.hit(r, Raise);
        self.hit(Rect(x, y, w, 40.), Move);
        self.skin.page(self.c, r, active);
        let l = x + 21.;
        let right = x + w - 21.;
        let cy = y + 20.;
        // A slender blue cloth spine distinguishes personal writing from printed sources.
        self.c.fill(Rect(x + 3., y + 4., 4., h - 12.), 1., BLUE);
        let title_width = if hover { w - 218. } else { w - 50. };
        let name = self.c.width(Italic, 16., &book.title);
        let area = Rect(l - 5., y + 6., title_width.min(name + 32.), 28.);
        if self.hit(area, Menu(9)) {
            self.c.fill(area, 0., SELECT);
        }
        self.c.icon(CHEV, l, y + 13., 14., 1.5, BLUE);
        self.c.clip(Rect(l + 19., y + 3., title_width - 25., 34.));
        self.c.text(Italic, 16., l + 19., cy + 6., &book.title, INK);
        self.c.unclip();
        if hover {
            self.type_buttons(right - 149., cy, win.zoom);
            self.c.fill(Rect(right - 99., cy - 8., 1., 16.), 0., LINE);
            self.button(Focus, right - 70., cy, FULL);
            self.button(Duplicate, right - 40., cy, WINDOWS);
            self.button(Close, right - 10., cy, CLOSE);
        }
        self.c.fill(Rect(l, y + 38., right - l, 1.), 0., LINE);
        let sy = y + 56.;
        let chapter_width = ((w - 50.) * 0.5).min(284.);
        let area = Rect(l - 5., sy - 13., chapter_width, 26.);
        if self.hit(area, Menu(10)) {
            self.c.fill(area, 0., SELECT);
        }
        self.c.icon(CHEV, l, sy - 7., 13., 1.5, BLUE);
        self.c.clip(area);
        self.c.text(
            UiFont,
            13.,
            l + 18.,
            sy + 5.,
            &book.chapters[view.chapter].title,
            BLUE,
        );
        self.c.unclip();
        let search = l + chapter_width;
        self.search_field(
            Rect(
                search,
                sy - 13.,
                right - search - if view.filter.is_empty() { 0. } else { 28. },
                26.,
            ),
            SearchNotebook,
            &view.filter,
        );
        if !view.filter.is_empty() {
            self.button(ClearNotebookSearch, right - 10., sy, CLOSE);
        }
        self.c.fill(Rect(l, y + 74., right - l, 1.), 0., LINE);
        let body = NotebookView::page_rect(r);
        let start = body.1 - win.scroll;
        let fs = 16. + win.zoom as f32;
        self.c.clip(body);
        let line = if view.filter.is_empty() {
            let line = self.page(
                view,
                &book.chapters[view.chapter],
                body,
                start,
                fs,
                PageSurface {
                    slip: None,
                    editing: active && self.inline.is_none(),
                    drop,
                },
            );
            if std::mem::take(&mut win.reveal)
                && let Some((row, _)) = view.caret()
            {
                let cy = view.rows[row].y;
                let pad = fs * 0.95;
                win.scroll += cy - cy.clamp(body.1 + pad, body.1 + body.3 - pad);
            }
            line
        } else {
            view.rows.clear();
            self.matches_in_notebook(book, body, start, &view.filter)
        };
        self.c.unclip();
        win.limit = (line - start - body.3 + 4.).max(0.);
        win.scroll = win.scroll.clamp(0., win.limit);
        if win.limit > 0. {
            let thumb = (body.3 * body.3 / (body.3 + win.limit)).max(12.);
            self.c.fill(
                Rect(
                    x + w - 11.,
                    body.1 + (body.3 - thumb) * win.scroll / win.limit,
                    2.,
                    thumb,
                ),
                0.,
                LINE,
            );
        }
        if !focus {
            self.hit(Rect(x + w - 19., y + h - 19., 19., 19.), Resize);
            if hover {
                self.c.icon(GRIP, x + w - 20., y + h - 20., 13., 1.3, FAINT);
            }
        }
        if drop {
            let label = self.t(
                "Release to insert here",
                "Zum Einfügen hier loslassen",
                "Hīc dēpōne",
            );
            self.c.fill(Rect(l, y + 40., body.2, 33.), 0., 0xe1ebf5);
            self.c
                .center(UiFont, 14., x + w * 0.5, sy + 5., label, BLUE);
            for xx in [x + 3., x + w - 6.] {
                self.c.fill(Rect(xx, y + 3., 3., h - 7.), 0., BLUE);
            }
            for yy in [y + 2., y + h - 6.] {
                self.c.fill(Rect(x + 3., yy, w - 8., 3.), 0., BLUE);
            }
        }
    }

    fn matches_in_notebook(&mut self, book: &Journal, body: Rect, start: f32, filter: &str) -> f32 {
        let query = filter.to_lowercase();
        let mut y = start;
        for (i, ch) in book.chapters.iter().enumerate() {
            let mut first = true;
            let mut pos = 0;
            let mut quotes = ch.quotes.iter();
            for part in ch.text.split_inclusive(['\n', OBJECT]) {
                let text = part.trim_end_matches(['\n', OBJECT]);
                let quote = part.ends_with(OBJECT).then(|| quotes.next().unwrap());
                let sample = if text.to_lowercase().contains(&query) {
                    Some((pos, text))
                } else if let Some(q) = quote
                    && (q.text.to_lowercase().contains(&query)
                        || q.label.to_lowercase().contains(&query))
                {
                    Some((pos + text.len(), q.text.as_str()))
                } else {
                    None
                };
                pos += part.len();
                let Some((at, s)) = sample else { continue };
                if first {
                    self.c.text(Italic, 15., body.0, y + 20., &ch.title, RED);
                    y += 27.;
                    first = false;
                }
                let mut offset = 0;
                let mut excerpt = s;
                if let Some(j) = s.to_lowercase().find(&query) {
                    let mut count = 0;
                    for (i, g) in s.grapheme_indices(true) {
                        if count >= j {
                            offset = i;
                            break;
                        }
                        count += g.to_lowercase().len();
                    }
                    let begin = s[..offset]
                        .grapheme_indices(true)
                        .rev()
                        .nth(24)
                        .map_or(0, |(i, _)| i);
                    excerpt = &s[begin..];
                }
                let target = if s == text { at + offset } else { at };
                let short = excerpt.graphemes(true).take(95).collect::<String>();
                let r = Rect(body.0, y, body.2, 28.);
                if self.clipped_hit(r, body, ChapterMatch(i, target)) {
                    self.c.fill(r, 0., SELECT);
                }
                self.c.text(Roman, 15., body.0 + 4., y + 19., &short, BLUE);
                y += 28.;
            }
        }
        if y == start {
            self.c.text(
                Italic,
                15.,
                body.0,
                start + 25.,
                self.t("No matches", "Keine Treffer", "Nihil inventum"),
                FAINT,
            );
        }
        y
    }

    pub(super) fn page(
        &mut self,
        view: &mut NotebookView,
        chapter: &WritingPage,
        body: Rect,
        start: f32,
        fs: f32,
        surface: PageSurface,
    ) -> f32 {
        self.hit(body, surface.slip.map_or(PageText, SlipText));
        let ink = if surface.slip.is_some() { BLUE } else { INK };
        let left = body.0 + 2.;
        let width = body.2 - 5.;
        let line_h = fs * 1.43;
        let selected = view.selection();
        let mut y = start + 5.;
        let mut offset = 0;
        let mut quote_index = 0;
        let mut widths = std::collections::HashMap::new();
        view.rows.clear();
        for part in chapter.text.split(['\n', OBJECT]) {
            let mut row = PageRow {
                y: y + line_h * 0.5,
                stops: vec![(offset, left)],
            };
            let mut x = left;
            for (start, word) in crate::multilingual::words(part) {
                let at = offset + start;
                let advance = *widths
                    .entry(word)
                    .or_insert_with(|| self.c.width(Roman, fs, word));
                if x > left && x + advance > left + width && !word.trim().is_empty() {
                    view.rows.push(row);
                    y += line_h;
                    x = left;
                    row = PageRow {
                        y: y + line_h * 0.5,
                        stops: vec![(at, left)],
                    };
                }
                let mut run = 0;
                let mut pen = x;
                for (i, g) in word.grapheme_indices(true) {
                    let step = *widths
                        .entry(g)
                        .or_insert_with(|| self.c.width(Roman, fs, g));
                    if advance > width && x > left && x + step > left + width {
                        self.c.text(Roman, fs, pen, y + fs, &word[run..i], ink);
                        view.rows.push(row);
                        y += line_h;
                        x = left;
                        row = PageRow {
                            y: y + line_h * 0.5,
                            stops: vec![(at + i, left)],
                        };
                        pen = left;
                        run = i;
                    }
                    let next = if i + g.len() == word.len() && run == 0 {
                        pen + advance
                    } else {
                        x + step
                    };
                    if selected.contains(&(at + i)) && y + line_h >= body.1 && y <= body.1 + body.3
                    {
                        self.c.fill(Rect(x, y, next - x, line_h), 0., 0xcbddee);
                    }
                    x = next;
                    row.stops.push((at + i + g.len(), x));
                }
                if y + line_h >= body.1 && y <= body.1 + body.3 {
                    self.c.text(Roman, fs, pen, y + fs, &word[run..], ink);
                }
            }
            view.rows.push(row);
            y += line_h;
            offset += part.len();
            match chapter.text[offset..].chars().next() {
                Some(OBJECT) => {
                    let q = &chapter.quotes[quote_index];
                    let top = y + 1.;
                    let indent = left + 16.;
                    if let Some(table) = &q.block {
                        let grid = Grid::new(self.c, table, width - 22., fs);
                        self.grid(&grid, indent, top, tables::Surface::Page);
                        y = top + grid.height + 17.;
                    } else {
                        y += fs + 4.;
                        for s in q.text.lines() {
                            y = wrapped(self.c, s, indent, y, width - 22., fs, INK);
                        }
                    }
                    self.c.fill(
                        Rect(left + 2., top, 2., y - top + 4.),
                        0.,
                        if selected.contains(&offset) {
                            BLUE
                        } else {
                            0xbaa88d
                        },
                    );
                    let label_y = y + 1.;
                    let mark = self.c.quads.len();
                    y = wrapped(
                        self.c,
                        &q.label,
                        indent + 18.,
                        label_y,
                        width - 40.,
                        13.,
                        BLUE,
                    );
                    let link = Rect(indent, label_y - 13., width - 18., y - label_y + 10.);
                    let action = surface
                        .slip
                        .map_or(OpenCitation(view.chapter, quote_index), |i| {
                            SlipCitation(i, quote_index)
                        });
                    if self.clipped_hit(link, body, action) {
                        self.c.quads.truncate(mark);
                        self.c.fill(link, 0., 0xe6edf2);
                        wrapped(
                            self.c,
                            &q.label,
                            indent + 18.,
                            label_y,
                            width - 40.,
                            13.,
                            BLUE,
                        );
                    }
                    self.c.icon(LINK, indent, label_y - 12., 14., 1.6, BLUE);
                    y -= 7.;
                    quote_index += 1;
                    offset += OBJECT.len_utf8();
                }
                Some('\n') => {
                    offset += 1;
                    y += fs * 0.26;
                }
                _ => {}
            }
        }
        if chapter.text.is_empty() && view.preedit.is_empty() {
            wrapped(
                self.c,
                self.t(
                    "Start writing or drag a passage here.",
                    "Schreibe hier oder ziehe eine Textstelle hierher.",
                    "Scrībe vel verba hūc trahe.",
                ),
                left + 4.,
                start + fs + 5.,
                width - 8.,
                fs,
                FAINT,
            );
        }
        if surface.drop
            && let Some(pos) = view.point(self.mouse)
            && let Some(row) = view.rows.iter().rev().find(|r| r.stops[0].0 <= pos)
            && let Some((_, x)) = row.stops.iter().find(|s| s.0 == pos)
        {
            self.c
                .fill(Rect(*x, row.y - fs * 1.43 * 0.5, 2., fs * 1.43), 0., RED);
        }

        if surface.editing
            && let Some((i, x)) = view.caret()
        {
            let top = view.rows[i].y - line_h * 0.5;
            let dx = self.c.width(Roman, fs, &view.preedit);
            if dx > 0. {
                self.c.fill(Rect(x, top, dx, line_h), 0., PAPER);
                self.c.text(Roman, fs, x, top + fs, &view.preedit, BLUE);
                self.c.fill(Rect(x, top + fs + 2., dx, 1.), 0., BLUE);
            }
            self.c.fill(
                Rect((x + dx).min(left + width), top, 1.3, fs + 4.),
                0.,
                BLUE,
            );
        }
        y
    }
}
