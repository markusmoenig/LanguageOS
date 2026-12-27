// SPDX-License-Identifier: MPL-2.0
//! Package-supplied typography. Source positions are always UTF-8 byte
//! offsets into the original book, including any transcription markers.
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::ops::Range;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    schema: u32,
    #[serde(default)]
    markers: Vec<char>,
    bold: Vec<[usize; 2]>,
    tables: Vec<crate::table::Spec>,
}

pub(crate) struct Styles {
    plain: String,
    pub(crate) markers: Vec<char>,
    pub tables: Vec<std::sync::Arc<crate::table::Table>>,
    // Start of each removed character and cumulative bytes removed through it.
    removed: Vec<(usize, usize)>,
    pub bold: Vec<Range<usize>>,
}

impl Styles {
    pub fn parse(text: &str, data: &str) -> Result<Self> {
        let spec: Spec = serde_json::from_str(data)?;
        ensure!(
            spec.schema == 3
                && spec.markers.len() <= 16
                && spec
                    .markers
                    .iter()
                    .all(|c| !c.is_alphanumeric() && !c.is_whitespace() && !c.is_control()),
            "Invalid styles schema or transcription markers"
        );
        let mut styles = Self {
            plain: String::with_capacity(text.len()),
            markers: spec.markers,
            removed: vec![],
            tables: vec![],
            bold: vec![],
        };
        for (i, c) in text.char_indices() {
            if styles.markers.contains(&c) {
                styles
                    .removed
                    .push((i, i + c.len_utf8() - styles.plain.len()));
            } else {
                styles.plain.push(c);
            }
        }
        let mut previous = 0;
        for [start, end] in spec.bold {
            ensure!(
                start >= previous && start < end && text.get(start..end).is_some(),
                "Bold ranges must be ordered, disjoint UTF-8 spans"
            );
            let range = styles.offset(start)..styles.offset(end);
            ensure!(!range.is_empty(), "Bold range contains only markers");
            styles.bold.push(range);
            previous = end;
        }
        let mut end = 0;
        let mut tables = Vec::new();
        for spec in spec.tables {
            let table = crate::table::Table::parse(spec, text, &styles)?;
            ensure!(end <= table.span.start, "Unordered or overlapping tables");
            end = table.span.end;
            tables.push(table);
        }
        // Compose one selectable reading stream after validating every
        // fragment against the unmodified text. Keep bold offsets in source order.
        if !tables.is_empty() {
            let mut visible = String::new();
            let mut from = 0;
            for t in &mut tables {
                visible.push_str(styles.slice(from..t.span.start));
                t.display_at = visible.len();
                visible.push_str(&t.plain);
                from = t.span.end;
            }
            visible.push_str(styles.slice(from..text.len()));
            styles.tables = tables.into_iter().map(std::sync::Arc::new).collect();
            styles.plain = visible;
        }
        Ok(styles)
    }

    pub fn offset(&self, pos: usize) -> usize {
        let i = self.removed.partition_point(|&(start, _)| start < pos);
        pos - if i == 0 { 0 } else { self.removed[i - 1].1 }
    }

    pub fn slice(&self, range: Range<usize>) -> &str {
        if range.is_empty() {
            return "";
        }
        let span = crate::document::Span {
            start: range.start,
            end: range.end,
        };
        let first = self.tables.partition_point(|t| t.span.end <= span.start);
        let last = self.tables.partition_point(|t| t.span.start < span.end);
        let outside = |i: usize, pos: usize| {
            if i == 0 {
                return self.offset(pos);
            }
            let t = &self.tables[i - 1];
            t.display_at + t.plain.len() + (self.offset(pos) - self.offset(t.span.end))
        };
        if first == last {
            return &self.plain[outside(first, span.start)..outside(last, span.end)];
        }
        let a = &self.tables[first];
        let b = &self.tables[last - 1];
        let start = if span.start < a.span.start {
            outside(first, span.start)
        } else {
            a.display_at + a.selection(span).start
        };
        let end = if span.end > b.span.end {
            outside(last, span.end)
        } else {
            b.display_at + b.selection(span).end
        };
        &self.plain[start..end]
    }

    pub fn table_at(&self, pos: usize) -> Option<&std::sync::Arc<crate::table::Table>> {
        let i = self.tables.partition_point(|t| t.span.end <= pos);
        self.tables.get(i).filter(|t| t.span.start <= pos)
    }

    pub fn strip_markers(&self, text: &mut String) {
        text.retain(|c| !self.markers.contains(&c));
    }

