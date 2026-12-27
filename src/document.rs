// SPDX-License-Identifier: MPL-2.0
//! Editions are immutable text snapshots. Ranges use byte offsets into the exact UTF-8 source.
use crate::{
    alignment::Correction,
    packages::{Package, Source},
};
use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}
impl Span {
    pub fn through(self, other: Self) -> Self {
        Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}
#[derive(Serialize, Deserialize)]
pub struct Annotation {
    pub span: Span,
    pub text: String,
}
#[derive(Serialize, Deserialize)]
pub struct Document {
    pub title: String,
    pub source: Source,
    pub notes: Vec<Annotation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub corrections: Vec<Correction>,
    #[serde(skip)]
    pub words: Vec<Span>,
    #[serde(skip)]
    pub paragraphs: Vec<usize>,
}

impl Document {
    pub fn new(title: String, text: String) -> Self {
        Self::from_source(
            title,
            Source::Imported {
                text,
                id: crate::packages::fresh_id(),
            },
        )
    }
    pub fn package(book: Package) -> Self {
        Self::from_source(
            book.meta.title.clone(),
            Source::Package {
                key: book.key.clone(),
                data: Some(Box::new(book)),
            },
        )
    }
    pub(crate) fn from_source(title: String, source: Source) -> Self {
        let mut doc = Self {
            title,
            source,
            notes: vec![],
            corrections: vec![],
            words: vec![],
            paragraphs: vec![],
        };
        // Standalone entries already have a headword index. They are displayed
        // as lookup results and never opened in the paragraph reader.
        if !doc
            .source
            .package()
            .is_some_and(|p| matches!(p.meta.format, crate::packages::Format::Entries))
        {
            doc.index();
        }
        doc
    }
    pub fn index(&mut self) {
        let text = self.source.text();
        self.paragraphs.clear();
        let mut blank = true;
        let mut pos = 0;
        while pos < text.len() {
            let line = &text[pos..];
            let end = line.find(['\r', '\n']).unwrap_or(line.len());
            let empty = line[..end].trim_matches([' ', '\t']).is_empty();
            if blank && !empty {
                self.paragraphs.push(pos);
            }
            blank = empty;
            pos += end
                + if line[end..].starts_with("\r\n") {
                    2
                } else {
                    1
                };
        }
        self.words = self
            .tokens()
            .filter(|(_, part)| part.chars().any(char::is_alphanumeric))
            .map(|(start, w)| Span {
                start,
                end: start + w.len(),
            })
            .collect();
        if let Some(styles) = self.source.package().and_then(|p| p.styles.as_ref()) {
            let source = std::mem::take(&mut self.words);
            self.words.reserve(source.len());
            let mut cursor = 0;
            for table in &styles.tables {
                let a = source.partition_point(|w| w.start < table.span.start);
                self.words.extend_from_slice(&source[cursor..a]);
                let base = self.words.len();
                self.words.extend(
                    table
                        .words()
                        .filter(|w| table.plain[w.printed.clone()].contains(char::is_alphanumeric))
                        .map(|w| w.span),
                );
                self.words[base..].sort_by_key(|w| w.start);
                cursor = source.partition_point(|w| w.start < table.span.end);
            }
            self.words.extend_from_slice(&source[cursor..]);
        }
    }
    pub(crate) fn table_at(&self, pos: usize) -> Option<&crate::table::Table> {
        self.styles()?.table_at(pos).map(|t| t.as_ref())
    }
    // Teaching texts divide a word with stress marks or a hyphen at
    // the inflection. Both hit testing and keyboard navigation use this split.
    pub(crate) fn tokens(&self) -> impl Iterator<Item = (usize, &str)> {
        let text = self.source.text();
        let joiners = self
            .source
            .package()
            .and_then(|p| p.publication.as_ref())
            .map_or("", |p| p.word_joiners.as_str());
        let mut chunks = text.split_word_bound_indices().peekable();
        std::iter::from_fn(move || {
            let (start, part) = chunks.next()?;
            let mut end = start + part.len();
            if !joiners.is_empty() && part.ends_with(char::is_alphabetic) {
                while let Some(&(_, mark)) = chunks.peek() {
                    if !joiners.contains(mark) || mark.chars().count() != 1 {
                        break;
                    }
                    let next = end + mark.len();
                    if !text[next..].starts_with(char::is_alphabetic) {
                        break;
                    }
                    chunks.next();
                    let (_, word) = chunks.next()?;
                    end = next + word.len();
                }
            }
            Some((start, &text[start..end]))
        })
    }
    // Replay only edits whose original position and anchor group still match.
    // The in-memory package is reloaded from disk on every catalog refresh.
    pub fn restore_corrections(&mut self) {
        if let Source::Package {
            data: Some(book), ..
        } = &mut self.source
            && let Some(map) = &mut book.alignment
        {
            self.corrections
                .retain(|edit| map.apply(&book.text, edit, false));
        }
    }
    pub fn move_section(&mut self, from: usize, to: usize) -> bool {
        let Source::Package {
            data: Some(book), ..
        } = &mut self.source
        else {
            return false;
        };
        let Some(map) = &mut book.alignment else {
            return false;
        };
        let Some(segment) = map.at(from) else {
            return false;
        };
        let edit = Correction {
            anchors: segment.anchors.clone(),
            from,
            to,
        };
        if !map.apply(&book.text, &edit, false) {
            return false;
        }
        self.corrections.push(edit);
        true
    }
    pub fn undo_section(&mut self) -> bool {
        if let Source::Package {
            data: Some(book), ..
        } = &mut self.source
            && let Some(map) = &mut book.alignment
            && let Some(edit) = self.corrections.last()
            && map.apply(&book.text, edit, true)
        {
            self.corrections.pop();
            return true;
        }
        false
    }
    pub fn address(&self, s: Span) -> String {
        let first = self.paragraphs.partition_point(|&p| p <= s.start);
        let last = self.paragraphs.partition_point(|&p| p < s.end);
        if let Some(p) = self.source.package()
            && let Some(v) = &p.volume
        {
            let a = &v.sections[first.saturating_sub(1)];
            let b = &v.sections[last.saturating_sub(1)];
            let book = v.chapters[v.chapter_at(s.start)].book;
            let prefix = p.meta.prefix(book);
            let a = p.meta.section_label(a);
            let b = p.meta.section_label(b);
            let end_book = v.chapters[v.chapter_at(s.end.saturating_sub(1))].book;
            if p.meta.verse_numbers() && end_book != book {
                return format!("{prefix} {a}–{} {b}", p.meta.prefix(end_book));
            }
            return if a == b {
                format!("{prefix} {a}")
            } else {
                format!("{prefix} {a}–{b}")
            };
        }
        let range = if last > first {
            format!("{first}–{last}")
        } else {
            first.to_string()
        };
        format!("¶{range}")
    }
    pub fn display_title(&self) -> String {
        if let Some(p) = self.source.package()
            && p.meta.kind == crate::packages::Resource::Translation
        {
            let mut label = format!("{}  ·  {}", p.meta.language, self.title);
            if let Some(t) = &p.meta.translator {
                label.push_str("  ·  ");
                label.push_str(t)
            }
            label
        } else {
            self.title.clone()
        }
    }
    pub fn citation(&self, s: Span) -> String {
        format!(
            "{}  ·  {}  ·  “{}”",
            self.display_title(),
            self.address(s),
            self.slice(s)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        )
    }
    pub fn slice(&self, s: Span) -> &str {
        if let Some(p) = self.source.package() {
            return p.visible(s.start..s.end);
        }
        &self.source.text()[s.start..s.end]
    }
    pub(crate) fn styles(&self) -> Option<&crate::styles::Styles> {
        self.source.package()?.styles.as_ref()
    }
    pub fn valid(&self, s: Span) -> bool {
        s.start < s.end && self.source.text().get(s.start..s.end).is_some()
    }
    pub fn note(&self, span: Span) -> Option<usize> {
        self.notes.iter().position(|a| a.span == span)
    }
    pub fn annotate(&mut self, span: Span, text: String) {
        if let Some(i) = self.note(span) {
            if text.trim().is_empty() {
                self.notes.remove(i);
            } else {
                self.notes[i].text = text;
            }
        } else if !text.trim().is_empty() {
            self.notes.push(Annotation { span, text })
        }
    }
}
