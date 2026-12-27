// SPDX-License-Identifier: MPL-2.0
//! Shared table layout for the Reader and searchable study guides.
use super::*;
use crate::{
    paint::Face,
    table::{Row, Table, Word},
};
use unicode_segmentation::UnicodeSegmentation;

struct Piece<'a> {
    rect: Rect,
    text: &'a str,
    face: Face,
    size: f32,
    color: u32,
    source: Option<&'a Word>,
    continuation: bool,
}

#[derive(Default)]
pub(super) struct Grid<'a> {
    pieces: Vec<Piece<'a>>,
    lines: Vec<(Rect, u32)>,
    heads: Vec<(f32, f32, &'static str)>,
    pub height: f32,
}

fn font(word: &Word, header: bool, size: f32) -> (Face, f32) {
    if header {
        (Bold, (size * 0.81).max(10.))
    } else if word.bold {
        (RomanBold, size)
    } else {
        (Roman, size)
    }
}

impl<'a> Grid<'a> {
    pub fn new(c: &mut Canvas, table: &'a Table, width: f32, size: f32) -> Self {
        let mut grid = Self::default();
        let mut size = (size * 0.82).max(12.);
        if let Some(drawing) = &table.drawing {
            return Self::diagram(c, table, drawing, width, size);
        }
        let count = table.weights.len();
        let pad = (width / count as f32 * 0.055).clamp(2., 7.);
        let space = width - 2. * pad * count as f32;
        // Keep the longest form in each column intact where the viewport allows.
        let mut widths = vec![0f32; count];
        for row in &table.rows {
            if let Row::Cells { header, cells } = row {
                for cell in cells.iter().filter(|cell| cell.cols.len() == 1) {
                    let w = &mut widths[cell.cols.start];
                    for word in &cell.words {
                        let (face, fs) = font(word, *header, size);
                        *w = w.max(c.width(face, fs, &table.plain[word.printed.clone()]) + 1.);
                    }
                }
            }
        }
        let total: f32 = widths.iter().sum();
        let weights: f32 = table.weights.iter().map(|&w| f32::from(w)).sum();
        let scale = (space / total).min(1.);
        size = (size * scale.max(0.86)).max(12.);
        for (w, weight) in widths.iter_mut().zip(&table.weights) {
            *w = *w * scale + (space - total).max(0.) * f32::from(*weight) / weights;
        }
        let mut y = 0.;
        for row in &table.rows {
            match row {
                Row::Band(labels) => {
                    let fs = (size * 0.92).max(11.);
                    let top = y;
                    let mut left = 0.;
                    for (label, columns) in labels.iter().zip(widths.chunks(count / labels.len())) {
                        let right = left + columns.iter().map(|w| w + 2. * pad).sum::<f32>();
                        let mut x = left + pad;
                        let mut dy = top + 4.;
                        for word in label.split_whitespace() {
                            let w = c.width(Bold, fs, word);
                            if x > left + pad && x + w > right - pad {
                                dy += fs * 1.3;
                                x = left + pad;
                            }
                            grid.pieces.push(Piece {
                                rect: Rect(x, dy, w, fs * 1.3),
                                text: word,
                                face: Bold,
                                size: fs,
                                color: RED,
                                source: None,
                                continuation: false,
                            });
                            x += w + fs * 0.3;
                        }
                        y = y.max(dy + fs * 1.3 + 4.);
                        left = right;
                    }
                    grid.lines.push((Rect(0., top, width, y - top), 0xf3ecdf));
                }
                Row::Cells { header, cells } => {
                    let top = y;
                    let mut x = 0.;
                    let mut dividers = Vec::new();
                    for cell in cells {
                        let w = widths[cell.cols.clone()].iter().sum::<f32>()
                            + (cell.cols.len() - 1) as f32 * 2. * pad;
                        let mut dx = 0.;
                        let mut dy = top + 5.;
                        for word in &cell.words {
                            let (face, fs) = font(word, *header, size);
                            let value = &table.plain[word.printed.clone()];
                            let advance = c.width(face, fs, value);
                            if dx > 0. && (dx + advance > w || (word.line && !header)) {
                                dy += fs * 1.28;
                                dx = 0.;
                            }
                            let mut place = |s: &'a str, a: f32, continuation: bool| {
                                if dx > 0. && dx + a > w {
                                    dy += fs * 1.28;
                                    dx = 0.;
                                }
                                grid.pieces.push(Piece {
                                    rect: Rect(x + pad + dx, dy, a, fs * 1.25),
                                    text: s,
                                    face,
                                    size: fs,
                                    color: if *header { FAINT } else { INK },
                                    source: Some(word),
                                    continuation,
                                });
                                dx += a;
                            };
                            if advance <= w {
                                place(value, advance, false);
                            } else {
                                for (i, g) in value.grapheme_indices(true) {
                                    place(g, c.width(face, fs, g), i > 0);
                                }
                            }
                            dx += fs * 0.26;
                            y = y.max(dy + fs * 1.28 + 5.);
                        }
                        x += w + pad * 2.;
                        if cell.cols.end < count {
                            dividers.push(x);
                        }
                    }
                    if *header {
                        grid.lines.push((Rect(0., top, width, y - top), 0xf7f2e9));
                    }
                    for x in dividers {
                        grid.lines.push((Rect(x, top, 0.7, y - top), 0xe4dac9));
                    }
                }
            }
            grid.lines.push((Rect(0., y, width, 0.8), LINE));
            y += 1.;
        }
        grid.height = y;
        grid
    }

    // Label positions are fractions of the diagram. Measure the actual words
    // first, then stretch vertically to keep text clear of nearby connectors.
    fn diagram(
        c: &mut Canvas,
        table: &'a Table,
        drawing: &crate::table::Drawing,
        width: f32,
        size: f32,
    ) -> Self {
        let mut grid = Self {
            height: size * 9.,
            ..Self::default()
        };
        let scale = width / 1000.;
        let mut labels = Vec::new();
        for (&[cx, cy, extent], row) in drawing.labels.iter().zip(&table.rows) {
            let Row::Cells { cells, .. } = row else {
                unreachable!()
            };
            let words = &cells[0].words;
            let limit = extent as f32 * scale;
            let mut fs = size;
            for word in words {
                let (face, _) = font(word, false, size);
                let advance = c.width(face, size, &table.plain[word.printed.clone()]);
                fs = fs.min(size * limit / advance.max(1.));
            }
            let mut lines = vec![(0., Vec::new())];
            for word in words {
                let (face, _) = font(word, false, fs);
                let text = &table.plain[word.printed.clone()];
                let w = c.width(face, fs, text);
                let gap = fs * 0.26;
                let (used, _) = lines.last().unwrap();
                if *used > 0. && used + gap + w > limit {
                    lines.push((0., Vec::new()));
                }
                let (used, line) = lines.last_mut().unwrap();
                if *used > 0. {
                    *used += gap;
                }
                line.push(Piece {
                    rect: Rect(*used, 0., w, fs * 1.25),
                    text,
                    face,
                    size: fs,
                    color: INK,
                    source: Some(word),
                    continuation: false,
                });
                *used += w;
            }
            let h = lines.len() as f32 * fs * 1.25;
            let left = cx - extent / 2;
            let right = cx + extent / 2;
            let mut clearance = cy.min(1000 - cy) as f32;
            for &[x, y, u, v] in drawing.lines.iter().chain(&drawing.arrows) {
                if x.min(u) <= right && x.max(u) >= left {
                    clearance = clearance.min(cy.abs_diff(y).min(cy.abs_diff(v)) as f32);
                }
            }
            for &[x, y, w] in &drawing.labels {
                if x + w / 2 > left && x - w / 2 < right && y != cy {
                    clearance = clearance.min(cy.abs_diff(y) as f32 * 0.5);
                }
            }
            grid.height = grid.height.max((h * 0.5 + 4.) * 1000. / clearance.max(1.));
            labels.push((cx, cy, h, lines));
        }
        let sy = grid.height / 1000.;
        for (cx, cy, h, lines) in labels {
            let mut y = cy as f32 * sy - h * 0.5;
            for (used, line) in lines {
                let height = line[0].rect.3;
                for mut piece in line {
                    piece.rect.0 += cx as f32 * scale - used * 0.5;
                    piece.rect.1 = y;
                    grid.pieces.push(piece);
                }
                y += height;
            }
        }
        for &[x, y, u, v] in drawing.lines.iter().chain(&drawing.arrows) {
            let r = Rect(
                x.min(u) as f32 * scale - 0.6,
                y.min(v) as f32 * sy - 0.6,
                x.abs_diff(u) as f32 * scale + 1.2,
                y.abs_diff(v) as f32 * sy + 1.2,
            );
            grid.lines.push((r, RED));
        }
        for &[x, y, u, v] in &drawing.arrows {
            let path = if u > x {
                "M4 3 L13 12 L4 21"
            } else if u < x {
                "M20 3 L11 12 L20 21"
            } else if v > y {
                "M3 4 L12 13 L21 4"
            } else {
                "M3 20 L12 11 L21 20"
            };
            grid.heads.push((u as f32 * scale, v as f32 * sy, path));
        }
        grid
    }

    pub fn first_visible(&self, top: f32) -> Option<usize> {
        self.pieces
            .iter()
            .filter(|p| p.rect.1 >= top && p.source.is_some())
            .min_by(|a, b| a.rect.1.total_cmp(&b.rect.1))
            .and_then(|p| p.source.map(|w| w.span.start))
    }

    pub fn word_top(&self, start: usize) -> Option<f32> {
        self.pieces
            .iter()
            .find(|p| p.source.is_some_and(|s| s.span.start == start))
            .map(|p| p.rect.1)
    }
}

