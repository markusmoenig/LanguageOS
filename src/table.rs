// SPDX-License-Identifier: MPL-2.0
//! A table or diagram presents a run of source paragraphs. A cell can join several
//! fragments from different print lines without moving the source addresses.
use crate::{document::Span, styles::Styles};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::ops::Range;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Spec {
    span: [usize; 2],
    weights: Vec<u16>,
    rows: Vec<RowSpec>,
    drawing: Option<Drawing>,
}
type Cells = Vec<(u8, Vec<[usize; 2]>)>;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Drawing {
    pub labels: Vec<[u16; 3]>,
    pub lines: Vec<[u16; 4]>,
    pub arrows: Vec<[u16; 4]>,
}

impl Drawing {
    fn validate(&self, rows: &[Row], cols: usize) -> Result<()> {
        ensure!(
            cols == 1
                && self.labels.len() == rows.len()
                && rows.iter().all(|r| matches!(r, Row::Cells { .. })),
            "Expected one cell per label"
        );
        for &[x, y, w] in &self.labels {
            ensure!(
                x <= 1000 && y > 0 && y < 1000 && w > 0 && w <= 2 * x.min(1000 - x),
                "Invalid label bounds"
            );
        }
        for &[x, y, u, v] in self.lines.iter().chain(&self.arrows) {
            ensure!(
                x.max(y).max(u).max(v) <= 1000 && ((x == u) != (y == v)),
                "Invalid connector"
            );
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum RowSpec {
    Band(Vec<String>),
    Header(Cells),
    Cells(Cells),
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Table {
    pub span: Span,
    pub weights: Vec<u16>,
    pub rows: Vec<Row>,
    pub drawing: Option<Drawing>,
    pub plain: String,
    #[serde(skip)]
    pub display_at: usize,
}
#[derive(Serialize, Deserialize)]
pub(crate) enum Row {
    Band(Vec<String>),
    Cells { header: bool, cells: Vec<Cell> },
}
#[derive(Serialize, Deserialize)]
pub(crate) struct Cell {
    pub cols: Range<usize>,
    pub words: Vec<Word>,
}
#[derive(Serialize, Deserialize)]
pub(crate) struct Word {
    pub span: Span,
    pub printed: Range<usize>,
    pub bold: bool,
    pub line: bool,
}

impl Table {
    pub fn parse(spec: Spec, text: &str, styles: &Styles) -> Result<Self> {
        let [start, end] = spec.span;
        ensure!(
            start < end
                && text.get(start..end).is_some_and(|s| !s.trim().is_empty())
                && (start == 0 || text[..start].ends_with('\n'))
                && (end == text.len() || text[end..].starts_with('\n')),
            "Expected whole paragraphs"
        );
        let cols = spec.weights.len();
        ensure!(
            (1..=12).contains(&cols) && !spec.weights.contains(&0),
            "Invalid column weights"
        );
        let mut rows = Vec::new();
        let mut plain = String::new();
        let mut fragments = Vec::new();
        for row in spec.rows {
            if !plain.is_empty() {
                plain.push('\n');
            }
            let (header, raw) = match row {
                RowSpec::Band(label) => {
                    ensure!(
                        !label.is_empty()
                            && cols.is_multiple_of(label.len())
                            && label
                                .iter()
                                .all(|s| !s.trim().is_empty() && !s.contains(char::is_control)),
                        "Invalid table heading"
                    );
                    plain.push_str(&label.join("\t"));
                    rows.push(Row::Band(label));
                    continue;
                }
                RowSpec::Header(raw) => (true, raw),
                RowSpec::Cells(raw) => (false, raw),
            };
            ensure!(
                raw.len() <= cols
                    && raw.iter().all(|(n, _)| *n > 0)
                    && raw.iter().map(|(n, _)| usize::from(*n)).sum::<usize>() == cols
                    && raw.iter().any(|(_, c)| !c.is_empty()),
                "Invalid table row"
            );
            let mut cells = Vec::new();
            let mut column = 0;
            for (width, field) in raw {
                if !cells.is_empty() {
                    plain.push('\t');
                }
                let mut cell = Vec::new();
                let mut last = start;
                for [a, b] in field {
                    ensure!(
                        last <= a
                            && a < b
                            && b <= end
                            && text.get(a..b).is_some_and(|s| !s.contains(['\n', '\r'])),
                        "Invalid table fragment"
                    );
                    fragments.push((a, b));
                    last = b;
                    let mut pos = a;
                    let mut line = true;
                    for part in text[a..b].split_inclusive(char::is_whitespace) {
                        let raw = part.trim_end();
                        let mut from = pos;
                        pos += part.len();
                        let mut to = from + raw.len();
                        let word = styles.slice(from..to);
                        if word.is_empty() {
                            continue;
                        }
                        // Trim hidden transcription marks from selectable source ranges.
                        let visible = raw.trim_matches(styles.markers.as_slice());
                        from += raw.len() - raw.trim_start_matches(styles.markers.as_slice()).len();
                        to = from + visible.len();
                        if !cell.is_empty() {
                            plain.push(' ');
                        }
                        let begin = plain.len();
                        plain.push_str(word);
                        let at = styles.offset(from);
                        let i = styles.bold.partition_point(|r| r.end <= at);
                        let bold = styles.bold.get(i).is_some_and(|r| r.contains(&at));
                        cell.push(Word {
                            span: Span {
                                start: from,
                                end: to,
                            },
                            printed: begin..plain.len(),
                            bold,
                            line,
                        });
                        line = false;
                    }
                    ensure!(!line, "Empty table fragment");
                }
                let next = column + usize::from(width);
                cells.push(Cell {
                    cols: column..next,
                    words: cell,
                });
                column = next;
            }
            rows.push(Row::Cells { header, cells });
        }
        fragments.sort_unstable();
        ensure!(
            !fragments.is_empty() && fragments.windows(2).all(|pair| pair[0].1 <= pair[1].0),
            "Missing data or overlapping table fragments"
        );
        if let Some(drawing) = &spec.drawing {
            drawing.validate(&rows, cols)?;
        }
        Ok(Self {
            drawing: spec.drawing,
            span: Span { start, end },
            weights: spec.weights,
            rows,
            plain,
            display_at: 0,
        })
    }

    // Saved clippings can outlive their source package. Check their local
    // layout and byte ranges before a page can draw or measure them.
    pub fn valid_snapshot(&self) -> bool {
        let cols = self.weights.len();
        (1..=12).contains(&cols)
            && !self.weights.contains(&0)
            && self
                .drawing
                .as_ref()
                .is_none_or(|d| d.validate(&self.rows, cols).is_ok())
            && self.rows.iter().all(|row| match row {
                Row::Band(labels) => !labels.is_empty() && cols.is_multiple_of(labels.len()),
                Row::Cells { cells, .. } => {
                    let mut next = 0;
                    cells.iter().all(|cell| {
                        let ok = cell.cols.start == next
                            && !cell.cols.is_empty()
                            && cell.cols.end <= cols;
                        next = cell.cols.end;
                        ok
                    }) && next == cols
                        && cells.iter().any(|cell| !cell.words.is_empty())
                }
            })
            && !self.rows.is_empty()
            && self.words().all(|w| {
                self.plain
                    .get(w.printed.clone())
                    .is_some_and(|s| !s.is_empty())
            })
    }

    pub fn words(&self) -> impl Iterator<Item = &Word> {
        self.rows
            .iter()
            .filter_map(|row| match row {
                Row::Cells { cells, .. } => Some(cells.iter().flat_map(|c| &c.words)),
                Row::Band(_) => None,
            })
            .flatten()
    }

    // Source order follows lines across the printed page. Logical order
    // follows the complete text of each cell, then the next column.
    pub fn selection(&self, span: Span) -> Range<usize> {
        if span.end <= self.span.start || span.start >= self.span.end {
            return 0..0;
        }
        if span.start <= self.span.start && span.end >= self.span.end {
            return 0..self.plain.len();
        }
        let first = self.words().find(|w| w.span.start == span.start);
        let last = self.words().find(|w| w.span.end == span.end);
        match (first, last) {
            (Some(a), Some(b)) => {
                a.printed.start.min(b.printed.start)..a.printed.end.max(b.printed.end)
            }
            _ => {
                first.map_or(0, |w| w.printed.start)
                    ..last.map_or(self.plain.len(), |w| w.printed.end)
            }
        }
    }
}
