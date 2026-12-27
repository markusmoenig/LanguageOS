// SPDX-License-Identifier: MPL-2.0
//! Private notebooks. Quotes keep a readable copy and a separate source locator.
use super::*;

#[derive(Serialize, Deserialize)]
pub(crate) struct Journal {
    pub title: String,
    pub chapters: Vec<Chapter>,
}
mod writing;
pub(crate) use writing::{Chapter, NotebookView, OBJECT, PageRow};
pub use writing::{PageCopy, WritingKey};
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Quote {
    pub label: String,
    pub text: String,
    source: Locator,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block: Option<std::sync::Arc<crate::table::Table>>,
}
#[derive(Clone, Serialize, Deserialize)]
enum Locator {
    Passage {
        doc: usize,
        span: Span,
    },
    Guide {
        doc: usize,
        section: usize,
        label: String,
        span: Span,
    },
    Lookup {
        resource: Option<usize>,
        forms: bool,
        lexicon: usize,
        query: String,
        index: usize,
        head: String,
        span: Span,
    },
}

#[derive(Default)]
pub(crate) struct ReferenceSelection {
    pub text: Vec<String>,
    pub range: Option<(usize, Span)>,
    pub reveal: bool,
}

impl Journal {
    pub(super) fn new(title: &str, lang: usize) -> Self {
        let chapter = ["General", "Allgemein", "Generālia"][lang];
        Self {
            title: title.to_owned(),
            chapters: vec![Chapter::new(chapter)],
        }
    }
}
impl Session {
    pub(crate) fn can_quote(&self) -> bool {
        self.windows.last().is_some_and(|w| match w.kind {
            Reader => w.span.is_some(),
            Dictionary | Grammar => w.selection.range.is_some(),
            _ => false,
        })
    }
    // Study tools share their book's table objects and source offsets.
    // Always link a whole layout back to that original passage.
    pub(super) fn table_quote(&self, start: usize) -> Option<Quote> {
        let w = self.windows.last()?;
        let id = if w.kind == Reader {
            w.doc
        } else {
            let component = self
                .docs
                .get(w.resource?)?
                .source
                .package()?
                .component
                .as_ref()?;
            self.docs.iter().position(|d| {
                d.source
                    .package()
                    .is_some_and(|p| p.key == component.parent)
            })?
        };
        let doc = self.docs.get(id)?;
        let table = doc.styles()?.table_at(start)?;
        let span = table.span;
        Some(Quote {
            label: if doc.source.volume().is_some() {
                doc.address(span)
            } else {
                format!("{}  ·  {}", doc.display_title(), doc.address(span))
            },
            text: table.plain.clone(),
            source: Locator::Passage { doc: id, span },
            block: Some(table.clone()),
        })
    }

    pub(super) fn reader_quote(&self, i: usize) -> Option<Quote> {
        let w = self.windows.get(i)?;
        let doc = self.docs.get(w.doc)?;
        let span = w.span?;
        Some(Quote {
            block: None,
            label: format!("{}  ·  {}", doc.display_title(), doc.address(span)),
            text: doc.slice(span).to_owned(),
            source: Locator::Passage { doc: w.doc, span },
        })
    }
    pub(super) fn excerpt(&self) -> Option<Quote> {
        let w = self.windows.last()?;
        if w.kind == Reader {
            return self.reader_quote(self.windows.len() - 1);
        }
        let (index, span) = w.selection.range?;
        let text = w
            .selection
            .text
            .get(index)?
            .get(span.start..span.end)?
            .to_owned();
        if let Some(section) = w.topic {
            let doc = w.resource?;
            let t = w.topics(&self.docs).get(section)?;
            return Some(Quote {
                block: None,
                label: format!("{}  ·  {}", self.docs[doc].title, t.label),
                text,
                source: Locator::Guide {
                    doc,
                    section,
                    label: t.label.clone(),
                    span,
                },
            });
        }
        let m = w.results().get(index)?;
        let forms = w.kind == Grammar;
        let lexicon = w.lexicon_id(&self.docs)?;
        let title = &self.docs.get(lexicon)?.title;
        let mode = if forms {
            [" · Forms", " · Formen", " · Fōrmae"][self.lang]
        } else {
            ""
        };
        Some(Quote {
            block: None,
            label: format!("{title}{mode}  ·  {}", m.head),
            text,
            source: Locator::Lookup {
                resource: w.resource,
                lexicon,
                forms,
                index,
                query: w.query().to_owned(),
                head: m.head.clone(),
                span,
            },
        })
    }
}

impl Desk {
    // Pressing inside a highlight carries the entire original selection, even
    // when the pointer crosses other words on its way to the notebook.
    pub(super) fn previous_excerpt(&self, action: Action) -> Option<Quote> {
        if self.session.slips.is_empty() && !self.session.windows.iter().any(|w| w.kind == Notebook)
        {
            return None;
        }
        let w = self.session.windows.last()?;
        let (selection, word) = match action {
            Action::Word(word) => (w.span?, word),
            Action::ReferenceWord(i, word) => {
                let (j, s) = w.selection.range?;
                if i != j {
                    return None;
                }
                (s, word)
            }
            _ => return None,
        };
        if selection != word && selection.start <= word.start && word.end <= selection.end {
            self.session.excerpt()
        } else {
            None
        }
    }

