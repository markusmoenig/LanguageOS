// SPDX-License-Identifier: MPL-2.0
//! Data-only dictionary entries and optional inflected forms.
//! Several analyses can point to the same definition without copying it.
use anyhow::{Context, Result, ensure};
use std::collections::HashMap;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

pub fn greek(s: &str) -> bool {
    s.chars()
        .any(|c| matches!(c, '\u{0370}'..='\u{03ff}' | '\u{1f00}'..='\u{1fff}'))
}

pub fn key(word: &str) -> String {
    let lower = word.trim().to_lowercase();
    // Cantillation and meteg belong to the reading, not the dictionary key.
    // Canonical ordering also handles different placements of dagesh and vowels.
    if lower.chars().any(|c| matches!(c, '\u{0590}'..='\u{05ff}')) {
        return lower
            .nfd()
            .filter(|c| !matches!(c, '\u{0591}'..='\u{05af}' | '\u{05bd}'))
            .collect();
    }
    if !greek(&lower) {
        return lower;
    }
    lower
        .nfd()
        .map(|c| match c {
            'ς' => 'σ',
            '\u{300}' => '\u{301}', // contextual grave
            _ => c,
        })
        .nfc()
        .collect()
}

// An unmarked query can find all readings. A marked query stays specific.
pub fn keys(key: String) -> impl Iterator<Item = String> {
    let pointed = key
        .chars()
        .any(|c| matches!(c, '\u{05b0}'..='\u{05c7}') && is_combining_mark(c));
    let folded = (greek(&key) || pointed)
        .then(|| {
            key.nfd()
                .filter(|&c| !is_combining_mark(c))
                .collect::<String>()
        })
        .filter(|s| !s.is_empty() && *s != key);
    std::iter::once(key).chain(folded)
}

#[derive(Default)]
pub(crate) struct Entries {
    rows: Vec<(String, String)>,
    index: HashMap<String, Vec<Hit>>,
}
struct Hit {
    row: usize,
    detail: Option<std::sync::Arc<str>>,
}

impl Entries {
    pub fn parse(data: &str) -> Result<Self> {
        let mut entries = Self::default();
        for (i, line) in data.lines().enumerate() {
            let (head, definition) = line
                .split_once('\t')
                .with_context(|| format!("missing tab at entry {}", i + 1))?;
            let (head, definition) = (head.trim(), definition.trim());
            ensure!(
                !head.is_empty() && !definition.is_empty(),
                "empty entry {}",
                i + 1
            );
            entries.rows.push((head.to_owned(), definition.to_owned()));
            for k in keys(key(head)) {
                entries.index.entry(k).or_default().push(Hit {
                    row: i,
                    detail: None,
                });
            }
        }
        Ok(entries)
    }

    pub fn forms(&mut self, data: &str) -> Result<()> {
        for (i, line) in data.lines().enumerate() {
            let mut fields = line.split('\t');
            let form = fields.next().unwrap().trim();
            let row = fields
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .and_then(|n| n.checked_sub(1))
                .filter(|&n| n < self.rows.len())
                .with_context(|| format!("invalid headword at form {}", i + 1))?;
            let analysis = fields.next().unwrap_or("").trim();
            ensure!(
                !form.is_empty() && !analysis.is_empty() && fields.next().is_none(),
                "invalid form {}",
                i + 1
            );
            let detail: std::sync::Arc<str> = format!("{form} · {analysis}").into();
            for k in keys(key(form)) {
                let hits = self.index.entry(k).or_default();
                if let Some(h) = hits.iter_mut().find(|h| h.row == row && h.detail.is_none()) {
                    h.detail = Some(detail.clone());
                } else {
                    hits.push(Hit {
                        row,
                        detail: Some(detail.clone()),
                    });
                }
            }
        }
        Ok(())
    }

    pub fn lookup(&self, word: &str) -> Vec<crate::latin::Match> {
        let term = key(word);
        self.index
            .get(&term)
            .or_else(|| {
                // Headword indexes may omit vowel length present in a textbook.
                let bare = term
                    .nfd()
                    .filter(|&c| !matches!(c, '\u{304}' | '\u{306}'))
                    .nfc()
                    .collect::<String>();
                self.index.get(&bare)
            })
            .into_iter()
            .flatten()
            .map(|hit| {
                let (head, def) = &self.rows[hit.row];
                crate::latin::Match {
                    head: head.clone(),
                    definition: match &hit.detail {
                        Some(d) => format!("{d} · {def}"),
                        None => def.clone(),
                    },
                    ..Default::default()
                }
            })
            .collect()
    }
}

#[test]
fn cantillation_does_not_hide_hebrew_headwords() {
    let entries = Entries::parse("אָב\tH1\nאַב\tH2\nבָּרָא\tH1254\n").unwrap();
    assert_eq!(entries.lookup("אב").len(), 2);
    assert_eq!(entries.lookup("אָ֑ב")[0].definition, "H1");
    assert_eq!(entries.lookup("אַ֖ב").len(), 1);
    assert_eq!(entries.lookup("בָּרָ֣א")[0].definition, "H1254");
}
