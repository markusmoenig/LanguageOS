// SPDX-License-Identifier: MPL-2.0
//! A chapter is one UTF-8 document. Each object replacement character represents
//! one cited extract, stored in reading order. Text and objects move together.
use super::*;
use std::ops::Range;

pub(crate) const OBJECT: char = '\u{fffc}';

#[derive(Serialize, Deserialize)]
pub(crate) struct Chapter {
    pub title: String,
    pub text: String,
    pub quotes: Vec<Quote>,
    #[serde(skip)]
    undo: Vec<Change>,
    #[serde(skip)]
    redo: Vec<Change>,
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub(crate) struct NotebookView {
    pub book: usize,
    pub chapter: usize,
    pub filter: String,
    pub cursor: usize,
    pub anchor: usize,
    #[serde(skip)]
    pub rows: Vec<PageRow>,
    #[serde(skip)]
    pub preedit: String,
    #[serde(skip)]
    pub(super) goal: Option<f32>,
}

#[derive(Clone)]
pub(crate) struct PageRow {
    pub y: f32,
    pub stops: Vec<(usize, f32)>,
}
impl PageRow {
    pub fn nearest(&self, x: f32) -> usize {
        let i = self.stops.partition_point(|p| p.1 < x);
        let i = if i == 0 || (i < self.stops.len() && self.stops[i].1 - x < x - self.stops[i - 1].1)
        {
            i
        } else {
            i - 1
        };
        self.stops[i].0
    }
}

struct Change {
    range: Range<usize>,
    text: String,
    quotes: Vec<Quote>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WritingKey {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Start,
    Finish,
    Backspace,
    Delete,
    SelectAll,
    Undo,
    Redo,
}

impl Chapter {
    pub(crate) fn with_text(text: String) -> Self {
        Self {
            text: text.replace(OBJECT, ""),
            ..Self::new("")
        }
    }
    pub(super) fn new(title: &str) -> Self {
        Self {
            title: title.into(),
            text: String::new(),
            quotes: vec![],
            undo: vec![],
            redo: vec![],
        }
    }
    pub fn valid(&self) -> bool {
        self.text.matches(OBJECT).count() == self.quotes.len()
            && self.quotes.iter().all(|q| {
                q.block
                    .as_ref()
                    .is_none_or(|t| t.plain == q.text && t.valid_snapshot())
            })
    }
    fn swap(&mut self, change: Change) -> Change {
        let Change {
            range,
            text,
            quotes,
        } = change;
        let start = range.start;
        let first = self.text[..start].matches(OBJECT).count();
        let old = self.text[range.clone()].to_owned();
        let last = first + old.matches(OBJECT).count();
        self.text.replace_range(range, &text);
        Change {
            range: start..start + text.len(),
            text: old,
            quotes: self.quotes.splice(first..last, quotes).collect(),
        }
    }
    fn previous(&self, cursor: usize) -> usize {
        let t = &self.text[..cursor];
        if t.ends_with(OBJECT) {
            return cursor - OBJECT.len_utf8();
        }
        let run = t.rsplit(OBJECT).next().unwrap();
        cursor - run.graphemes(true).next_back().map_or(0, str::len)
    }
    fn next(&self, cursor: usize) -> usize {
        let t = &self.text[cursor..];
        if t.starts_with(OBJECT) {
            return cursor + OBJECT.len_utf8();
        }
        cursor + t.graphemes(true).next().map_or(0, str::len)
    }
}
impl NotebookView {
    pub(crate) fn page_rect(Rect(x, y, w, h): Rect) -> Rect {
        Rect(x + 21., y + 78., w - 42., h - 95.)
    }

