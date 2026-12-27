// SPDX-License-Identifier: MPL-2.0
//! Small independent references, never embedded in a reader's source.
use crate::desk::{NotebookView, WritingPage};
use crate::{latin, paint::Rect};
use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Topic {
    pub label: String,
    pub title: String,
    pub body: String,
    #[serde(skip)]
    pub bold: Vec<std::ops::Range<usize>>,
    #[serde(skip)]
    pub(crate) tables: Vec<(usize, std::sync::Arc<crate::table::Table>)>,
}

pub(crate) struct TopicHit {
    pub index: usize,
    pub excerpt: Option<String>,
}

// Work in the original text so a lowercase expansion can never split a character.
fn excerpt(body: &str, q: &str) -> Option<String> {
    let line = body
        .lines()
        .find(|line| line.to_lowercase().contains(q))?
        .trim();
    let offset = line.to_lowercase().find(q)?;
    let mut bytes = 0;
    let mut before = 0;
    for g in line.graphemes(true) {
        if bytes >= offset {
            break;
        }
        bytes += g.to_lowercase().len();
        before += 1usize;
    }
    let start = before.saturating_sub(28);
    let mut gs = line.graphemes(true).skip(start);
    let mut text = String::new();
    if start != 0 {
        text.push('…');
    }
    text.extend(gs.by_ref().take(96));
    if gs.next().is_some() {
        text.push('…');
    }
    Some(text)
}

pub(crate) fn search(topics: &[Topic], query: &str) -> Vec<TopicHit> {
    let q = query.to_lowercase();
    let mut headings = Vec::new();
    let mut passages = Vec::new();
    let mut partial = Vec::new();
    // "perfect" should not take a reader to "imperfect" or "pluperfect".
    let whole = |s: &str| {
        s.match_indices(&q).any(|(at, _)| {
            !s[..at].ends_with(char::is_alphanumeric)
                && !s[at + q.len()..].starts_with(char::is_alphanumeric)
        })
    };
    for (index, t) in topics.iter().enumerate() {
        let title = t.title.to_lowercase();
        let hit = TopicHit {
            index,
            excerpt: None,
        };
        if t.label.to_lowercase().contains(&q) || whole(&title) {
            headings.push(hit);
        } else {
            let body = t.body.to_lowercase();
            if whole(&body) {
                passages.push(TopicHit {
                    index,
                    excerpt: excerpt(&t.body, &q),
                });
            } else if title.contains(&q) || body.contains(&q) {
                partial.push(hit);
            }
        }
    }
    if headings.is_empty() && passages.is_empty() {
        return partial;
    }
    headings.extend(passages);
    headings
}

#[derive(Serialize, Deserialize)]
pub struct Slip {
    pub rect: Rect,
    pub(crate) page: WritingPage,
    pub(crate) view: NotebookView,
    #[serde(skip)]
    pub(crate) reveal: bool,
    #[serde(skip)]
    pub(crate) size_to_content: bool,
    pub table: Option<Vec<String>>,
    pub query: String,
    pub scroll: f32,
    #[serde(skip)]
    pub limit: f32,
}
impl Slip {
    pub const HEADER: f32 = 23.;
    pub fn clip_rect(&self) -> Rect {
        Rect(self.rect.0 + 4., self.rect.1 - 6., 30., 28.)
    }
    pub fn new(text: String) -> Self {
        Self {
            rect: Rect(0., 0., 262., 104. + Self::HEADER),
            page: WritingPage::with_text(text),
            view: NotebookView::default(),
            reveal: false,
            size_to_content: false,
            table: None,
            query: String::new(),
            scroll: 0.,
            limit: 0.,
        }
    }
    pub(crate) fn quotation(q: crate::desk::Quote) -> Self {
        let mut note = Self::new(String::new());
        note.page.text.push(crate::desk::OBJECT);
        note.view.place(crate::desk::OBJECT.len_utf8(), false);
        if let Some(t) = &q.block {
            note.rect.2 = (t.weights.len() as f32 * 93. + 65.).clamp(360., 640.);
            note.size_to_content = true;
        } else {
            note.rect.2 = 312.;
            note.rect.3 = 174.;
        }
        note.page.quotes.push(q);
        note
    }
    pub fn forms(m: &latin::Match, word: &str, verb: Option<usize>) -> Self {
        let mut v = Self::new(m.head.clone());
        if let Some(cells) = &m.forms {
            v.table = Some(cells.to_vec());
            v.rect.3 = 171. + Self::HEADER;
        } else if !m.verbs.is_empty() {
            // At the headword prefer the queried tense. Further down, keep the table in view.
            let key = latin::key(word);
            let selected = verb.and_then(|i| m.verbs.get(i)).or_else(|| {
                m.verbs
                    .iter()
                    .find(|(_, forms)| forms.iter().any(|s| latin::key(s) == key))
            });
            if let Some((label, cells)) = selected {
                v.page = WritingPage::with_text(format!("{} · {}", m.head, label));
                v.table = Some(cells.to_vec());
                v.rect.2 = 302.;
                v.rect.3 = 110. + Self::HEADER;
            }
        }
        if v.table.is_none() {
            v.page = WritingPage::with_text(format!("{}  ·  {}", m.head, m.analyses.join(", ")));
        }
        v
    }
    pub fn fit(&mut self, [w, h]: [f32; 2]) {
        // A smaller Desk must still leave the whole note and its grip reachable.
        self.constrain_size(w - 16., h - 53.);
        self.rect.0 = self.rect.0.clamp(8., (w - self.rect.2 - 8.).max(8.));
        self.rect.1 = self.rect.1.clamp(45., (h - self.rect.3 - 8.).max(45.));
    }
    pub fn constrain_size(&mut self, width: f32, height: f32) {
        // Text scrolls. A forms table always needs room for every row.
        let (min_w, min_h) = match &self.table {
            Some(cells) => (248., Self::HEADER + 45. + (cells.len() / 2) as f32 * 21.),
            None if self.page.quotes.iter().any(|q| q.block.is_some()) => (330., 120.),
            None => (168., 92.),
        };
        self.rect.2 = self.rect.2.max(min_w).min(width);
        self.rect.3 = self.rect.3.max(min_h).min(height);
    }
}