    pub fn quote_in_notebook(&mut self) {
        self.active_slip = None;
        self.cancel_drag();
        self.menu = None;
        let Some(quote) = self.session.excerpt() else {
            return;
        };
        if let Some(i) = self
            .session
            .windows
            .iter()
            .rposition(|w| w.kind == Notebook)
        {
            self.focus = false;
            self.raise(i);
        } else {
            self.open(Notebook, 0, None);
        }
        self.insert_quote(quote, None);
        self.hits.clear();
    }

    pub fn over_writing_surface(&self) -> bool {
        self.drop_notebook().is_some() || self.drop_slip().is_some()
    }
    fn dragging_quote(&self) -> bool {
        !self.focus
            && self.drag.is_some_and(|(action, origin, _)| {
                matches!(action, Action::Word(_) | Action::ReferenceWord(..))
                    && (self.pointer[0] - origin[0]).hypot(self.pointer[1] - origin[1]) >= 4.
            })
    }
    pub(crate) fn drop_slip(&self) -> Option<usize> {
        if !self.dragging_quote() {
            return None;
        }
        self.session
            .slips
            .iter()
            .rposition(|s| s.rect.contains(self.pointer))
    }
    pub(crate) fn drop_notebook(&self) -> Option<usize> {
        let block = self.dragging_table();
        if self.focus || !(block || self.dragging_quote()) {
            return None;
        }
        // A sticky on top of a notebook obscures that part of the page.
        if self
            .session
            .slips
            .iter()
            .any(|s| s.rect.contains(self.pointer) || s.clip_rect().contains(self.pointer))
        {
            return None;
        }
        let i = self
            .session
            .windows
            .iter()
            .rposition(|w| w.rect.contains(self.pointer))?;
        let window = &self.session.windows[i];
        let view = window.notebook.as_ref()?;
        if block
            && (!NotebookView::page_rect(window.rect).contains(self.pointer)
                || !view.filter.is_empty())
        {
            return None;
        }
        Some(i)
    }

    pub(super) fn finish_excerpt(&mut self) {
        let previous = self.excerpt.take();
        let target = self
            .drop_slip()
            .map(Action::SlipText)
            .or_else(|| self.drop_notebook().map(Action::Bring));
        let Some(target) = target else { return };
        let Some(quote) = previous.or_else(|| self.session.excerpt()) else {
            return;
        };
        let w = self.session.windows.last_mut().unwrap();
        match quote.source {
            Locator::Passage { span, .. } => w.span = Some(span),
            // Only a confirmed drop consumes a temporary reference selection.
            // The reader's passage still drives lookups and the Desk citation.
            Locator::Guide { .. } | Locator::Lookup { .. } => {
                w.selection.range = None;
                w.selection.reveal = false;
            }
        }
        match target {
            Action::SlipText(i) => {
                let i = self.raise_slip(i);
                self.active_slip = Some(i);
                let at = self.session.slips[i].view.point(self.pointer);
                self.insert_quote(quote, at);
            }
            Action::Bring(i) => self.drop_in_chapter(i, quote),
            _ => unreachable!(),
        }
        self.hits.clear();
    }

    pub(super) fn drop_in_chapter(&mut self, i: usize, quote: Quote) {
        self.active_slip = None;
        let at = self.session.windows[i]
            .notebook
            .as_ref()
            .unwrap()
            .point(self.pointer);
        self.raise(i);
        self.insert_quote(quote, at);
    }
    pub(super) fn notebook_action(&mut self, action: Action) {
        use Action::*;
        let i = self.session.windows.len() - 1;
        let w = &mut self.session.windows[i];
        let Some(v) = w.notebook.as_mut() else { return };
        let b = &self.session.notebooks[v.book];
        let chapter = &b.chapters[v.chapter];
        let (purpose, value) = match action {
            PickNotebook(n) => {
                *v = NotebookView {
                    book: n,
                    ..Default::default()
                };
                w.scroll = 0.;
                return;
            }
            PickChapter(n) => {
                *v = NotebookView {
                    book: v.book,
                    chapter: n,
                    ..Default::default()
                };
                w.scroll = 0.;
                return;
            }
            ClearNotebookSearch => {
                w.reveal = true;
                v.filter.clear();
                w.scroll = 0.;
                return;
            }
            NameNotebook(new) => (
                Edit::NotebookName(new),
                if new { "" } else { b.title.as_str() },
            ),
            NameChapter(new) => (
                Edit::ChapterName(new),
                if new { "" } else { chapter.title.as_str() },
            ),
            PageText => {
                if let Some(at) = v.point(self.pointer) {
                    v.place(at, false);
                    self.drag = Some((PageText, self.pointer, w.rect));
                }
                return;
            }
            ChapterMatch(ch, at) => {
                *v = NotebookView {
                    book: v.book,
                    chapter: ch,
                    ..Default::default()
                };
                v.place(at, false);
                w.reveal = true;
                return;
            }
            SearchNotebook => (Edit::NotebookSearch(i), v.filter.as_str()),
            OpenCitation(c, n) => {
                if let Some(q) = b.chapters.get(c).and_then(|ch| ch.quotes.get(n)).cloned() {
                    self.follow_citation(&q);
                }
                return;
            }
            _ => return,
        };
        let mut editor = Editor::new(purpose, value.to_owned());
        editor.selected_all = !value.is_empty();
        self.editor = Some(editor);
    }