#[derive(Clone, Copy)]
pub(super) enum Surface<'a> {
    Reader(&'a Window, &'a Document, Rect, &'a Table),
    Guide,
    Page,
}

impl Ui<'_> {
    // Place the grip in the margin, so a press on a form always selects it.
    // Keep it reachable while scrolling through a long paradigm.
    pub(super) fn table_grip(&mut self, table: &Table, area: Rect, body: Rect, label_height: f32) {
        let Rect(x, y, w, h) = area;
        let bottom = y + h;
        let top = y + label_height;
        let left = if label_height > 0. && x - body.0 >= 44. {
            x - 44.
        } else {
            x - 21.
        };
        let grip = Rect(left, top.max(body.1), 20., 20.);
        if bottom < grip.1 + 19. || grip.1 + 20. > body.1 + body.3 {
            return;
        }
        let over = self.hit(grip, ClipTable(table.span.start));
        if over
            || (body.contains(self.mouse) && Rect(left, y, x + w - left, h).contains(self.mouse))
        {
            if over {
                self.c.fill(grip, 3., 0xf5e1aa);
            }
            self.c.icon(
                STICKY,
                grip.0 + 2.,
                grip.1 + 2.,
                16.,
                1.7,
                if over { RED } else { FAINT },
            );
        }
    }
    pub(super) fn grid(&mut self, grid: &Grid<'_>, x: f32, y: f32, surface: Surface) {
        for &(Rect(dx, dy, w, h), color) in &grid.lines {
            self.c.fill(Rect(x + dx, y + dy, w, h), 0., color);
        }
        for &(dx, dy, path) in &grid.heads {
            self.c.icon(path, x + dx - 6., y + dy - 6., 12., 2.8, RED);
        }
        let selected = match surface {
            Surface::Reader(w, _, _, table) => w.span.map(|s| table.selection(s)),
            _ => None,
        };
        for p in &grid.pieces {
            let Rect(dx, dy, w, h) = p.rect;
            let r = Rect(x + dx, y + dy, w, h);
            if let Surface::Reader(_, doc, body, table) = surface {
                let top = r.1.max(body.1);
                let bottom = (r.1 + h).min(body.1 + body.3);
                if top >= bottom {
                    continue;
                }
                if let Some(word) = p.source {
                    let span = word.span;
                    let over = self.hit(Rect(r.0, top, w, bottom - top), Word(span));
                    if selected
                        .as_ref()
                        .is_some_and(|range| range.contains(&word.printed.start))
                    {
                        self.c.fill(r, 0., SELECT);
                    } else if over {
                        self.c.fill(r, 0., 0xf0eae0);
                    }
                    for (i, note) in doc.notes.iter().enumerate() {
                        if table.selection(note.span).contains(&word.printed.start) {
                            self.c.fill(Rect(r.0, r.1 + h - 1., w, 1.5), 0., BLUE);
                            if span.start == note.span.start && !p.continuation {
                                let icon = Rect(x - 25., r.1, 20., 20.);
                                self.hit(icon, Note(i));
                                self.c.icon(NOTE, icon.0, icon.1, 16., 1.6, BLUE);
                            }
                        }
                    }
                }
            } else if matches!(surface, Surface::Guide)
                && self
                    .reference_paint
                    .token(self.hits, self.id, r, p.text, p.continuation)
            {
                self.c.fill(r, 0., REFERENCE_SELECTION);
            }
            self.c
                .text(p.face, p.size, r.0, r.1 + p.size, p.text, p.color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_course_table_fits_reader_and_grammar_widths() {
        let book = crate::packages::Package::load(std::path::Path::new(
            "data/library/dooge.latin.losbook",
        ))
        .unwrap();
        let tables = &book.styles.as_ref().unwrap().tables;
        assert_eq!(tables.iter().filter(|t| t.drawing.is_some()).count(), 6);
        assert_eq!(tables.len(), 472);
        let mut canvas = Canvas::new().unwrap();
        for check in ["domin-ā´rum", "domin-īs", "Pluperfect", "SPEAKER", "Place"] {
            assert!(tables.iter().any(|t| t.plain.contains(check)));
        }
        for table in tables {
            for (width, size) in [
                (277., 18.),
                (285., 22.),
                (334., 16.),
                (372., 18.),
                (940., 24.),
            ] {
                let grid = Grid::new(&mut canvas, table, width, size);
                for (i, p) in grid.pieces.iter().enumerate() {
                    let Rect(x, y, w, h) = p.rect;
                    assert!(
                        x >= 0. && x + w <= width + 0.1 && y >= 0. && y + h <= grid.height,
                        "{} {:?} at {width}",
                        p.text,
                        p.rect
                    );
                    if table.drawing.is_some() {
                        for &(Rect(a, b, c, d), _) in &grid.lines {
                            assert!(
                                x + w <= a || a + c <= x || y + h <= b || b + d <= y,
                                "{} overlaps a connector at {width}",
                                p.text
                            );
                        }
                    }
                    for other in &grid.pieces[..i] {
                        let Rect(a, b, c, d) = other.rect;
                        assert!(
                            x + w <= a + 0.1
                                || a + c <= x + 0.1
                                || y + h <= b + 0.1
                                || b + d <= y + 0.1,
                            "{} and {} at {width}",
                            p.text,
                            other.text
                        );
                    }
                }
                for word in table.words() {
                    assert!(grid.word_top(word.span.start).is_some());
                }
            }
        }
    }
}