    pub fn valid(&self, c: &Chapter) -> bool {
        c.text.is_char_boundary(self.cursor) && c.text.is_char_boundary(self.anchor)
    }
    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }
    pub fn place(&mut self, at: usize, extend: bool) {
        self.cursor = at;
        if !extend {
            self.anchor = at;
        }
        self.goal = None;
        self.preedit.clear();
    }
    pub fn point(&self, [x, y]: [f32; 2]) -> Option<usize> {
        if !self.filter.is_empty() {
            return None;
        }
        let last = self.rows.last()?;
        if y > last.y + 17. {
            return Some(last.stops.last()?.0);
        }
        let i = self.rows.partition_point(|r| r.y < y);
        let i = if i == 0 || (i < self.rows.len() && self.rows[i].y - y < y - self.rows[i - 1].y) {
            i
        } else {
            i - 1
        };
        Some(self.rows[i].nearest(x))
    }
    pub fn caret(&self) -> Option<(usize, f32)> {
        let i = self
            .rows
            .partition_point(|r| r.stops[0].0 <= self.cursor)
            .saturating_sub(1);
        let row = self.rows.get(i)?;
        let j = row
            .stops
            .partition_point(|s| s.0 < self.cursor)
            .min(row.stops.len() - 1);
        Some((i, row.stops[j].1))
    }
    fn translate(&mut self, range: &Range<usize>, end: usize) {
        for pos in [&mut self.anchor, &mut self.cursor] {
            if *pos >= range.end {
                *pos = end + (*pos - range.end);
            } else if *pos > range.start {
                *pos = end;
            }
        }
        self.rows.clear();
        self.goal = None;
    }
}

enum Operation {
    Replace(Change),
    Undo,
    Redo,
}

// The system clipboard receives readable text. Keep the matching structured
// selection in this process only, since source locators belong to this Desk.
pub struct PageCopy {
    pub plain: String,
    text: String,
    quotes: Vec<Quote>,
}

impl Desk {
    fn page_ref(&self) -> Option<(&Chapter, &NotebookView)> {
        if let Some(i) = self.active_slip {
            let v = self.session.slips.get(i)?;
            return Some((&v.page, &v.view));
        }
        let v = self.session.windows.last()?.notebook.as_ref()?;
        Some((&self.session.notebooks[v.book].chapters[v.chapter], v))
    }
    fn page_mut(&mut self) -> Option<(&mut Chapter, &mut NotebookView, &mut bool)> {
        if let Some(i) = self.active_slip {
            let v = self.session.slips.get_mut(i)?;
            return Some((&mut v.page, &mut v.view, &mut v.reveal));
        }
        let w = self.session.windows.last_mut()?;
        let v = w.notebook.as_mut()?;
        Some((
            &mut self.session.notebooks[v.book].chapters[v.chapter],
            v,
            &mut w.reveal,
        ))
    }
    pub fn find_in_notebook(&mut self) {
        if self.active_slip.is_none() && self.writing() {
            self.notebook_action(Action::SearchNotebook);
        }
    }
    pub fn writing(&self) -> bool {
        self.editor.is_none()
            && self.menu.is_none()
            && self.picker.is_none()
            && self.confirm_slip.is_none()
            && self.page_ref().is_some_and(|(_, v)| v.filter.is_empty())
    }
    pub fn page_selection(&self) -> String {
        let Some((ch, v)) = self.page_ref() else {
            return String::new();
        };
        let range = v.selection();
        let mut quotes = ch
            .quotes
            .iter()
            .skip(ch.text[..range.start].matches(OBJECT).count());
        let mut text = String::new();
        for c in ch.text[range].chars() {
            if c == OBJECT {
                if let Some(q) = quotes.next() {
                    text.push_str(&format!("\n“{}”\n{}\n", q.text, q.label));
                }
            } else {
                text.push(c);
            }
        }
        text
    }
    pub fn copy_page(&self) -> Option<PageCopy> {
        let (ch, v) = self.page_ref()?;
        let range = v.selection();
        if range.is_empty() {
            return None;
        }
        let first = ch.text[..range.start].matches(OBJECT).count();
        let text = ch.text[range].to_owned();
        let count = text.matches(OBJECT).count();
        Some(PageCopy {
            plain: self.page_selection(),
            text,
            quotes: ch.quotes[first..first + count].to_vec(),
        })
    }
    pub fn copy_source(&self, reference: bool) -> Option<PageCopy> {
        let reader = || self.session.reader_quote(self.reader()?);
        let q = if reference {
            reader()?
        } else {
            self.session.excerpt().or_else(reader)?
        };
        let plain = if reference {
            self.citation()?
        } else {
            q.text.clone()
        };
        Some(PageCopy {
            plain,
            text: OBJECT.into(),
            quotes: vec![q],
        })
    }
    pub fn paste_page(&mut self, text: &str, copied: Option<&PageCopy>) {
        if !self.writing() {
            return;
        }
        if let Some(data) = copied.filter(|c| c.plain == text && !c.quotes.is_empty()) {
            let range = self.page_ref().unwrap().1.selection();
            self.change_page(Operation::Replace(Change {
                range,
                text: data.text.clone(),
                quotes: data.quotes.clone(),
            }));
        } else {
            self.write_page(text);
        }
    }
    fn change_page(&mut self, op: Operation) {
        let sticky = self.active_slip.is_some();
        let Some((ch, v, reveal)) = self.page_mut() else {
            return;
        };
        let (book, chapter) = (v.book, v.chapter);
        let undo = matches!(op, Operation::Undo);
        let change = match op {
            Operation::Replace(c) => {
                ch.redo.clear();
                c
            }
            Operation::Undo => {
                let Some(c) = ch.undo.pop() else { return };
                c
            }
            Operation::Redo => {
                let Some(c) = ch.redo.pop() else { return };
                c
            }
        };
        let range = change.range.clone();
        let end = range.start + change.text.len();
        let inverse = ch.swap(change);
        if undo {
            ch.redo.push(inverse);
        } else {
            if ch.undo.len() >= 256 {
                ch.undo.remove(0);
            }
            ch.undo.push(inverse);
        }
        *reveal = true;
        v.filter.clear();
        if sticky {
            v.place(end, false);
            v.rows.clear();
            return;
        }
        let s = &mut self.session;
        for v in s
            .windows
            .iter_mut()
            .filter_map(|w| w.notebook.as_mut())
            .chain(s.last_notebook.iter_mut())
            .chain(s.parked.iter_mut().flat_map(|p| {
                p.windows
                    .iter_mut()
                    .filter_map(|w| w.notebook.as_mut())
                    .chain(p.last_notebook.iter_mut())
            }))
        {
            if (v.book, v.chapter) == (book, chapter) {
                v.translate(&range, end);
            }
        }
        s.windows
            .last_mut()
            .unwrap()
            .notebook
            .as_mut()
            .unwrap()
            .place(end, false);
    }
    pub(super) fn insert_quote(&mut self, quote: Quote, at: Option<usize>) {
        let Some((_, view)) = self.page_ref() else {
            return;
        };
        let pos = at.unwrap_or(view.cursor);
        self.change_page(Operation::Replace(Change {
            range: pos..pos,
            text: OBJECT.into(),
            quotes: vec![quote],
        }));
    }
    pub fn write_page(&mut self, text: &str) {
        if !self.writing() {
            return;
        }
        let (_, v) = self.page_ref().unwrap();
        let text = text
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .replace('\t', "    ")
            .replace([OBJECT, '\0'], "");
        if text.is_empty() && v.cursor == v.anchor {
            return;
        }
        self.change_page(Operation::Replace(Change {
            range: v.selection(),
            text,
            quotes: vec![],
        }));
    }
    pub fn compose_page(&mut self, text: String) {
        if self.writing() {
            let (_, v, reveal) = self.page_mut().unwrap();
            v.preedit = text;
            *reveal = true;
        }
    }
    pub fn page_key(&mut self, key: WritingKey, extend: bool) {
        use WritingKey::*;
        if !self.writing() {
            return;
        }
        let (ch, v, reveal) = self.page_mut().unwrap();
        if !v.preedit.is_empty() {
            return;
        }
        let range = v.selection();
        *reveal = true;
        let mut goal = None;
        let pos = match key {
            Undo => return self.change_page(Operation::Undo),
            Redo => return self.change_page(Operation::Redo),
            SelectAll => {
                v.anchor = 0;
                v.place(ch.text.len(), true);
                return;
            }
            Backspace | Delete => {
                if range.is_empty() {
                    v.anchor = if key == Backspace {
                        ch.previous(v.cursor)
                    } else {
                        ch.next(v.cursor)
                    };
                }
                return self.write_page("");
            }
            Start => 0,
            Finish => ch.text.len(),
            Left if !extend && !range.is_empty() => range.start,
            Right if !extend && !range.is_empty() => range.end,
            Left => ch.previous(v.cursor),
            Right => ch.next(v.cursor),
            Up | Down | Home | End => {
                let Some((i, x)) = v.caret() else { return };
                let row = &v.rows[i];
                match key {
                    Home => row.stops[0].0,
                    End => row.stops.last().unwrap().0,
                    Up if i == 0 => 0,
                    Down if i + 1 == v.rows.len() => ch.text.len(),
                    _ => {
                        let x = v.goal.unwrap_or(x);
                        goal = Some(x);
                        v.rows[if key == Up { i - 1 } else { i + 1 }].nearest(x)
                    }
                }
            }
        };
        v.place(pos, extend);
        v.goal = goal;
    }
}