    pub(super) fn commit_notebook(&mut self, purpose: Edit, text: &str) {
        let Some(w) = self.session.windows.last_mut() else {
            return;
        };
        let Some(v) = w.notebook.as_mut() else { return };
        let books = &mut self.session.notebooks;
        match purpose {
            Edit::NotebookName(true) if !text.is_empty() => {
                *v = NotebookView {
                    book: books.len(),
                    ..Default::default()
                };
                books.push(Journal::new(text, self.session.lang));
                w.scroll = 0.;
            }
            Edit::NotebookName(false) if !text.is_empty() => books[v.book].title = text.into(),
            Edit::ChapterName(true) if !text.is_empty() => {
                let chapters = &mut books[v.book].chapters;
                *v = NotebookView {
                    book: v.book,
                    chapter: chapters.len(),
                    ..Default::default()
                };
                chapters.push(Chapter::new(text));
                w.scroll = 0.;
            }
            Edit::ChapterName(false) if !text.is_empty() => {
                books[v.book].chapters[v.chapter].title = text.into()
            }
            Edit::NotebookSearch(_) => {
                v.filter = text.into();
                w.scroll = 0.;
            }
            _ => {}
        }
    }

    pub(super) fn follow_citation(&mut self, q: &Quote) {
        if self.reopen_quote(q).is_none() {
            self.message(format!(
                "{}\n{}",
                q.label,
                [
                    "The source is unavailable or has changed. Your quotation is saved.",
                    "Die Quelle fehlt oder wurde geändert. Das Zitat bleibt erhalten.",
                    "Fōns abest aut mūtātus est. Verba servāta sunt."
                ][self.session.lang]
            ));
        }
    }
    fn reopen_quote(&mut self, q: &Quote) -> Option<()> {
        // Document slots are stable across catalog scans, including missing editions.
        let (kind, id, index, span) = match &q.source {
            Locator::Passage { doc, span } => {
                let d = self.session.docs.get(*doc)?;
                if !d.valid(*span) || d.slice(*span) != q.text {
                    return None;
                }
                (Reader, Some(*doc), 0, *span)
            }
            Locator::Guide {
                doc,
                section,
                label,
                span,
            } => {
                let topic = self
                    .session
                    .docs
                    .get(*doc)?
                    .source
                    .package()?
                    .topics
                    .get(*section)?;
                if topic.label != *label {
                    return None;
                }
                (Grammar, Some(*doc), 0, *span)
            }
            Locator::Lookup {
                resource,
                forms,
                index,
                span,
                ..
            } => {
                if let Some(i) = resource {
                    self.session.docs.get(*i)?.source.package()?;
                }
                (
                    if *forms { Grammar } else { Dictionary },
                    *resource,
                    *index,
                    *span,
                )
            }
        };
        let mut lookup = None;
        if let Locator::Lookup {
            query,
            head,
            lexicon,
            ..
        } = &q.source
        {
            let mut tmp = Window::new(kind, Rect::default(), 0, None);
            tmp.resource = id;
            tmp.topic = None;
            tmp.visit(query);
            if tmp.lexicon_id(&self.session.docs)? != *lexicon {
                return None;
            }
            tmp.resolve(&self.session.docs);
            if tmp.results().get(index)?.head != *head {
                return None;
            }
            lookup = Some((tmp.results, tmp.morphology));
        }
        self.focus = false;
        if let Some(i) = self.session.windows.iter().rposition(|w| {
            w.kind == kind
                && (if kind == Reader {
                    Some(w.doc) == id
                } else {
                    w.resource == id
                })
        }) {
            self.raise(i);
        } else {
            self.open(kind, id.unwrap_or(0), None);
        }
        let i = self.session.windows.len() - 1;
        let w = &mut self.session.windows[i];
        if kind == Reader {
            w.span = Some(span);
            w.jump = Some(span.start);
            w.reveal = true;
            self.sync_readers(i, span.start);
            self.follow();
        } else {
            w.choose(id);
            match &q.source {
                Locator::Guide { section, .. } => {
                    w.topic = Some(*section);
                    w.last_topic = *section;
                }
                Locator::Lookup { query, .. } => {
                    w.topic = None;
                    w.visit(query);
                    (w.results, w.morphology) = lookup?;
                }
                _ => unreachable!(),
            }
            w.selection.range = Some((index, span));
            w.selection.reveal = true;
        }
        Some(())
    }
}