    // Project the source runs onto an excerpt, even when a lesson tool
    // assembles several non-contiguous rows or a glossary reflows a line.
    pub fn append_bold(&self, range: Range<usize>, dest: usize, out: &mut Vec<Range<usize>>) {
        let start = self.offset(range.start);
        let end = self.offset(range.end);
        let first = self.bold.partition_point(|r| r.end <= start);
        for run in &self.bold[first..] {
            if run.start >= end {
                break;
            }
            out.push(dest + (run.start.max(start) - start)..dest + (run.end.min(end) - start));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Styles;
    use crate::packages::Package;
    use serde_json::json;

    #[test]
    fn a_plain_book_can_style_one_word_and_keep_literal_quotes() {
        let manifest = json!({
            "schema":2, "id":"sample.french", "work":"sample", "scheme":"paragraph",
            "version":"1.0.0", "study_language":"fr", "author":"Test", "dependencies":[],
            "title":"Conversation", "format":"plain", "kind":"book", "distribution":"private"
        });
        let text = "«*été*» et *mer*";
        let styles = json!({"schema":3,"tables":[],"markers":["*"],"bold":[[3,8]]});
        let book = Package::from_files(
            [
                ("manifest.json".into(), manifest.to_string()),
                ("text.txt".into(), text.to_owned()),
                ("styles.json".into(), styles.to_string()),
            ]
            .into(),
        )
        .unwrap();
        assert_eq!(book.visible(0..text.len()), "«été» et mer");
        let style = book.styles.unwrap();
        assert_eq!(style.bold.len(), 1);
        assert_eq!(style.plain.get(style.bold[0].clone()), Some("été"));
        assert_eq!(style.slice(3..8), "été");
    }

    #[test]
    fn invalid_styles_are_rejected_before_rendering() {
        for bold in [
            json!([[1, 2]]),
            json!([[0, 4]]),
            json!([[0, 2], [0, 3]]),
            json!([[3, 3]]),
        ] {
            let data = json!({"schema":3,"tables":[],"bold":bold});
            assert!(Styles::parse("āb", &data.to_string()).is_err());
        }
        for marker in ["a", "\n", "two"] {
            let data = json!({"schema":3,"tables":[],"markers":[marker],"bold":[]});
            assert!(Styles::parse("example", &data.to_string()).is_err());
        }
    }

    #[test]
    fn diagram_reorders_labels_without_losing_source_addresses() {
        let raw = "ā\n\nb";
        let spec = json!({"schema":3,"bold":[],"tables":[{"span":[0,5],"weights":[1],
            "rows":[{"cells":[[1,[[4,5]]]]},{"cells":[[1,[[0,2]]]]}],
            "drawing":{"labels":[[200,500,300],[800,500,300]],"lines":[],"arrows":[[400,500,600,500]]}}]});
        let style = Styles::parse(raw, &spec.to_string()).unwrap();
        assert_eq!(style.slice(0..5), "b\nā");
        assert_eq!(style.slice(0..2), "ā");
        assert_eq!(style.slice(4..5), "b");
        for (key, value) in [
            ("labels", json!([[200, 500, 300]])),
            ("labels", json!([[200, 500, 300], [950, 500, 200]])),
            ("lines", json!([[0, 0, 0, 1001]])),
            ("arrows", json!([[1, 2, 3, 4]])),
        ] {
            let mut bad = spec.clone();
            bad["tables"][0]["drawing"][key] = value;
            assert!(Styles::parse(raw, &bad.to_string()).is_err());
        }
    }

    #[test]
    fn table_reads_across_cells_and_keeps_the_surrounding_prose() {
        let raw = "Start\n\nA | B | C | D\n\nEnd";
        let spec = json!({"schema":3,"bold":[],"tables":[{"span":[7,20],"weights":[1,1],
            "rows":[{"cells":[[1,[[7,8],[15,16]]],[1,[[11,12],[19,20]]]]}]}]});
        let style = Styles::parse(raw, &spec.to_string()).unwrap();
        assert_eq!(style.slice(0..raw.len()), "Start\n\nA C\tB D\n\nEnd");
        assert_eq!(style.slice(7..16), "A C");
        assert_eq!(style.slice(11..16), "C\tB");
        assert_eq!(style.slice(0..12), "Start\n\nA C\tB");
        assert_eq!(style.slice(15..raw.len()), "C\tB D\n\nEnd");
        for (path, value) in [
            ("/schema", json!(1)),
            ("/tables/0/span", json!([7, 18])),
            ("/tables/0/weights", json!([0, 1])),
            ("/tables/0/rows/0/cells/0/1/0", json!([1, 2])),
            ("/tables/0/rows/0/cells/1/1/0", json!([7, 8])),
            ("/tables/0/rows/0/cells", json!([[1, [[7, 8]]]])),
        ] {
            let mut bad = spec.clone();
            *bad.pointer_mut(path).unwrap() = value;
            assert!(Styles::parse(raw, &bad.to_string()).is_err(), "{path}");
        }
    }
}
